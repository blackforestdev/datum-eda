//! Explicit legacy format adoption on a private sibling copy.
use anyhow::{Context, Result, ensure};
use datum_gui_protocol::PreparedProjectOpen;
use eda_engine::{
    api::native_write::{
        WriteProvenance, commit_prepared, library_assets, registry::NativeWriteContext,
    },
    substrate::{CommitSource, ModelRevision, ObjectId, ProjectResolver},
};
use std::{
    ffi::CString,
    fs::{self, DirBuilder, File, OpenOptions},
    os::{
        fd::AsRawFd,
        unix::{
            ffi::OsStrExt,
            fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt},
        },
    },
    path::{Path, PathBuf},
};

pub(crate) fn upgrade_available(root: &Path) -> Result<bool> {
    if !fs::symlink_metadata(root).is_ok_and(|meta| meta.is_dir()) {
        return Ok(false);
    }
    let manifest = root.join("project.json");
    match fs::symlink_metadata(&manifest) {
        Ok(meta) if !meta.is_file() => return Ok(false),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error.into()),
        Ok(_) => {}
    }
    #[derive(serde::Deserialize)]
    struct Header {
        schema_version: u64,
        #[serde(rename = "uuid")]
        _project_id: ObjectId,
        library_lock: Option<serde::de::IgnoredAny>,
    }
    let reader = std::io::BufReader::new(open_source(&manifest, 0)?);
    if !serde_json::from_reader::<_, Header>(reader)
        .is_ok_and(|header| header.schema_version == 1 && header.library_lock.is_none())
    {
        return Ok(false);
    }
    match library_assets::initialize_library_service_from_environment() {
        Ok(available) => Ok(available),
        Err(error) => {
            eprintln!("Project upgrade unavailable: {error}");
            Ok(false)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct UpgradedCopy {
    pub(super) path: PathBuf,
    pub(super) warning: Option<String>,
    project_id: ObjectId,
    model_revision: ModelRevision,
    tip: ObjectId,
}

impl UpgradedCopy {
    pub(super) fn verify(&self, prepared: &PreparedProjectOpen) -> Result<()> {
        let model = &prepared.model;
        ensure!(
            prepared.root == self.path
                && model.project.schema_version == Some(2)
                && model.project.project_id == self.project_id
                && model.model_revision == self.model_revision
                && model.journal_cursor.applied_transaction_count == model.journal.len()
                && model
                    .journal
                    .last()
                    .is_some_and(|record| record.transaction_id == self.tip)
                && prepared.accepted_tip.as_deref() == Some(self.tip.to_string().as_str()),
            "The published working copy has changed since upgrade: {}",
            self.path.display()
        );
        Ok(())
    }

    fn record_parent_sync(mut self, sync: std::io::Result<()>) -> Self {
        if let Err(error) = sync {
            self.warning = Some(format!(
                "Upgraded copy published at {}; directory sync failed: {error}",
                self.path.display()
            ));
        }
        self
    }
}

pub(super) fn upgrade_copy(root: &Path, prepared: &PreparedProjectOpen) -> Result<UpgradedCopy> {
    ensure!(
        upgrade_available(root)?,
        "Managed library support is unavailable on this host"
    );
    ensure!(
        root.canonicalize()? == prepared.root && prepared.model.project.schema_version == Some(1),
        "The selected Project is no longer the reviewed legacy Project"
    );
    let root = &prepared.root;
    let parent = root
        .parent()
        .context("Project requires a sibling destination")?;
    let mut leaf = root
        .file_name()
        .context("Project directory needs a name")?
        .to_owned();
    leaf.push(" (upgraded)");
    let destination = parent.join(&leaf);
    ensure!(
        !destination.try_exists()?,
        "Upgraded copy already exists at {}",
        destination.display()
    );

    let source = prepared.admit()?;
    let stage = parent.join(format!(".datum-project-upgrade-{}", ObjectId::new_v4()));
    DirBuilder::new().mode(0o700).create(&stage)?;
    let result = (|| -> Result<UpgradedCopy> {
        let pinned = open_source(root, libc::O_DIRECTORY)?;
        copy_directory(&pinned, Path::new(""), &stage)?;
        drop(source);

        let resolver = ProjectResolver::new(&stage);
        let mut model = resolver.resolve()?;
        ensure!(
            model.project == prepared.model.project
                && model.model_revision == prepared.model.model_revision
                && model.journal == prepared.model.journal
                && model.journal_cursor == prepared.model.journal_cursor,
            "The working copy does not reproduce the reviewed Project"
        );
        let provenance = WriteProvenance::new(
            "datum-gui",
            CommitSource::Manual,
            "Upgrade a separate working copy",
        );
        let change = library_assets::prepare_library_change(
            &NativeWriteContext {
                model: &model,
                project_root: &stage,
            },
            provenance,
            serde_json::json!({"action":"adopt_profile"}),
        )?;
        let receipt = commit_prepared(&mut model, &stage, change.prepared)?;
        let reopened = resolver.resolve()?;
        ensure!(
            reopened.project.schema_version == Some(2)
                && reopened.project.project_id == prepared.model.project.project_id
                && reopened.journal == model.journal
                && reopened.journal_cursor.applied_transaction_count == reopened.journal.len()
                && reopened.journal.last() == Some(&receipt.transaction)
                && reopened.model_revision == model.model_revision,
            "Upgrade could not verify the committed library format on reopen"
        );
        let copy = UpgradedCopy {
            path: destination,
            project_id: reopened.project.project_id,
            model_revision: reopened.model_revision,
            tip: receipt.transaction.transaction_id,
            warning: None,
        };
        publish(&stage, &copy.path)?;
        Ok(copy)
    })();
    match result {
        Ok(copy) => Ok(copy.record_parent_sync(File::open(parent).and_then(|dir| dir.sync_all()))),
        Err(error) => {
            fs::remove_dir_all(&stage).with_context(|| {
                format!(
                    "{error:#}; unable to remove private stage {}",
                    stage.display()
                )
            })?;
            Err(error)
        }
    }
}

fn open_source(path: &Path, flags: i32) -> Result<File> {
    Ok(OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | flags)
        .open(path)
        .with_context(|| format!("Cannot copy Project entry {}", path.display()))?)
}

fn copy_directory(source: &File, relative: &Path, destination: &Path) -> Result<()> {
    // A pinned directory descriptor keeps traversal below that directory even
    // if another local process renames or swaps an ancestor during the copy.
    let directory = PathBuf::from(format!("/proc/self/fd/{}", source.as_raw_fd()));
    for entry in fs::read_dir(&directory)? {
        let entry = entry?;
        let name = entry.file_name();
        let rel = relative.join(&name);
        if rel == Path::new(".datum/revision/writer.lock") {
            continue;
        }
        let kind = entry.file_type()?;
        ensure!(
            kind.is_dir() || kind.is_file(),
            "Cannot copy symbolic link or special entry {}",
            rel.display()
        );
        let mut child = open_source(
            &directory.join(&name),
            if kind.is_dir() { libc::O_DIRECTORY } else { 0 },
        )?;
        let target = destination.join(&name);
        if kind.is_dir() {
            DirBuilder::new().mode(0o700).create(&target)?;
            copy_directory(&child, &rel, &target)?;
        } else {
            let metadata = child.metadata()?;
            ensure!(
                metadata.is_file(),
                "Project entry changed during copy: {}",
                rel.display()
            );
            let mut file = OpenOptions::new()
                .create_new(true)
                .write(true)
                .mode(0o600)
                .open(&target)?;
            std::io::copy(&mut child, &mut file)?;
            // Preserve the owner's original read/write/execute intent. The
            // private copy grants no group/other access or special mode bits.
            file.set_permissions(fs::Permissions::from_mode(
                metadata.permissions().mode() & 0o700,
            ))?;
            file.sync_all()?;
        }
    }
    File::open(destination)?.sync_all()?;
    Ok(())
}

fn publish(stage: &Path, destination: &Path) -> Result<()> {
    let source = CString::new(stage.as_os_str().as_bytes())?;
    let target = CString::new(destination.as_os_str().as_bytes())?;
    let result = unsafe {
        libc::renameat2(
            libc::AT_FDCWD,
            source.as_ptr(),
            libc::AT_FDCWD,
            target.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    };
    if result != 0 {
        return Err(std::io::Error::last_os_error()).with_context(|| {
            format!(
                "Could not publish upgraded copy at {}",
                destination.display()
            )
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn directory_sync_failure_retains_published_copy_and_identity() {
        let copy = UpgradedCopy {
            path: "original (upgraded)".into(),
            project_id: ObjectId::new_v4(),
            model_revision: ModelRevision("verified".into()),
            tip: ObjectId::new_v4(),
            warning: None,
        };
        let mut uncertain = copy
            .clone()
            .record_parent_sync(Err(std::io::Error::other("sync unavailable")));
        let warning = uncertain.warning.take().unwrap();
        assert!(warning.contains("original (upgraded)"));
        assert!(warning.contains("sync unavailable"));
        assert_eq!(uncertain, copy);
    }
    #[test]
    fn copy_excludes_coordination_inode_refuses_symlinks_and_preserves_existing_destination() {
        let root = std::env::temp_dir().join(format!("datum-copy-{}", ObjectId::new_v4()));
        let source = root.join("source");
        let staged = root.join("stage");
        fs::create_dir_all(source.join(".datum/revision")).unwrap();
        fs::create_dir(&staged).unwrap();
        fs::write(source.join(".datum/revision/writer.lock"), b"coordination").unwrap();
        fs::write(source.join("project.json"), b"source").unwrap();
        let script = source.join("run-check");
        fs::write(&script, b"#!/bin/sh\n").unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o555)).unwrap();
        let pinned = open_source(&source, libc::O_DIRECTORY).unwrap();
        copy_directory(&pinned, Path::new(""), &staged).unwrap();
        assert!(!staged.join(".datum/revision/writer.lock").exists());
        assert_eq!(
            fs::metadata(staged.join("run-check"))
                .unwrap()
                .permissions()
                .mode()
                & 0o7777,
            0o500
        );
        assert_eq!(
            fs::metadata(&script).unwrap().permissions().mode() & 0o7777,
            0o555
        );
        assert_eq!(fs::read(staged.join("project.json")).unwrap(), b"source");
        let occupied = root.join("occupied");
        fs::create_dir(&occupied).unwrap();
        assert!(publish(&staged, &occupied).is_err());
        assert!(occupied.read_dir().unwrap().next().is_none());
        fs::remove_dir_all(&staged).unwrap();
        fs::create_dir(&staged).unwrap();
        std::os::unix::fs::symlink(&occupied, source.join("foreign")).unwrap();
        assert!(copy_directory(&pinned, Path::new(""), &staged).is_err());
        assert!(!staged.join("foreign").exists());
        fs::remove_dir_all(root).unwrap();
    }
}
