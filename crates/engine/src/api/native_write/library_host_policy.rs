//! Trusted startup location only. No census, conversion or publisher policy.
use crate::substrate::{
    library_asset_operations::refusal, library_asset_resolver::LibraryAssetLimits,
};
use crate::{
    error::EngineError,
    preferences::{InstalledPreferenceLocationProvider, PreferenceLocationProvider},
};
use std::path::PathBuf;

const POLICY_FILE: &str = "datum/library-resource-policy.json";

fn cached_path() -> Result<PathBuf, EngineError> {
    let locations = InstalledPreferenceLocationProvider.locations()?;
    Ok(locations.configuration_base.join(POLICY_FILE))
}

pub(super) fn selected_path() -> Result<Option<PathBuf>, EngineError> {
    // The established explicit host override always wins, including errors.
    // A bad override must not silently fall back to a different profile.
    if let Some(path) = std::env::var_os("DATUM_LIBRARY_RESOURCE_POLICY_FILE") {
        return Ok(Some(path.into()));
    }
    let directories = std::env::var_os("XDG_CONFIG_DIRS")
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "/etc/xdg".into());
    let system_paths = std::env::split_paths(&directories)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(POLICY_FILE));
    for path in std::iter::once(cached_path()?).chain(system_paths) {
        match std::fs::symlink_metadata(&path) {
            Ok(_) => return Ok(Some(path)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error.into()),
        }
    }
    Ok(None)
}

/// Local process bootstrap only. This is not a library request or publisher
/// capability. The CLI must explicitly request installation after measurement;
/// no existing override/profile is replaced, even by a larger observation.
pub(super) fn install_fresh(limits: LibraryAssetLimits) -> Result<PathBuf, EngineError> {
    if std::env::var_os("DATUM_LIBRARY_RESOURCE_POLICY_FILE").is_some() {
        return Err(refusal(
            "explicit host policy override is selected; cached bootstrap cannot replace it",
        ));
    }
    if [
        limits.metadata_bytes,
        limits.blob_bytes,
        limits.files,
        limits.depth,
        limits.total_bytes,
    ]
    .contains(&0)
    {
        return Err(refusal(
            "observed library host policy needs positive finite limits",
        ));
    }
    let path = cached_path()?;
    if selected_path()?.is_some_and(|selected| selected != path) {
        return Err(refusal(
            "a system host policy already exists; cached bootstrap never shadows it",
        ));
    }
    let parent = path
        .parent()
        .ok_or_else(|| refusal("cached host policy has no parent"))?;
    std::fs::create_dir_all(parent)?;
    let stage = parent.join(format!(
        ".library-resource-policy-{}.json",
        uuid::Uuid::new_v4()
    ));
    let result = (|| {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&stage)?;
        serde_json::to_writer_pretty(
            &mut file,
            &serde_json::json!({
                "metadata_bytes":limits.metadata_bytes,"blob_bytes":limits.blob_bytes,
                "files":limits.files,"depth":limits.depth,"total_bytes":limits.total_bytes
            }),
        )?;
        file.sync_all()?;
        std::fs::hard_link(&stage, &path).map_err(|error| {
            if error.kind() == std::io::ErrorKind::AlreadyExists {
                refusal(
                    "cached host policy already exists; bootstrap never overwrites or raises it",
                )
            } else {
                error.into()
            }
        })?;
        std::fs::File::open(parent).and_then(|directory|directory.sync_all()).map_err(|error|
            EngineError::Operation(format!("host policy publication outcome uncertain at {}; inspect before retry: {error}",path.display())))?;
        Ok(path.clone())
    })();
    let _ = std::fs::remove_file(stage);
    result
}
