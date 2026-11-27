//! Frozen source enumeration. Full counts are job metadata, never one payload read.
use crate::{
    error::EngineError,
    library_assets::{AssetDigest, AssetKind},
    substrate::library_asset_operations::refusal,
};
use serde::{Deserialize, Serialize};
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Source {
    BundledNative,
    NativePool { path: PathBuf },
    ManagedProject { path: PathBuf },
    InstalledFootprints { path: PathBuf },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Item {
    pub ordinal: u64,
    pub source_key: String,
    pub source_kind: String,
    pub locator: PathBuf,
    pub name: String,
    pub kind: AssetKind,
    pub source_fingerprint: String,
    pub source_bytes: u64,
    pub declared_asset_id: Option<Uuid>,
    pub declared_status: String,
    pub refusal: Option<String>,
}

pub(super) fn enumerate(
    source: &Source,
    mut emit: impl FnMut(Item) -> Result<(), EngineError>,
) -> Result<u64, EngineError> {
    let mut ordinal = 0u64;
    match source {
        Source::BundledNative => {
            let catalog = crate::import::library_bundle::catalog()?;
            for library in &catalog.libraries {
                for entry in &library.symbols {
                    use crate::import::kicad_library::bundle_format::BundleEntryOutcome;
                    let (id, status, reason, bytes, fingerprint) = match &entry.outcome {
                        BundleEntryOutcome::Converted {
                            symbol_id,
                            payload_bytes,
                            payload_hash,
                            ..
                        } => (
                            Some(*symbol_id),
                            "pending",
                            None,
                            *payload_bytes,
                            payload_hash.clone(),
                        ),
                        BundleEntryOutcome::Refused { reason } => (
                            None,
                            "refused",
                            Some(reason.clone()),
                            0,
                            library.source_hash.clone().unwrap_or_default(),
                        ),
                    };
                    emit(Item {
                        ordinal,
                        source_key: format!("{}#{}", library.source.display(), entry.name),
                        source_kind: "bundled_native".into(),
                        locator: library.source.clone(),
                        name: entry.name.clone(),
                        kind: AssetKind::Symbol,
                        source_fingerprint: fingerprint,
                        source_bytes: bytes,
                        declared_asset_id: id,
                        declared_status: status.into(),
                        refusal: reason,
                    })?;
                    ordinal = ordinal
                        .checked_add(1)
                        .ok_or_else(|| refusal("inventory count overflow"))?;
                }
            }
        }
        Source::NativePool { path } | Source::ManagedProject { path } => {
            let pool = if matches!(source, Source::ManagedProject { .. }) {
                regular_directory(path)?;
                let pool = path.join("pool");
                // An acquired library can contain immutable revisions before
                // the designer activates anything into the project pool.
                if matches!(std::fs::symlink_metadata(&pool), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
                {
                    regular_directory(&path.join("library"))?;
                    return Ok(0);
                }
                pool
            } else {
                path.clone()
            };
            regular_directory(&pool)?;
            for (directory, kind) in [
                ("units", AssetKind::Unit),
                ("symbols", AssetKind::Symbol),
                ("entities", AssetKind::Entity),
                ("padstacks", AssetKind::Padstack),
                ("packages", AssetKind::Package),
                ("footprints", AssetKind::Footprint),
            ]
            .into_iter()
            .chain(
                crate::pool::artwork_kind::KINDS
                    .iter()
                    .map(|k| (k.pool, AssetKind::Artwork(*k))),
            )
            .chain([
                ("pin_pad_maps", AssetKind::PinPadMap),
                ("parts", AssetKind::Part),
            ]) {
                let directory = pool.join(directory);
                if !directory.exists() {
                    continue;
                }
                walk(&directory, &mut |file| {
                    if file.extension().and_then(|e| e.to_str()) != Some("json") {
                        return Ok(());
                    }
                    let (hash, bytes) = fingerprint(file)?;
                    emit(Item {
                        ordinal,
                        source_key: file
                            .to_str()
                            .ok_or_else(|| refusal("native source path is not UTF-8"))?
                            .into(),
                        source_kind: if matches!(source, Source::ManagedProject { .. }) {
                            "managed_project".into()
                        } else {
                            "native_pool".into()
                        },
                        locator: file.to_owned(),
                        name: file
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("")
                            .into(),
                        kind,
                        source_fingerprint: hash,
                        source_bytes: bytes,
                        declared_asset_id: None,
                        declared_status: "pending".into(),
                        refusal: None,
                    })?;
                    ordinal = ordinal
                        .checked_add(1)
                        .ok_or_else(|| refusal("inventory count overflow"))?;
                    Ok(())
                })?;
            }
        }
        Source::InstalledFootprints { path } => {
            regular_directory(path)?;
            walk(path, &mut |file| {
                if file.extension().and_then(|e| e.to_str()) != Some("kicad_mod") {
                    return Ok(());
                }
                let (hash, bytes) = fingerprint(file)?;
                emit(Item {
                    ordinal,
                    source_key: file
                        .to_str()
                        .ok_or_else(|| refusal("footprint source path is not UTF-8"))?
                        .into(),
                    source_kind: "installed_footprints".into(),
                    locator: file.to_owned(),
                    name: file
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("")
                        .into(),
                    kind: AssetKind::Footprint,
                    source_fingerprint: hash,
                    source_bytes: bytes,
                    declared_asset_id: None,
                    declared_status: "pending".into(),
                    refusal: None,
                })?;
                ordinal = ordinal
                    .checked_add(1)
                    .ok_or_else(|| refusal("inventory count overflow"))?;
                Ok(())
            })?;
        }
    }
    Ok(ordinal)
}

fn regular_directory(path: &Path) -> Result<(), EngineError> {
    if !path.is_absolute() {
        return Err(refusal("migration source needs an absolute frozen path"));
    }
    let metadata = std::fs::symlink_metadata(path)?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(refusal(
            "migration source directory must be explicit and regular",
        ));
    }
    Ok(())
}

fn walk(
    path: &Path,
    emit: &mut impl FnMut(&Path) -> Result<(), EngineError>,
) -> Result<(), EngineError> {
    regular_directory(path)?;
    // Only one directory's lightweight entries are held. No native payload or
    // whole source tree is loaded for deterministic path ordering.
    let mut entries = std::fs::read_dir(path)?
        .map(|e| e.map(|e| e.path()))
        .collect::<Result<Vec<_>, _>>()?;
    entries.sort();
    for entry in entries {
        let metadata = std::fs::symlink_metadata(&entry)?;
        if metadata.file_type().is_symlink() {
            return Err(refusal(format!(
                "migration source symlink requires explicit disposition: {}",
                entry.display()
            )));
        }
        if metadata.is_dir() {
            walk(&entry, emit)?;
        } else if metadata.is_file() {
            emit(&entry)?;
        }
    }
    Ok(())
}

pub(super) fn fingerprint(path: &Path) -> Result<(String, u64), EngineError> {
    use sha2::{Digest, Sha256};
    let before = std::fs::symlink_metadata(path)?;
    if !before.is_file() || before.file_type().is_symlink() {
        return Err(refusal("migration input is not a regular file"));
    }
    let mut source = File::open(path)?;
    let mut buffer = [0u8; 65536];
    let mut hash = Sha256::new();
    let mut size = 0u64;
    loop {
        let n = source.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
        size = size
            .checked_add(n as u64)
            .ok_or_else(|| refusal("source size overflow"))?;
    }
    let after = source.metadata()?;
    if size != before.len()
        || after.len() != before.len()
        || before.modified()? != after.modified()?
    {
        return Err(refusal("migration source changed while fingerprinting"));
    }
    Ok((
        AssetDigest::parse(format!("sha256:{:x}", hash.finalize()))?
            .as_str()
            .into(),
        size,
    ))
}
