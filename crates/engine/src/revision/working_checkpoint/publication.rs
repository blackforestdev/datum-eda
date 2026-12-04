//! The legacy mixed-writer fence doubles as a versioned redo intent. A complete
//! intent is renamed into place only after its postimages and immutable history
//! are durable. Every ordinary lease completes it before exposing the Project.
use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::{Component, Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::super::{
    AlgorithmQualifiedDigest,
    canonical::{canonical_bytes, digest_bytes, validate_digest},
    create_directory_durable,
};
use crate::{error::EngineError, substrate::JOURNAL_RELATIVE_PATH};

const FORMAT: &str = "datum-project-save-checkpoint-v1";
const INTENT: &str = "working-checkpoint-v1.json";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Publication {
    format: String,
    project_id: Uuid,
    files: Vec<Postimage>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Postimage {
    relative: String,
    before: Option<AlgorithmQualifiedDigest>,
    after: AlgorithmQualifiedDigest,
}

pub(super) fn refusal(reason: &str) -> EngineError {
    EngineError::Operation(format!("Project checkpoint refused: {reason}"))
}

fn read_regular(path: &Path) -> Result<Option<Vec<u8>>, EngineError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() => Ok(Some(fs::read(path)?)),
        Ok(_) => Err(refusal("nonregular checkpoint file")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

pub(super) fn put_new(path: &Path, bytes: &[u8]) -> Result<(), EngineError> {
    let mut file = OpenOptions::new()
        .mode(0o600)
        .create_new(true)
        .write(true)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    File::open(path.parent().ok_or_else(|| refusal("missing parent"))?)?.sync_all()?;
    Ok(())
}

fn destination(root: &Path, relative: &str) -> Result<PathBuf, EngineError> {
    let allowed = matches!(
        relative,
        "project.json"
            | "board/board.json"
            | ".datum/revision/v1/head.json"
            | ".datum/journal/cursor.json"
            | JOURNAL_RELATIVE_PATH
    ) || (relative.starts_with("schematic/") && relative.ends_with(".json"));
    if !allowed
        || !Path::new(relative)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
    {
        return Err(refusal("unsupported checkpoint destination"));
    }
    let path = root.join(relative);
    let mut current = root.to_owned();
    for component in Path::new(relative).parent().unwrap().components() {
        current.push(component);
        create_directory_durable(&current)?;
    }
    Ok(path)
}

impl Publication {
    pub(super) fn new(project_id: Uuid) -> Self {
        Self {
            format: FORMAT.into(),
            project_id,
            files: Vec::new(),
        }
    }

    pub(super) fn add(
        &mut self,
        root: &Path,
        stage: &Path,
        relative: &str,
        bytes: &[u8],
    ) -> Result<(), EngineError> {
        let path = destination(root, relative)?;
        if fs::metadata(stage)?.dev() != fs::metadata(path.parent().unwrap())?.dev() {
            return Err(refusal(
                "checkpoint destination is on a different filesystem",
            ));
        }
        let before = read_regular(&path)?.as_deref().map(digest_bytes);
        let after = digest_bytes(bytes);
        if before.as_ref() != Some(&after) {
            let source = stage.join(self.files.len().to_string());
            put_new(&source, bytes)?;
            if let Ok(metadata) = fs::symlink_metadata(&path) {
                fs::set_permissions(&source, metadata.permissions())?;
                File::open(&source)?.sync_all()?;
            }
            // Catch a read-only production directory while the old checkpoint
            // still owns every destination. Validate directory writes on the
            // same filesystem used for publication without replacing its data.
            let parent = path.parent().unwrap();
            let probe = parent.join(format!(".datum-save-{}.tmp", Uuid::new_v4()));
            fs::hard_link(&source, &probe)?;
            fs::remove_file(probe)?;
            File::open(parent)?.sync_all()?;
            self.files.push(Postimage {
                relative: relative.into(),
                before,
                after,
            });
        }
        Ok(())
    }

    pub(super) fn prepare(&self, stage: &Path) -> Result<(), EngineError> {
        put_new(&stage.join(INTENT), &canonical_bytes(self)?)
    }
}

pub(crate) fn recover(root: &Path) -> Result<(), EngineError> {
    let revision = root.join(".datum/revision");
    let marker = revision.join("write.lock");
    match fs::symlink_metadata(&marker) {
        Ok(metadata) if metadata.is_dir() => (),
        Ok(_) => {
            return Err(refusal(
                "legacy write.lock requires reconciliation; mixed writers unsupported",
            ));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    }
    let bytes = read_regular(&marker.join(INTENT))?.ok_or_else(|| {
        refusal("legacy write.lock requires reconciliation; mixed writers unsupported")
    })?;
    let intent: Publication = serde_json::from_slice(&bytes)?;
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("project.json"))?)?;
    if intent.format != FORMAT
        || manifest.get("uuid") != Some(&serde_json::json!(intent.project_id))
    {
        return Err(refusal("unknown intent or different Project identity"));
    }
    // The publisher may have died between renaming the intent and syncing its
    // parent. Make the decision durable before any recovery installation, even
    // when this process is itself interrupted and the machine loses power.
    File::open(&revision)?.sync_all()?;
    // Verify the complete intent before installing any remaining postimage.
    for (index, item) in intent.files.iter().enumerate() {
        validate_digest(&item.after)?;
        let src = marker.join(index.to_string());
        let bytes = read_regular(&src)?.ok_or_else(|| refusal("missing staged postimage"))?;
        if digest_bytes(&bytes) != item.after {
            return Err(refusal("damaged staged postimage"));
        }
        if item.relative == "project.json" {
            let captured: serde_json::Value = serde_json::from_slice(&bytes)?;
            if captured.get("uuid") != manifest.get("uuid") {
                return Err(refusal("manifest postimage changes Project identity"));
            }
        }
        let path = destination(root, &item.relative)?;
        let current = read_regular(&path)?.as_deref().map(digest_bytes);
        if current != item.before && current.as_ref() != Some(&item.after) {
            return Err(refusal("external write during interrupted checkpoint"));
        }
    }
    for (index, item) in intent.files.iter().enumerate() {
        let path = destination(root, &item.relative)?;
        let parent = path.parent().unwrap();
        if read_regular(&path)?.as_deref().map(digest_bytes).as_ref() != Some(&item.after) {
            let temporary = marker.join(format!("publish-{}", Uuid::new_v4()));
            fs::hard_link(marker.join(index.to_string()), &temporary)?;
            fs::rename(temporary, &path)?;
        }
        File::open(parent)?.sync_all()?;
        #[cfg(test)]
        {
            if index == 0 {
                super::interrupt_writer("first_projection");
            }
            if item.relative == "project.json" {
                super::interrupt_writer("manifest_projection");
            }
        }
    }
    #[cfg(test)]
    super::interrupt_writer("all_projections");
    let retired = revision.join(format!("completed-save-{}", Uuid::new_v4()));
    fs::rename(&marker, &retired)?;
    File::open(&revision)?.sync_all()?;
    let _ = fs::remove_dir_all(retired);
    Ok(())
}
