//! SQLite snapshot export, verified before publishing a fresh destination.
use super::*;

pub(super) fn backup(
    conn: &Connection,
    destination: &Path,
    id: Uuid,
) -> Result<Value, EngineError> {
    let destination_text = destination
        .to_str()
        .ok_or_else(|| refusal("backup destination must be UTF-8"))?;
    if destination.exists() {
        return Err(refusal("backup destination already exists"));
    }
    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let metadata = std::fs::symlink_metadata(parent)?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(refusal("backup parent must be a regular directory"));
    }
    let stage = parent.join(format!(".datum-library-backup-{}.sqlite", Uuid::new_v4()));
    let stage_text = stage
        .to_str()
        .ok_or_else(|| refusal("backup path must be UTF-8"))?;
    let result = (|| {
        // VACUUM INTO uses SQLite's coherent read snapshot, not a main-file copy.
        conn.execute("VACUUM INTO ?1", [stage_text])?;
        std::fs::File::open(&stage)?.sync_all()?;
        let mut copy = open(&stage, id, false)?;
        let check: String = copy.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
        if check != "ok" {
            return Err(refusal("backup integrity check failed"));
        }
        let tx = copy.transaction()?;
        reader::snapshot(
            &tx,
            crate::substrate::library_asset_resolver::server_policy()?,
        )?;
        let mut report = response(&tx)?;
        tx.commit()?;
        drop(copy);
        // Hard-link publication is atomic and refuses an existing destination.
        std::fs::hard_link(&stage, destination)?;
        std::fs::File::open(parent).and_then(|directory|directory.sync_all()).map_err(|error|
            EngineError::Operation(format!("library backup outcome uncertain after publication at {destination_text}; inspect the existing destination before retry, do not overwrite it: {error}")))?;
        report["destination"] = json!(destination_text);
        Ok(report)
    })();
    let _ = std::fs::remove_file(&stage);
    result
}
