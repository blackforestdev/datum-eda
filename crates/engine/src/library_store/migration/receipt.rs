//! Durable cutover facts kept in the published database after scratch tables retire.
use super::{adapter_identity, cutover, job};
use crate::{error::EngineError, library_store::refusal};
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use uuid::Uuid;

pub(in crate::library_store) fn exists(conn: &Connection) -> Result<bool, EngineError> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='cutover_receipt')",
        [],
        |r| r.get(0),
    )?)
}

pub(super) fn read(conn: &Connection, id: Uuid) -> Result<Value, EngineError> {
    let raw: String = conn.query_row(
        "SELECT status FROM cutover_receipt WHERE singleton=1",
        [],
        |r| r.get(0),
    )?;
    let mut status: Value = serde_json::from_str(&raw)?;
    if status["job_id"] != json!(id) {
        return Err(refusal("migration job UUID mismatch"));
    }
    status["adapter_matches"] = json!(
        status["adapter_fingerprint"].as_str() == Some(adapter_identity::fingerprint().as_str())
    );
    Ok(status)
}

pub(super) fn coverage(conn: &Connection) -> Result<Value, EngineError> {
    let raw: String = conn.query_row(
        "SELECT source_coverage FROM cutover_receipt WHERE singleton=1",
        [],
        |row| row.get(0),
    )?;
    Ok(serde_json::from_str(&raw)?)
}

/// Called only on the unpublished snapshot. The resumable private job keeps all of its rows.
pub(in crate::library_store) fn retire(conn: &Connection, id: Uuid) -> Result<(), EngineError> {
    let status = job::status(conn, id)?;
    if status["phase"] != "complete" {
        return Err(refusal("cannot retire an incomplete migration"));
    }
    let coverage = cutover::source_coverage(conn)?;
    conn.execute_batch("CREATE TABLE cutover_receipt(singleton INTEGER PRIMARY KEY CHECK(singleton=1),
        status TEXT NOT NULL,source_coverage TEXT NOT NULL);
        CREATE TABLE source_refusals(entry TEXT NOT NULL, refusal TEXT);
        CREATE TABLE source_descriptions(asset_uuid TEXT NOT NULL,name TEXT NOT NULL,description TEXT NOT NULL,PRIMARY KEY(asset_uuid,name));
        INSERT INTO source_refusals SELECT json_object(
          'kind',json_extract(entry,'$.kind'),'name',json_extract(entry,'$.name'),
          'source_key',json_extract(entry,'$.source_key'),'source_kind',json_extract(entry,'$.source_kind'),
          'locator',json_extract(entry,'$.locator'),'source_fingerprint',json_extract(entry,'$.source_fingerprint')),refusal
           FROM migration_inventory WHERE status='refused';")?;
    conn.execute(
        "INSERT INTO cutover_receipt VALUES(1,?1,?2)",
        params![
            serde_json::to_string(&status)?,
            serde_json::to_string(&coverage)?
        ],
    )?;
    crate::library_store::search_metadata::retain_descriptions(conn)?;
    conn.execute_batch("DROP TABLE migration_readiness; DROP TABLE migration_edges;
        DROP TABLE migration_roots; DROP TABLE migration_history_files; DROP TABLE migration_history_sources;
        DROP TABLE migration_members; DROP TABLE migration_payloads; DROP TABLE migration_warning_counts;
        DROP TABLE migration_inventory; DROP TABLE migration_job;")?;
    Ok(())
}
