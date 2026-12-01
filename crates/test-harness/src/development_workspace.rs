//! Shared development paths. Replay inputs use explicitly provisioned private copies.
use std::path::{Component, Path, PathBuf};

/// A family label selects new development scratch output. Registered legacy paths
/// require a provisioned private replay copy; other paths use local recovery maps.
pub fn path(value: impl AsRef<Path>) -> PathBuf {
    let value = value.as_ref();
    if value.is_absolute() || value.starts_with("target") {
        relocated(value)
    } else {
        scratch(value.to_str().expect("workspace family must be UTF-8"))
    }
}

pub(crate) fn checked_external(path: &Path, checkout: &Path) -> Result<PathBuf, String> {
    let resolved = resolved_path(path)?;
    if resolved.starts_with(checkout) {
        return Err("workspace resolves inside checkout".into());
    }
    Ok(resolved)
}

fn resolved_path(path: &Path) -> Result<PathBuf, String> {
    if !path.is_absolute() || path.components().any(|p| matches!(p, Component::ParentDir)) {
        return Err("absolute path without parent traversal required".into());
    }
    let mut ancestor = path;
    let mut tail = Vec::new();
    while !ancestor.exists() {
        if ancestor.is_symlink() {
            return Err("dangling workspace symlink".into());
        }
        tail.push(ancestor.file_name().ok_or("missing workspace ancestor")?);
        ancestor = ancestor.parent().ok_or("missing workspace parent")?;
    }
    let mut resolved = ancestor.canonicalize().map_err(|e| e.to_string())?;
    for part in tail.into_iter().rev() {
        resolved.push(part);
    }
    Ok(resolved)
}

/// New disposable test/capture output, separated from preserved replay inputs.
fn scratch(family: &str) -> PathBuf {
    let checkout = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let base = std::env::var_os("DATUM_DEVELOPMENT_WORKSPACE").map(PathBuf::from);
    scratch_at(base.as_deref(), family, &checkout).expect("invalid development scratch path")
}

pub(crate) fn scratch_at(
    base: Option<&Path>,
    family: &str,
    checkout: &Path,
) -> Result<PathBuf, String> {
    if family.is_empty()
        || !family
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err("invalid scratch family".into());
    }
    let joined = match base {
        Some(base) => {
            if checked_external(base, checkout)? != base {
                return Err("workspace path contains a symlink alias".into());
            }
            base.join("scratch").join(family)
        }
        None => checkout.join(".datum/scratch").join(family),
    };
    let resolved = resolved_path(&joined)?;
    if resolved != joined {
        return Err("scratch path contains a symlink alias".into());
    }
    for key in ["CARGO_TARGET_DIR", "CARGO_BUILD_BUILD_DIR"] {
        let cargo = std::env::var_os(key)
            .map(PathBuf::from)
            .unwrap_or_else(|| checkout.join("target"));
        let cargo = resolved_path(&std::path::absolute(cargo).map_err(|e| e.to_string())?)?;
        if resolved.starts_with(&cargo) || cargo.starts_with(&resolved) {
            return Err("scratch must remain separate from Cargo output".into());
        }
    }
    Ok(resolved)
}

/// Resolve registered aliases through a provisioned copy, with local recovery
/// maps retained for other historical paths. Original setup/source pins stay exact.
fn relocated(path: impl AsRef<Path>) -> PathBuf {
    let checkout = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    if let Some(replay) = replay_path(path.as_ref(), &checkout) {
        return replay.unwrap_or_else(|e| panic!("{e}"));
    }
    let map = std::env::var_os("DATUM_FIXTURE_RELOCATION_MAP")
        .map(PathBuf::from)
        .unwrap_or_else(|| checkout.join(".datum/history-cleanup/target-relocation-map.json"));
    let bytes = std::fs::read(&map)
        .unwrap_or_else(|e| panic!("fixture relocation map {} required: {e}", map.display()));
    let value: serde_json::Value =
        serde_json::from_slice(&bytes).expect("valid fixture relocation map");
    resolve(path.as_ref(), &checkout, &value).unwrap_or_else(|e| panic!("{e}"))
}

const REPLAY_INDEX: &[u8] = include_bytes!("../testdata/selection/s5a_v1/replay-inputs/index.json");

pub(crate) fn replay_relative(path: &Path, checkout: &Path) -> Result<Option<PathBuf>, String> {
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("parent traversal in replay input".into());
    }
    let index: serde_json::Value = serde_json::from_slice(REPLAY_INDEX).unwrap();
    let historical = Path::new(index["legacy_checkout"].as_str().unwrap());
    let relative = if path.is_absolute() {
        path.strip_prefix(checkout)
            .or_else(|_| path.strip_prefix(historical))
            .ok()
    } else {
        Some(path)
    };
    let Some(relative) = relative.and_then(|p| p.strip_prefix("target").ok()) else {
        return Ok(None);
    };
    let Some(family) = relative.components().next() else {
        return Ok(None);
    };
    if index["aliases"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a.as_str().map(Path::new) == Some(Path::new(family.as_os_str())))
    {
        Ok(Some(relative.to_path_buf()))
    } else {
        Ok(None)
    }
}

pub(crate) fn replay_at(root: &Path, relative: &Path, checkout: &Path) -> Result<PathBuf, String> {
    let resolved = checked_external(root, checkout)?;
    if resolved != root {
        return Err("replay input symlink alias refused".into());
    }
    let result = root.join(relative);
    for part in result.ancestors() {
        if part.is_symlink() {
            return Err("replay input symlink ancestor refused".into());
        }
    }
    if relative.is_absolute()
        || relative
            .components()
            .any(|c| matches!(c, Component::ParentDir))
    {
        return Err("invalid replay relative path".into());
    }
    if root.join("index.json").is_symlink() {
        return Err("replay catalogue symlink refused".into());
    }
    let index = std::fs::read(root.join("index.json")).map_err(|e| e.to_string())?;
    if index != REPLAY_INDEX {
        return Err("private replay catalogue differs from tracked inputs".into());
    }
    if !result.exists() {
        return Err(format!("unprovisioned replay path {}", result.display()));
    }
    Ok(result)
}

fn replay_path(path: &Path, checkout: &Path) -> Option<Result<PathBuf, String>> {
    let relative = match replay_relative(path, checkout) {
        Ok(Some(relative)) => relative,
        Ok(None) => return None,
        Err(error) => return Some(Err(error)),
    };
    Some(match std::env::var_os("DATUM_REPLAY_INPUTS") {
        Some(root) => replay_at(Path::new(&root), &relative, checkout),
        None => Err("Provision a fresh private copy with scripts/provision_s5a_replay_inputs.py --output <absolute-external-root> and set DATUM_REPLAY_INPUTS".into()),
    })
}

pub(crate) fn resolve(
    path: &Path,
    checkout: &Path,
    value: &serde_json::Value,
) -> Result<PathBuf, String> {
    if path.components().any(|p| matches!(p, Component::ParentDir)) {
        return Err("parent traversal in fixture path".into());
    }
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        checkout.join(path)
    };
    let relative = absolute
        .strip_prefix(checkout)
        .map_err(|_| "legacy fixture path outside original checkout")?;
    if value["schema_version"] != 1 {
        return Err("unsupported fixture relocation map".into());
    }
    for row in value["collections"]
        .as_array()
        .ok_or("missing relocation collections")?
    {
        let source = row["source_relative"]
            .as_str()
            .ok_or("missing source path")?;
        let source = Path::new(source);
        if !source.starts_with("target")
            || source.components().count() != 2
            || source
                .components()
                .any(|p| !matches!(p, Component::Normal(_)))
        {
            return Err("invalid relocation source collection".into());
        }
        if let Ok(suffix) = relative.strip_prefix(source) {
            if row["disposition"] == "retired-released-test-output" {
                return Err(
                    "released temporary output retired; regenerate with current test".into(),
                );
            }
            if row["state"] != "preserved" {
                return Err("fixture relocation is incomplete".into());
            }
            let destination = Path::new(row["destination"].as_str().ok_or("missing destination")?);
            let destination = checked_external(destination, checkout)?;
            return checked_external(&destination.join(suffix), checkout);
        }
    }
    Err(format!("no preserved relocation for {}", path.display()))
}
