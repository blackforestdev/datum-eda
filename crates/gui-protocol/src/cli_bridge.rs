//! Resolve the GUI's CLI companion without silently using an older workspace build.
use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub(super) fn cli_prefix() -> Result<Vec<String>> {
    if let Ok(configured) = std::env::var("EDA_CLI_BIN") {
        let parts: Vec<_> = configured
            .split_whitespace()
            .map(ToOwned::to_owned)
            .collect();
        if !parts.is_empty() {
            return Ok(parts);
        }
    }
    static COMPANION: Mutex<Option<String>> = Mutex::new(None);
    cached_companion(&COMPANION, resolve_companion).map(|binary| vec![binary])
}

fn cached_companion(
    cache: &Mutex<Option<String>>,
    resolve: impl FnOnce() -> Result<String>,
) -> Result<String> {
    // Hold the lock through resolution so concurrent requests cannot launch
    // duplicate builds. Only successful resolution is retained: a guarded build
    // refusal must allow the next ordinary GUI action to try again.
    let mut cached = cache
        .lock()
        .map_err(|_| anyhow::anyhow!("CLI companion resolution lock was poisoned"))?;
    if let Some(binary) = cached.as_ref() {
        return Ok(binary.clone());
    }
    let binary = resolve()?;
    *cached = Some(binary.clone());
    Ok(binary)
}

fn resolve_companion() -> Result<String> {
    resolve_binary_companion("datum-eda", "datum-eda-cli")
}

pub(super) fn resolve_daemon_companion() -> Result<PathBuf> {
    resolve_binary_companion("eda-engine-daemon", "eda-engine-daemon").map(PathBuf::from)
}

fn resolve_binary_companion(name: &str, package: &str) -> Result<String> {
    let exe = std::env::current_exe().context("locate GUI executable")?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .ok();
    let profile_dir =
        executable_profile_directory(&exe).context("locate CLI companion directory")?;
    let binary = profile_dir.join(name);
    // Workspace launches may rebuild only the GUI. Cargo must establish the
    // companion's source freshness, rather than inferring compatibility from
    // the mere existence or modification time of a sibling executable.
    if let Some(root) = root.as_ref().filter(|root| {
        root.join("scripts/run_cargo_guarded.py").is_file()
            && exe.starts_with(root)
            && !companion_inputs_are_current(&binary, root)
    }) {
        let target = profile_dir
            .parent()
            .context("locate workspace target directory")?;
        let profile = match profile_dir.file_name().and_then(|s| s.to_str()) {
            Some("debug") => "dev",
            Some(name) => name,
            None => bail!("invalid workspace build profile"),
        };
        let output = std::process::Command::new("python3")
            .arg(root.join("scripts/run_cargo_guarded.py"))
            .args(["--workload", "interactive", "--target-dir"])
            .arg(target)
            .args([
                "--",
                "cargo",
                "build",
                "--quiet",
                "-p",
                package,
                "--bin",
                name,
                "--profile",
                profile,
            ])
            .current_dir(root)
            .output()
            .context("build matching workspace CLI companion")?;
        if !output.status.success() {
            bail!(
                "matching workspace CLI build failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
    }
    if !binary.is_file() {
        bail!("Datum CLI companion is missing: {}", binary.display());
    }
    Ok(binary.to_string_lossy().into_owned())
}

// Cargo's dependency file names the compiler's complete source inputs. Missing,
// unreadable or escaped paths conservatively require Cargo to check the build.
fn companion_inputs_are_current(binary: &Path, root: &Path) -> bool {
    let Some(built) = std::fs::metadata(binary).and_then(|m| m.modified()).ok() else {
        return false;
    };
    let Ok(dependencies) = std::fs::read_to_string(binary.with_extension("d")) else {
        return false;
    };
    let Some((_, inputs)) = dependencies
        .lines()
        .next()
        .and_then(|line| line.split_once(": "))
    else {
        return false;
    };
    if inputs.contains('\\') || inputs.trim().is_empty() {
        return false;
    }
    let mut paths: std::collections::BTreeSet<PathBuf> =
        inputs.split_whitespace().map(PathBuf::from).collect();
    for path in paths.clone() {
        for parent in path.ancestors().skip(1).take_while(|p| p.starts_with(root)) {
            let manifest = parent.join("Cargo.toml");
            if manifest.is_file() {
                paths.insert(manifest);
            }
        }
    }
    paths.insert(root.join("Cargo.lock"));
    paths.iter().all(|p| {
        std::fs::metadata(p)
            .and_then(|m| m.modified())
            .is_ok_and(|changed| changed <= built)
    })
}

fn executable_profile_directory(exe: &Path) -> Option<PathBuf> {
    let directory = exe.parent()?;
    Some(
        if directory.file_name()? == "deps" {
            directory.parent()?
        } else {
            directory
        }
        .to_owned(),
    )
}

#[cfg(test)]
pub(super) fn resolve_workspace_eda_binary() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    let exe_dir = exe.parent()?;

    let direct = exe_dir.join("datum-eda");
    if direct.is_file() {
        return Some(direct.to_string_lossy().into_owned());
    }

    let deps_sibling = exe_dir.parent()?.join("datum-eda");
    if deps_sibling.is_file() {
        return Some(deps_sibling.to_string_lossy().into_owned());
    }

    None
}

#[cfg(test)]
#[path = "cli_bridge_tests.rs"]
mod tests;
