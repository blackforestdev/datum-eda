//! SQLite snapshot export, verified before publishing a fresh destination.
use super::*;

pub(super) fn backup(
    conn: &Connection,
    destination: &Path,
    id: Uuid,
    upgrade_courtyard_projection: bool,
) -> Result<Value, EngineError> {
    verified_copy(conn, destination, id, upgrade_courtyard_projection, None)
}

pub(super) fn cutover(
    conn: &Connection,
    destination: &Path,
    id: Uuid,
    job: Uuid,
) -> Result<Value, EngineError> {
    verified_copy(conn, destination, id, false, Some(job))
}

fn verified_copy(
    conn: &Connection,
    destination: &Path,
    id: Uuid,
    upgrade_courtyard_projection: bool,
    completed_job: Option<Uuid>,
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
        // The user-selected release stays read-only. All schema writes occur
        // on this newly-created unpublished copy within the verification transaction.
        let mut copy = open_verified(&stage, id, OpenFlags::SQLITE_OPEN_READ_WRITE, false)?;
        let check: String = copy.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
        if check != "ok" {
            return Err(refusal("backup integrity check failed"));
        }
        let tx = copy.transaction()?;
        let limits = crate::substrate::library_asset_resolver::server_policy()?;
        if upgrade_courtyard_projection {
            let role: String = tx.query_row("SELECT role FROM store_metadata", [], |r| r.get(0))?;
            if schema_v2::version(&tx)? != 2 || role != "installed" {
                return Err(refusal(
                    "courtyard projection upgrade requires an installed schema-2 release",
                ));
            }
            // An old derived row, even one with named guards, is no authority
            // for this installation. Rebuild both boundary and picker rows.
            tx.execute_batch("DROP TABLE IF EXISTS main.footprint_courtyard_upgrade")?;
            super::footprint_metadata::rebuild(&tx)?;
        }
        if let Some(job) = completed_job {
            super::migration::receipt::retire(&tx, job)?;
        }
        let mut compacted_layout = false;
        if schema_v2::version(&tx)? == 2 {
            if completed_job.is_none() && !upgrade_courtyard_projection {
                let editable: bool =
                    tx.query_row("SELECT role='workspace' FROM store_metadata", [], |r| {
                        r.get(0)
                    })?;
                if editable {
                    compacted_layout = schema_v2::layout::compact_backup(&tx)?;
                }
            }
            super::v2::query::verify(&tx)?;
            verify_contents(&tx, limits)?;
        } else {
            reader::snapshot(&tx, limits)?;
        }
        let mut report = response(&tx)?;
        tx.commit()?;
        if completed_job.is_some() || compacted_layout {
            copy.execute_batch("VACUUM")?;
            let integrity: String = copy.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
            if integrity != "ok" {
                return Err(refusal("compacted backup failed integrity verification"));
            }
        }
        drop(copy);
        if completed_job.is_some() || compacted_layout {
            std::fs::File::open(&stage)?.sync_all()?;
        }
        if upgrade_courtyard_projection {
            std::fs::File::open(&stage)?.sync_all()?;
            report["courtyard_projection_upgraded"] = json!(true);
        }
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

fn verify_contents(
    conn: &Connection,
    limits: crate::substrate::library_asset_resolver::LibraryAssetLimits,
) -> Result<(), EngineError> {
    let foreign: i64 =
        conn.query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |r| {
            r.get(0)
        })?;
    if foreign != 0 {
        return Err(refusal("SQL backup has invalid foreign-key references"));
    }
    let mut statement = conn.prepare("SELECT digest FROM content ORDER BY digest")?;
    for row in statement.query_map([], |r| r.get::<_, String>(0))? {
        let digest = AssetDigest::parse(row?)?;
        let bytes = reader::read(
            conn,
            "content",
            digest.as_str(),
            limits.blob_bytes.max(limits.metadata_bytes),
            &mut 0,
            limits.total_bytes,
        )?;
        digest.verify_blob(&bytes)?;
    }
    let mut statement = conn.prepare("SELECT digest,type FROM records ORDER BY digest")?;
    for row in statement.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
        let (digest, kind) = row?;
        let bytes = reader::read(
            conn,
            "records",
            &digest,
            limits.metadata_bytes,
            &mut 0,
            limits.total_bytes,
        )?;
        let record_type: crate::substrate::library_asset_operations::LibraryRecordType =
            serde_json::from_value(json!(kind))?;
        crate::substrate::library_asset_operations::LibraryContent::Record {
            record_type,
            fingerprint: digest,
            bytes,
        }
        .validate(limits.metadata_bytes, limits.blob_bytes)?;
    }
    Ok(())
}
