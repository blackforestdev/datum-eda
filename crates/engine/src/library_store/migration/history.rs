//! Stream retained portable history without replacing its bytes or authorship.
use crate::{
    error::EngineError,
    library_assets::{
        AssetDigest, AssetRevisionRef, RecordDomain, decode_metadata,
        lock::ProjectLibraryLock,
        manifest::{LibraryDiscovery, LibraryReleaseManifest},
    },
    substrate::{
        library_asset_operations::{
            LibraryContent, LibraryRecordType, LibraryStateValues, refusal,
        },
        library_asset_resolver::{self, LibraryAssetLimits},
    },
};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, path::Path};
use uuid::Uuid;

#[path = "history/verify.rs"]
mod verification;
pub(super) use verification::{normalize, verify_active};
#[path = "history/measure.rs"]
pub(super) mod measure;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum NormalizationPhase {
    Headers,
    Relations,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct HistoryFile {
    pub relative_path: String,
    pub raw_fingerprint: AssetDigest,
    pub bytes: u64,
    pub record: Option<(LibraryRecordType, AssetDigest)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct HistorySelection {
    pub project_id: Uuid,
    pub project_fingerprint: AssetDigest,
    pub lock_fingerprint: AssetDigest,
    pub catalog_fingerprint: AssetDigest,
    pub catalog: LibraryDiscovery,
    pub lock: ProjectLibraryLock,
    pub catalog_roots: Vec<AssetRevisionRef>,
}

fn read(project: &Path, relative: &str, limit: usize) -> Result<Vec<u8>, EngineError> {
    library_asset_resolver::read_content(project, relative, &BTreeMap::new(), limit)
}

fn documents(project: &Path, limits: LibraryAssetLimits) -> Result<HistorySelection, EngineError> {
    let project_bytes = read(project, "project.json", limits.metadata_bytes)?;
    let project_value: Value = serde_json::from_slice(&project_bytes)?;
    if project_value["schema_version"].as_u64() != Some(2)
        || project_value["library_lock"]["path"].as_str() != Some("library/lock.json")
        || project_value["library_lock"]["schema_version"].as_u64() != Some(1)
    {
        return Err(refusal(
            "retained managed history requires the existing Project manifest V2",
        ));
    }
    let project_id = serde_json::from_value(project_value["uuid"].clone())?;
    let state = LibraryStateValues {
        lock: read(project, "library/lock.json", limits.metadata_bytes)?,
        catalog: read(project, "library/library.json", limits.metadata_bytes)?,
    };
    let (lock, catalog) = state.decode(limits.metadata_bytes)?;
    let manifest_bytes = read(
        project,
        &format!("library/objects/sha256/{}.json", catalog.manifest_ref.hex()),
        limits.metadata_bytes,
    )?;
    let manifest: LibraryReleaseManifest = decode_metadata(&manifest_bytes, limits.metadata_bytes)?;
    catalog.verify_manifest(&manifest)?;
    Ok(HistorySelection {
        project_id,
        project_fingerprint: AssetDigest::blob(&project_bytes),
        lock_fingerprint: AssetDigest::blob(&state.lock),
        catalog_fingerprint: AssetDigest::blob(&state.catalog),
        catalog,
        lock,
        catalog_roots: manifest.roots,
    })
}

fn classify_record(
    relative: &str,
    bytes: &[u8],
    limits: LibraryAssetLimits,
) -> Result<(LibraryRecordType, AssetDigest), EngineError> {
    let name = relative
        .strip_prefix("library/objects/sha256/")
        .and_then(|name| name.strip_suffix(".json"))
        .ok_or_else(|| refusal("unsupported retained record path"))?;
    let digest = AssetDigest::parse(format!("sha256:{name}"))?;
    let (record_type, _) = [
        (
            LibraryRecordType::AssetRevision,
            RecordDomain::AssetRevision,
        ),
        (LibraryRecordType::Provenance, RecordDomain::Provenance),
        (LibraryRecordType::Review, RecordDomain::Review),
        (
            LibraryRecordType::ReleaseManifest,
            RecordDomain::ReleaseManifest,
        ),
    ]
    .into_iter()
    .find(|(_, domain)| AssetDigest::record(*domain, bytes) == digest)
    .ok_or_else(|| {
        refusal("retained record filename differs from its portable domain fingerprint")
    })?;
    LibraryContent::Record {
        record_type,
        fingerprint: digest.as_str().into(),
        bytes: bytes.into(),
    }
    .validate(limits.metadata_bytes, limits.blob_bytes)?;
    Ok((record_type, digest))
}

fn descriptor(
    project: &Path,
    relative: &str,
    limits: LibraryAssetLimits,
) -> Result<HistoryFile, EngineError> {
    let metadata = matches!(
        relative,
        "project.json" | "library/lock.json" | "library/library.json"
    ) || relative.starts_with("library/objects/sha256/");
    let bytes = read(
        project,
        relative,
        if metadata {
            limits.metadata_bytes
        } else {
            limits.blob_bytes
        },
    )?;
    let record = if relative.starts_with("library/objects/sha256/") {
        Some(classify_record(relative, &bytes, limits)?)
    } else {
        if let Some(name) = relative.strip_prefix("library/blobs/sha256/") {
            let digest = AssetDigest::parse(format!("sha256:{name}"))?;
            digest.verify_blob(&bytes)?;
        } else if !matches!(
            relative,
            "project.json" | "library/lock.json" | "library/library.json"
        ) {
            return Err(refusal("unsupported retained history source path"));
        }
        None
    };
    Ok(HistoryFile {
        relative_path: relative.into(),
        raw_fingerprint: AssetDigest::blob(&bytes),
        bytes: bytes.len() as u64,
        record,
    })
}

/// Only one file's bytes and one directory's lightweight names are held at a time.
/// All old manifests and orphan retained records remain history, not just heads.
pub(super) fn enumerate(
    project: &Path,
    limits: LibraryAssetLimits,
    mut emit: impl FnMut(HistoryFile) -> Result<(), EngineError>,
) -> Result<Option<HistorySelection>, EngineError> {
    match std::fs::symlink_metadata(project.join("library")) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let bytes = read(project, "project.json", limits.metadata_bytes)?;
            let manifest: Value = serde_json::from_slice(&bytes)?;
            if manifest["schema_version"].as_u64() == Some(2)
                || manifest.get("library_lock").is_some()
            {
                return Err(refusal("managed Project library history is missing"));
            }
            return Ok(None);
        }
        Err(error) => return Err(error.into()),
        Ok(metadata) if !metadata.is_dir() || metadata.file_type().is_symlink() => {
            return Err(refusal(
                "retained history directory must be regular and owned",
            ));
        }
        Ok(_) => {}
    }
    let before = documents(project, limits)?;
    for relative in ["project.json", "library/lock.json", "library/library.json"] {
        emit(descriptor(project, relative, limits)?)?;
    }
    'directories: for relative in ["library/objects/sha256", "library/blobs/sha256"] {
        let mut directory = project.to_path_buf();
        for component in relative.split('/') {
            directory.push(component);
            let metadata = match std::fs::symlink_metadata(&directory) {
                Ok(metadata) => metadata,
                Err(error)
                    if error.kind() == std::io::ErrorKind::NotFound
                        && relative == "library/blobs/sha256" =>
                {
                    continue 'directories;
                }
                Err(error) => return Err(error.into()),
            };
            if !metadata.is_dir() || metadata.file_type().is_symlink() {
                return Err(refusal(
                    "retained history has a linked or invalid content directory",
                ));
            }
        }
        let mut names = std::fs::read_dir(directory)?
            .map(|entry| entry.map(|entry| entry.file_name()))
            .collect::<Result<Vec<_>, _>>()?;
        names.sort();
        for name in names {
            let name = name
                .to_str()
                .ok_or_else(|| refusal("retained history name is not UTF-8"))?;
            emit(descriptor(project, &format!("{relative}/{name}"), limits)?)?;
        }
    }
    if before != documents(project, limits)? {
        return Err(refusal(
            "managed history lock or catalog changed during enumeration",
        ));
    }
    Ok(Some(before))
}

/// The caller's existing private-job transaction owns publication and its cursor.
pub(super) fn retain(
    conn: &Connection,
    project: &Path,
    file: &HistoryFile,
    limits: LibraryAssetLimits,
) -> Result<(), EngineError> {
    let actual = descriptor(project, &file.relative_path, limits)?;
    if &actual != file {
        return Err(refusal(
            "retained history file changed after its frozen inventory",
        ));
    }
    let bytes = read(
        project,
        &file.relative_path,
        if file.record.is_some() || !file.relative_path.starts_with("library/blobs/") {
            limits.metadata_bytes
        } else {
            limits.blob_bytes
        },
    )?;
    if bytes.len() as u64 != file.bytes || AssetDigest::blob(&bytes) != file.raw_fingerprint {
        return Err(refusal("retained history file changed during bounded copy"));
    }
    if let Some((record_type, digest)) = &file.record {
        super::super::writer::retain_record(
            conn,
            digest.as_str(),
            serde_json::to_value(record_type)?
                .as_str()
                .ok_or_else(|| refusal("invalid history record kind"))?,
            &bytes,
        )?;
    } else {
        super::super::writer::retain_content(
            conn,
            file.raw_fingerprint.as_str(),
            if file.relative_path.starts_with("library/blobs/") {
                "application/octet-stream"
            } else {
                "application/json"
            },
            &bytes,
        )?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "history/tests.rs"]
pub(in crate::library_store::migration) mod tests;
