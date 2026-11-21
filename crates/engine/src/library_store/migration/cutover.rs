//! Validate private engineering closures, then publish a coherent fresh file.
use super::job;
use crate::{
    error::EngineError,
    library_assets::{AssetDigest, AssetRevisionRef},
    substrate::{library_asset_operations::refusal, library_asset_resolver::LibraryAssetLimits},
};
use rusqlite::Connection;
use serde_json::{Value, json};
use std::path::Path;
use uuid::Uuid;

pub(in crate::library_store) fn finish(
    conn: &mut Connection,
    job_id: Uuid,
    store: Uuid,
    destination: &Path,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    let state = job::status(conn, job_id)?;
    if !matches!(state["phase"].as_str(), Some("ready" | "complete")) {
        return Err(refusal(
            "migration must finish every inventory and sealing checkpoint before cutover",
        ));
    }
    if destination.exists() {
        let prior = crate::library_store::open(destination, store, false)?;
        let prior_state = job::status(&prior, job_id)?;
        if prior_state["phase"] != "complete"
            || prior_state["inventory_fingerprint"] != state["inventory_fingerprint"]
        {
            return Err(refusal(
                "migration destination conflicts with this completed job",
            ));
        }
        let mut report = crate::library_store::response(&prior)?;
        report["source_coverage"] = source_coverage(&prior)?;
        report["migration"] = prior_state;
        report["destination"] = json!(destination);
        report["outcome"] = json!("already_published");
        return Ok(report);
    }
    job::verify_adapter(conn)?;
    if state["phase"] == "ready" {
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        job::verify_sources(&tx)?;
        let pending: u64 = tx.query_row(
            "SELECT count(*) FROM migration_payloads WHERE revision_digest IS NULL",
            [],
            |r| r.get(0),
        )?;
        let unfinished: u64 = tx.query_row(
            "SELECT count(*) FROM migration_inventory WHERE status NOT IN ('staged','refused')",
            [],
            |r| r.get(0),
        )?;
        let unmapped: u64 = tx.query_row(
            "SELECT count(*) FROM migration_members WHERE revision_digest IS NULL",
            [],
            |r| r.get(0),
        )?;
        let unfinished_history: u64 = tx.query_row(
            "SELECT count(*) FROM migration_history_files WHERE status!='done'",
            [],
            |r| r.get(0),
        )?;
        if pending != 0 || unfinished != 0 || unmapped != 0 || unfinished_history != 0 {
            return Err(refusal("migration inventory is incomplete"));
        }
        let generation: u64 =
            tx.query_row("SELECT generation FROM store_metadata", [], |r| r.get(0))?;
        if generation != 0 {
            return Err(refusal("private migration destination was edited"));
        }
        let catalog: String =
            tx.query_row("SELECT catalog FROM store_metadata", [], |r| r.get(0))?;
        let catalog: crate::library_assets::manifest::LibraryDiscovery =
            serde_json::from_str(&catalog)?;
        // Private transaction only: all selected identities are visible to
        // contextual owner validation, while no outside reader sees new heads.
        tx.execute("INSERT INTO workspace_heads SELECT asset_uuid,revision_digest,1 FROM migration_payloads",[])?;
        let mut statement = tx.prepare(
            "SELECT asset_uuid,revision_digest FROM migration_payloads ORDER BY asset_uuid",
        )?;
        let rows =
            statement.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
        for row in rows {
            let (id, digest) = row?;
            let reference = AssetRevisionRef {
                asset_id: id
                    .parse()
                    .map_err(|_| refusal("invalid staged asset UUID"))?,
                revision_id: AssetDigest::parse(digest)?,
            };
            // Exact closure and the existing native graph/mapping validators.
            // The next closure replaces this one; catalog payloads never pile up.
            let snapshot = crate::library_store::closure::resolve(
                &tx,
                std::slice::from_ref(&reference),
                limits,
            )?;
            let asset = snapshot
                .assets
                .get(&reference)
                .ok_or_else(|| refusal("migration root verification is incomplete"))?;
            crate::library_store::writer::projection::project(&tx, &reference, asset, 1)?;
        }
        drop(statement);
        crate::library_store::search_metadata::enrich_migrated(&tx)?;
        tx.execute("INSERT INTO collection_members SELECT ?1,p.asset_uuid,p.revision_digest FROM migration_roots r JOIN migration_payloads p USING(asset_uuid)",[catalog.collection_id.to_string()])?;
        tx.execute("UPDATE store_metadata SET generation=1", [])?;
        crate::library_store::schema_v2::seal_heads(&tx, 1)?;
        crate::library_store::v2::query::verify(&tx)?;
        tx.execute(
            "UPDATE migration_job SET phase='complete' WHERE singleton=1",
            [],
        )?;
        tx.commit()?;
    }
    // Existing coherent backup publication refuses overwrites, verifies all
    // retained content, and reports an uncertain post-publication fsync honestly.
    let coverage = source_coverage(conn)?;
    let mut result = crate::library_store::backup::backup(conn, destination, store)?;
    result["source_coverage"] = coverage;
    result["migration"] = job::status(conn, job_id)?;
    result["outcome"] = json!("published");
    Ok(result)
}

/// Count original entries by kind. A publication can succeed even when some
/// sources were refused, and one admitted footprint produces many native assets.
fn source_coverage(conn: &Connection) -> Result<Value, EngineError> {
    let mut query = conn.prepare(
        "SELECT json_extract(entry,'$.kind'),count(*),sum(status='staged'),sum(status='refused')
         FROM migration_inventory GROUP BY 1 ORDER BY 1",
    )?;
    let mut by_kind = serde_json::Map::new();
    let mut complete = true;
    let mut rows = query.query([])?;
    while let Some(row) = rows.next()? {
        let kind: String = row.get(0)?;
        let total: u64 = row.get(1)?;
        let imported: u64 = row.get(2)?;
        let refused: u64 = row.get(3)?;
        complete &= imported == total;
        by_kind.insert(
            kind,
            json!({"total":total,"imported":imported,"refused":refused}),
        );
    }
    Ok(json!({"complete":complete,"by_kind":by_kind}))
}
