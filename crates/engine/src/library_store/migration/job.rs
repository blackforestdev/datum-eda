//! Durable private inventory and source witness for interruptible migration.
//! This journal does not publish heads, switch configuration or alter originals.
use super::inventory::{self, Item, Source};
use crate::{
    error::EngineError, library_assets::encode_metadata,
    substrate::library_asset_operations::refusal,
};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

const DDL: &str = r#"
CREATE TABLE IF NOT EXISTS migration_job(singleton INTEGER PRIMARY KEY CHECK(singleton=1),
 job_uuid TEXT NOT NULL,request TEXT NOT NULL,phase TEXT NOT NULL,
 inventory_digest TEXT NOT NULL,actor TEXT NOT NULL,purpose TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS migration_inventory(source_index INTEGER NOT NULL,
 ordinal INTEGER NOT NULL,entry TEXT NOT NULL,status TEXT NOT NULL,
 refusal TEXT,warnings TEXT NOT NULL DEFAULT '[]',PRIMARY KEY(source_index,ordinal));
CREATE TABLE IF NOT EXISTS migration_warning_counts(warning TEXT PRIMARY KEY,source_count INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS migration_inventory_status ON migration_inventory(status,source_index,ordinal);
CREATE TABLE IF NOT EXISTS migration_payloads(asset_uuid TEXT PRIMARY KEY,
 kind TEXT NOT NULL,payload_digest TEXT NOT NULL,source_digest TEXT NOT NULL,
 locator TEXT NOT NULL,schema_version INTEGER NOT NULL,revision_digest TEXT);
CREATE INDEX IF NOT EXISTS migration_pending_payloads ON migration_payloads(asset_uuid) WHERE revision_digest IS NULL;
CREATE TABLE IF NOT EXISTS migration_members(source_index INTEGER NOT NULL,
 ordinal INTEGER NOT NULL,asset_uuid TEXT NOT NULL,revision_digest TEXT,
 PRIMARY KEY(source_index,ordinal,asset_uuid),
 FOREIGN KEY(source_index,ordinal) REFERENCES migration_inventory(source_index,ordinal),
 FOREIGN KEY(asset_uuid,revision_digest) REFERENCES revisions(asset_uuid,revision_digest) DEFERRABLE INITIALLY DEFERRED);
CREATE INDEX IF NOT EXISTS migration_member_asset_revision ON migration_members(asset_uuid,revision_digest);
CREATE TABLE IF NOT EXISTS migration_edges(owner_uuid TEXT NOT NULL,
 target_uuid TEXT NOT NULL,target_kind TEXT NOT NULL,
 PRIMARY KEY(owner_uuid,target_uuid,target_kind));
CREATE INDEX IF NOT EXISTS migration_edge_target ON migration_edges(target_uuid);
CREATE TABLE IF NOT EXISTS migration_readiness(asset_uuid TEXT PRIMARY KEY,
 remaining INTEGER NOT NULL CHECK(remaining>=0));
CREATE INDEX IF NOT EXISTS migration_ready ON migration_readiness(asset_uuid) WHERE remaining=0;
"#;

pub(in crate::library_store) fn begin(
    conn: &mut Connection,
    job: Uuid,
    sources: &[Source],
    actor: &str,
    purpose: &str,
) -> Result<Value, EngineError> {
    if sources.is_empty() || actor.trim().is_empty() || purpose.trim().is_empty() {
        return Err(refusal(
            "migration needs explicit sources, actor and purpose",
        ));
    }
    let request = serde_json::to_string(&json!({"job":job,"sources":sources,
        "actor":actor,"purpose":purpose,"adapter_identity_version":super::adapter_identity::VERSION,"adapter_fingerprint":super::adapter_identity::fingerprint()}))?;
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    tx.execute_batch(DDL)?;
    super::history_job::install_tables(&tx)?;
    let prior: Option<(String, String)> = tx
        .query_row(
            "SELECT request,phase FROM migration_job WHERE singleton=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    if let Some((prior, phase)) = prior {
        let mut expected: Value = serde_json::from_str(&request)?;
        let mut previous: Value = serde_json::from_str(&prior)?;
        if phase == "complete" {
            // No adapter executes on a sealed retry. Compare all request choices
            // while preserving any historical (or absent) build identity.
            for key in ["adapter_identity_version", "adapter_fingerprint"] {
                expected.as_object_mut().unwrap().remove(key);
                previous
                    .as_object_mut()
                    .ok_or_else(|| refusal("invalid migration job request"))?
                    .remove(key);
            }
        } else {
            super::adapter_identity::verify(&previous)?;
        }
        if previous != expected {
            return Err(refusal("migration job identity conflicts"));
        }
        tx.commit()?;
        return status(conn, job);
    }
    let (generation, heads): (u64, u64) = tx.query_row(
        "SELECT generation,(SELECT count(*) FROM workspace_heads) FROM store_metadata",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    if generation != 0 || heads != 0 {
        return Err(refusal(
            "migration starts only in an empty private destination",
        ));
    }
    let mut witness = Sha256::new();
    let limits = crate::substrate::library_asset_resolver::server_policy()?;
    for (index, source) in sources.iter().enumerate() {
        witness.update(encode_metadata(source)?);
        inventory::enumerate(source, |entry| {
            let encoded = encode_metadata(&entry)?;
            witness.update(&encoded);
            let text = std::str::from_utf8(&encoded)
                .map_err(|_| refusal("migration inventory is not UTF-8"))?;
            tx.execute(
                "INSERT INTO migration_inventory(source_index,ordinal,entry,status,refusal) VALUES(?1,?2,?3,?4,?5)",
                params![
                    index as i64,
                    entry.ordinal,
                    text,
                    entry.declared_status,
                    entry.refusal
                ],
            )?;
            Ok(())
        })?;
        if let Source::ManagedProject { path } = source {
            super::history_job::freeze(&tx, index as i64, path, limits, &mut witness)?;
        }
    }
    let has_history: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM migration_history_sources)",
        [],
        |r| r.get(0),
    )?;
    tx.execute(
        "INSERT INTO migration_job VALUES(1,?1,?2,?3,?4,?5,?6)",
        params![
            job.to_string(),
            request,
            if has_history { "history" } else { "inventory" },
            format!("sha256:{:x}", witness.finalize()),
            actor,
            purpose
        ],
    )?;
    tx.commit()?;
    status(conn, job)
}

pub(in crate::library_store) fn status(conn: &Connection, job: Uuid) -> Result<Value, EngineError> {
    if super::receipt::exists(conn)? {
        return super::receipt::read(conn, job);
    }
    let (id, phase, fingerprint): (String, String, String) = conn.query_row(
        "SELECT job_uuid,phase,inventory_digest FROM migration_job WHERE singleton=1",
        [],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    if id != job.to_string() {
        return Err(refusal("migration job UUID mismatch"));
    }
    let mut statement = conn.prepare(
        "SELECT status,count(*) FROM migration_inventory GROUP BY status ORDER BY status",
    )?;
    let rows = statement.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, u64>(1)?)))?;
    let mut counts = serde_json::Map::new();
    for row in rows {
        let (status, count) = row?;
        counts.insert(status, json!(count));
    }
    let (assets, sealed): (u64, u64) = conn.query_row(
        "SELECT count(*),count(revision_digest) FROM migration_payloads",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let request: String = conn.query_row(
        "SELECT request FROM migration_job WHERE singleton=1",
        [],
        |r| r.get(0),
    )?;
    let request: Value = serde_json::from_str(&request)?;
    let mut warning_counts = serde_json::Map::new();
    let mut warnings =
        conn.prepare("SELECT warning,source_count FROM migration_warning_counts ORDER BY warning")?;
    for row in warnings.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, u64>(1)?)))? {
        let (warning, count) = row?;
        warning_counts.insert(warning, json!(count));
    }
    Ok(
        json!({"job_id":job,"phase":phase,"inventory_fingerprint":fingerprint,
        "adapter_fingerprint":request["adapter_fingerprint"],
        "adapter_identity_version":request["adapter_identity_version"],
        "adapter_matches":super::adapter_identity::matches(&request),
        "warning_counts":warning_counts,
        "inventory_counts":counts,"staged_assets":assets,"sealed_assets":sealed,
        "cutover_complete":phase=="complete"}),
    )
}

pub(super) fn verify_adapter(conn: &Connection) -> Result<(), EngineError> {
    let request: String = conn.query_row(
        "SELECT request FROM migration_job WHERE singleton=1",
        [],
        |r| r.get(0),
    )?;
    let request: Value = serde_json::from_str(&request)?;
    super::adapter_identity::verify(&request)
}

/// Re-enumeration detects additions/removals as well as changed existing bytes.
/// A stale witness is a refusal; it never silently starts a new migration plan.
pub(super) fn verify_sources(conn: &Connection) -> Result<(), EngineError> {
    let (request, expected): (String, String) = conn.query_row(
        "SELECT request,inventory_digest FROM migration_job WHERE singleton=1",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let request: Value = serde_json::from_str(&request)?;
    let sources: Vec<Source> = serde_json::from_value(request["sources"].clone())?;
    let mut witness = Sha256::new();
    let limits = crate::substrate::library_asset_resolver::server_policy()?;
    for source in &sources {
        witness.update(encode_metadata(source)?);
        inventory::enumerate(source, |entry: Item| {
            witness.update(encode_metadata(&entry)?);
            Ok(())
        })?;
        if let Source::ManagedProject { path } = source {
            super::history_job::witness(path, limits, &mut witness)?;
        }
    }
    if format!("sha256:{:x}", witness.finalize()) != expected {
        return Err(refusal(
            "migration sources changed; preserve the private destination and choose a new explicit source plan",
        ));
    }
    Ok(())
}
