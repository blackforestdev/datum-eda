//! The legacy mixed-writer fence doubles as a versioned redo intent. A complete
//! intent is renamed into place only after its postimages and immutable history
//! are durable. Every ordinary lease completes it before exposing the Project.
use std::{
    fs::{self, File},
    io::Write,
    os::unix::fs::MetadataExt,
    path::{Component, Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::super::{
    AlgorithmQualifiedDigest,
    canonical::{canonical_bytes, validate_digest},
    create_directory_durable,
};
use crate::{
    error::EngineError,
    substrate::{JOURNAL_RELATIVE_PATH, SourceShardKind, validate_source_shard_ownership_path},
};

use super::io::{digest, new_file, regular};
const FORMAT_V1: &str = "datum-project-save-checkpoint-v1";
const FORMAT_V2: &str = "datum-project-save-checkpoint-v2";
const INTENT_V1: &str = "working-checkpoint-v1.json";
const INTENT_V2: &str = "working-checkpoint-v2.json";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Publication {
    format: String,
    pub(super) project_id: Uuid,
    pub(super) files: Vec<Postimage>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Postimage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    kind: Option<SourceShardKind>,
    pub(super) relative: String,
    before: Option<AlgorithmQualifiedDigest>,
    pub(super) after: Option<AlgorithmQualifiedDigest>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    delete: bool,
}

pub(super) fn refusal(reason: &str) -> EngineError {
    EngineError::Operation(format!("Project checkpoint refused: {reason}"))
}

pub(super) fn put_new(path: &Path, bytes: &[u8]) -> Result<(), EngineError> {
    let mut file = new_file(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    File::open(path.parent().ok_or_else(|| refusal("missing parent"))?)?.sync_all()?;
    Ok(())
}

fn legacy_destination(relative: &str) -> bool {
    matches!(
        relative,
        "project.json"
            | "board/board.json"
            | ".datum/revision/v1/head.json"
            | ".datum/journal/cursor.json"
            | JOURNAL_RELATIVE_PATH
    ) || (relative.starts_with("schematic/") && relative.ends_with(".json"))
}

pub(super) fn destination(
    root: &Path,
    relative: &str,
    kind: Option<&SourceShardKind>,
) -> Result<PathBuf, EngineError> {
    if let Some(kind) = kind {
        validate_source_shard_ownership_path(kind, relative)?;
    }
    if Path::new(relative)
        .components()
        .collect::<PathBuf>()
        .as_os_str()
        != std::ffi::OsStr::new(relative)
        || (kind.is_none() && !legacy_destination(relative))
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
            format: FORMAT_V1.into(),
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
        let source = stage.join("next-postimage");
        put_new(&source, bytes)?;
        self.add_staged(root, stage, relative, None, Some(&source))
    }

    pub(super) fn add_staged(
        &mut self,
        root: &Path,
        stage: &Path,
        relative: &str,
        kind: Option<&SourceShardKind>,
        source: Option<&Path>,
    ) -> Result<(), EngineError> {
        let path = destination(root, relative, kind)?;
        let parent = path.parent().unwrap();
        if fs::metadata(stage)?.dev() != fs::metadata(parent)?.dev() {
            return Err(refusal(
                "checkpoint destination is on a different filesystem",
            ));
        }
        let before = digest(&path)?;
        let after = source
            .map(|p| digest(p)?.ok_or_else(|| refusal("missing checkpoint postimage")))
            .transpose()?;
        if before == after {
            if let Some(source) = source {
                fs::remove_file(source)?;
            }
            return Ok(());
        }
        if let Some(source) = source {
            if let Ok(metadata) = fs::symlink_metadata(&path) {
                fs::set_permissions(source, metadata.permissions())?;
                File::open(source)?.sync_all()?;
            }
            fs::rename(source, stage.join(self.files.len().to_string()))?;
            File::open(stage)?.sync_all()?;
        } else {
            validate_deletion(relative, kind)?;
            self.format = FORMAT_V2.into();
        }
        let probe = parent.join(format!(".datum-save-{}.tmp", Uuid::new_v4()));
        drop(new_file(&probe)?);
        fs::remove_file(probe)?;
        File::open(parent)?.sync_all()?;
        let kind = if after.is_none() || !legacy_destination(relative) {
            self.format = FORMAT_V2.into();
            kind.cloned()
        } else {
            None
        };
        self.files.push(Postimage {
            relative: relative.into(),
            kind,
            before,
            delete: after.is_none(),
            after,
        });
        Ok(())
    }

    pub(super) fn prepare(&self, stage: &Path) -> Result<(), EngineError> {
        let name = if self.format == FORMAT_V2 {
            INTENT_V2
        } else {
            INTENT_V1
        };
        put_new(&stage.join(name), &canonical_bytes(self)?)?;
        #[cfg(test)]
        if self.format == FORMAT_V2 {
            super::interrupt_writer("v2_prepared");
        }
        Ok(())
    }
}

pub(super) fn validate_deletion(
    relative: &str,
    kind: Option<&SourceShardKind>,
) -> Result<(), EngineError> {
    let kind = kind.ok_or_else(|| refusal("checkpoint deletion has no source kind"))?;
    validate_source_shard_ownership_path(kind, relative)?;
    if matches!(kind, SourceShardKind::LibraryContent)
        || matches!(
            relative,
            "project.json"
                | "schematic/schematic.json"
                | "board/board.json"
                | "rules/rules.json"
                | "library/lock.json"
                | "library/library.json"
        )
    {
        return Err(refusal("checkpoint cannot delete a required Project root"));
    }
    Ok(())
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
    let (intent_file, expected_format) = match (
        regular(&marker.join(INTENT_V1))?,
        regular(&marker.join(INTENT_V2))?,
    ) {
        (Some(file), None) => (file, FORMAT_V1),
        (None, Some(file)) => (file, FORMAT_V2),
        _ => {
            return Err(refusal(
                "legacy write.lock requires reconciliation; mixed writers unsupported",
            ));
        }
    };
    let intent: Publication = serde_json::from_reader(std::io::BufReader::new(intent_file))?;
    let manifest: serde_json::Value =
        serde_json::from_reader(File::open(root.join("project.json"))?)?;
    if intent.format != expected_format
        || manifest.get("uuid") != Some(&serde_json::json!(intent.project_id))
    {
        return Err(refusal("unknown intent or different Project identity"));
    }
    // The publisher may have died between renaming the intent and syncing its
    // parent. Make the decision durable before any recovery installation, even
    // when this process is itself interrupted and the machine loses power.
    File::open(&revision)?.sync_all()?;
    #[cfg(test)]
    if expected_format == FORMAT_V2 {
        super::interrupt_writer("v2_decided");
    }
    // Verify the complete intent before installing any remaining postimage.
    let mut distinct = std::collections::BTreeSet::new();
    for (index, item) in intent.files.iter().enumerate() {
        if !distinct.insert(&item.relative) {
            return Err(refusal("duplicate checkpoint destination"));
        }
        if item.delete != item.after.is_none()
            || (expected_format == FORMAT_V1 && (item.kind.is_some() || item.delete))
        {
            return Err(refusal("invalid checkpoint action for this intent version"));
        }
        let src = marker.join(index.to_string());
        if let Some(after) = &item.after {
            validate_digest(after)?;
            if digest(&src)?.as_ref() != Some(after) {
                return Err(refusal("damaged staged postimage"));
            }
        } else {
            if expected_format != FORMAT_V2 || item.before.is_none() || regular(&src)?.is_some() {
                return Err(refusal("invalid deletion record in checkpoint"));
            }
            validate_deletion(&item.relative, item.kind.as_ref())?;
        }
        if item.relative == "project.json" {
            let captured: serde_json::Value = serde_json::from_reader(File::open(&src)?)?;
            if captured.get("uuid") != manifest.get("uuid") {
                return Err(refusal("manifest postimage changes Project identity"));
            }
        }
        let path = destination(root, &item.relative, item.kind.as_ref())?;
        let current = digest(&path)?;
        if current != item.before && current != item.after {
            return Err(refusal("external write during interrupted checkpoint"));
        }
    }
    if expected_format == FORMAT_V2 {
        super::verify::sources(root, &marker, &intent)?;
    }
    for (index, item) in intent.files.iter().enumerate() {
        let path = destination(root, &item.relative, item.kind.as_ref())?;
        let parent = path.parent().unwrap();
        if digest(&path)? != item.after {
            if item.after.is_some() {
                let temporary = marker.join(format!("publish-{}", Uuid::new_v4()));
                fs::hard_link(marker.join(index.to_string()), &temporary)?;
                fs::rename(temporary, &path)?;
            } else {
                fs::remove_file(&path)?;
            }
        }
        File::open(parent)?.sync_all()?;
        #[cfg(test)]
        {
            if index == 0 {
                super::interrupt_writer("first_projection");
            }
            if item.before.is_none() && item.relative.starts_with("schematic/") {
                super::interrupt_writer("birth_projection");
            }
            if item.after.is_none() {
                super::interrupt_writer("deletion_projection");
            }
            if item.relative == "project.json" {
                super::interrupt_writer("manifest_projection");
            }
        }
    }
    #[cfg(test)]
    {
        super::interrupt_writer("all_projections");
        if expected_format == FORMAT_V2 {
            super::interrupt_writer("v2_installed");
        }
    }
    let retired = revision.join(format!("completed-save-{}", Uuid::new_v4()));
    fs::rename(&marker, &retired)?;
    #[cfg(test)]
    if expected_format == FORMAT_V2 {
        super::interrupt_writer("v2_retired");
    }
    File::open(&revision)?.sync_all()?;
    let _ = fs::remove_dir_all(retired);
    Ok(())
}
