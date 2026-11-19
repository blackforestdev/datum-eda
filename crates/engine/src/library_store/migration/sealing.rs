//! Dependency-first baseline sealing, with one immutable revision per checkpoint.
use super::payload::{self, NativeInput};
use crate::{
    error::EngineError,
    library_assets::{AssetDigest, AssetKind, AssetRevisionRef},
    substrate::{
        library_asset_operations::{LibraryContent, refusal},
        library_asset_resolver::LibraryAssetLimits,
    },
};
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::BTreeMap;

/// Initialize only at the durable inventory-to-sealing transition. Resuming a
/// sealing job uses these checkpointed counts rather than rescanning blockers.
pub(super) fn prepare(conn: &Connection) -> Result<(), EngineError> {
    conn.execute(
        "INSERT INTO migration_readiness(asset_uuid,remaining) \
         SELECT p.asset_uuid,(SELECT count(*) FROM migration_edges e \
         LEFT JOIN migration_payloads t ON t.asset_uuid=e.target_uuid \
         WHERE e.owner_uuid=p.asset_uuid AND \
         (t.revision_digest IS NULL OR t.kind!=e.target_kind)) \
         FROM migration_payloads p WHERE p.revision_digest IS NULL",
        [],
    )?;
    Ok(())
}

pub(super) fn next(conn: &mut Connection, limits: LibraryAssetLimits) -> Result<bool, EngineError> {
    // The partial ready index skips blocked owners entirely. A sealed target
    // wakes only its indexed users, in the same transaction as its checkpoint.
    // Lock before selection so concurrent checkpoint calls cannot seal the
    // same ready item and decrement its users twice.
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let next:Option<(String,String,String,String,String,u32)>=tx.query_row(
        "SELECT p.asset_uuid,p.kind,p.payload_digest,p.source_digest,p.locator,p.schema_version \
         FROM migration_readiness r INDEXED BY migration_ready \
         JOIN migration_payloads p ON p.asset_uuid=r.asset_uuid \
         WHERE r.remaining=0 AND p.revision_digest IS NULL \
         ORDER BY r.asset_uuid LIMIT 1",[],
        |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?)),
    ).optional()?;
    let Some((id, kind, payload_digest, source_digest, locator, schema_version)) = next else {
        let waiting: u64 = tx.query_row(
            "SELECT count(*) FROM migration_payloads WHERE revision_digest IS NULL",
            [],
            |r| r.get(0),
        )?;
        if waiting != 0 {
            return Err(refusal(
                "migration dependencies are missing, conflicting or cyclic; preserve the job and resolve its explicit source plan",
            ));
        }
        return Ok(false);
    };
    let (actor, purpose): (String, String) = tx.query_row(
        "SELECT actor,purpose FROM migration_job WHERE singleton=1",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let mut used = 0;
    let payload = crate::library_store::reader::read(
        &tx,
        "content",
        &payload_digest,
        limits.blob_bytes,
        &mut used,
        limits.total_bytes,
    )?;
    let source = crate::library_store::reader::read(
        &tx,
        "content",
        &source_digest,
        limits.blob_bytes,
        &mut used,
        limits.total_bytes,
    )?;
    AssetDigest::parse(payload_digest)?.verify_blob(&payload)?;
    AssetDigest::parse(source_digest)?.verify_blob(&source)?;
    let kind: AssetKind = serde_json::from_value(serde_json::json!(kind))?;
    let sealed = payload::seal(
        NativeInput {
            kind,
            payload,
            source: source.into(),
            locator,
            schema_version,
        },
        &actor,
        &purpose,
        None,
        limits,
        |target, target_kind| {
            let (kind,digest):(String,String)=tx.query_row(
                "SELECT kind,revision_digest FROM migration_payloads WHERE asset_uuid=?1 AND revision_digest IS NOT NULL",
                [target.to_string()],|r|Ok((r.get(0)?,r.get(1)?)))?;
            if serde_json::from_value::<AssetKind>(serde_json::json!(kind))? != target_kind {
                return Err(refusal("migration dependency kind conflicts"));
            }
            Ok(AssetRevisionRef {
                asset_id: target,
                revision_id: AssetDigest::parse(digest)?,
            })
        },
    )?;
    if sealed.reference.asset_id.to_string() != id {
        return Err(refusal("staged migration identity changed"));
    }
    for content in sealed.content {
        match content {
            LibraryContent::Blob { fingerprint, bytes } => {
                crate::library_store::writer::retain_content(
                    &tx,
                    &fingerprint,
                    "application/octet-stream",
                    &bytes,
                )?
            }
            LibraryContent::Record {
                fingerprint,
                record_type,
                bytes,
            } => {
                let kind=match record_type {
                    crate::substrate::library_asset_operations::LibraryRecordType::AssetRevision=>"asset-revision",
                    crate::substrate::library_asset_operations::LibraryRecordType::Provenance=>"provenance",
                    _=>return Err(refusal("unexpected migration record type")),
                };
                crate::library_store::writer::retain_record(&tx, &fingerprint, kind, &bytes)?;
            }
        }
    }
    let reference = sealed.reference;
    crate::library_store::writer::projection::retain(
        &tx,
        &BTreeMap::from([(reference.clone(), sealed.asset)]),
    )?;
    tx.execute("UPDATE migration_payloads SET revision_digest=?1 WHERE asset_uuid=?2 AND revision_digest IS NULL",
        params![reference.revision_id.as_str(),reference.asset_id.to_string()])?;
    tx.execute("UPDATE migration_members SET revision_digest=?1 WHERE asset_uuid=?2 AND revision_digest IS NULL",
        params![reference.revision_id.as_str(),reference.asset_id.to_string()])?;
    tx.execute(
        "UPDATE migration_readiness SET remaining=remaining-1 \
         WHERE asset_uuid IN(SELECT owner_uuid FROM migration_edges \
         WHERE target_uuid=?1 AND target_kind=?2)",
        params![
            reference.asset_id.to_string(),
            serde_json::to_value(kind)?.as_str().unwrap()
        ],
    )?;
    tx.execute(
        "DELETE FROM migration_readiness WHERE asset_uuid=?1",
        [reference.asset_id.to_string()],
    )?;
    tx.commit()?;
    Ok(true)
}
