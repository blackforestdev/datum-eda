//! Admit an immutable source revision without replacing a designer's selected head.
use super::*;
use crate::{
    library_assets::{OriginKind, VerifiedAsset},
    substrate::library_asset_resolver::release::LibraryReleaseSnapshot,
};
use rusqlite::{TransactionBehavior, params};
use std::collections::{BTreeMap, BTreeSet};

fn locator(asset: &VerifiedAsset) -> Result<&str, EngineError> {
    let provenance = asset.provenance();
    if provenance.origin_kind == OriginKind::Migration
        && let [evidence] = provenance.sources.as_slice()
        && evidence.retained_blob.is_some()
        && let Some(locator) = evidence.locator.as_deref().filter(|v| !v.is_empty())
    {
        return Ok(locator);
    }
    Err(refusal(
        "Reconciliation requires sealed migration source evidence",
    ))
}

pub(super) fn retain(
    conn: &mut Connection,
    id: Uuid,
    expected: u64,
    request: &Value,
    incoming: LibraryReleaseSnapshot,
    previous: &[AssetRevisionRef],
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if let Some(result) = write::retry(&tx, id, request)? {
        return Ok(result);
    }
    if generation(&tx)? != expected {
        return Err(refusal("Stale upstream reconciliation generation"));
    }
    super::query::verify_heads(&tx)?;
    let ids = |refs: &[AssetRevisionRef]| refs.iter().map(|r| r.asset_id).collect::<BTreeSet<_>>();
    let expected_ids = ids(previous);
    if previous.is_empty()
        || previous.len() != expected_ids.len()
        || expected_ids != ids(&incoming.manifest.roots)
    {
        return Err(refusal(
            "Incoming roots must match the pinned prior upstream identities",
        ));
    }
    let prior = super::super::closure::resolve(&tx, previous, limits)?;
    let bases: BTreeMap<_, _> = prior.assets.iter().map(|(r, a)| (r.asset_id, a)).collect();
    let mut added = false;
    for (reference, asset) in &incoming.assets {
        let source = locator(asset)?;
        let retained: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM revisions WHERE asset_uuid=?1 AND revision_digest=?2)",
            params![
                reference.asset_id.to_string(),
                reference.revision_id.as_str()
            ],
            |row| row.get(0),
        )?;
        if let Some(base) = bases.get(&reference.asset_id) {
            if asset.revision().kind != base.revision().kind || source != locator(base)? {
                return Err(refusal(
                    "Upstream kind or source locator differs from pinned prior revision",
                ));
            }
        } else if !retained && super::identities::occupied(&tx, reference.asset_id)? {
            return Err(refusal(
                "New upstream dependency collides with an existing identity",
            ));
        }
        added |= !retained;
    }
    let mut next = expected;
    if added {
        write::retain_content(&tx, &incoming, limits)?;
        super::super::writer::projection::retain(&tx, &incoming.assets)?;
        next = expected
            .checked_add(1)
            .filter(|n| *n <= i64::MAX as u64)
            .ok_or_else(|| refusal("SQL generation exhausted"))?;
        tx.execute("UPDATE store_metadata SET generation=?1", [next])?;
        tx.execute("UPDATE head_state SET generation=?1", [next])?;
    }
    super::super::closure::resolve(&tx, &incoming.manifest.roots, limits)?;
    let mut result = response(&tx)?;
    result["transaction_id"] = json!(id);
    result["outcome"] = json!(if added {
        "retained"
    } else {
        "already_retained"
    });
    result["retained_roots"] = json!(incoming.manifest.roots);
    // A source receipt has no before/after selection and no authoring undo step.
    let no_heads = r#"{"heads":[],"roots":[]}"#;
    tx.execute(
        "INSERT INTO workspace_transactions VALUES(?1,?2,'retain_upstream',?3,?4,?5,?5,?6,?7)",
        params![
            id.to_string(),
            super::super::writer::request_hash(request)?.as_str(),
            expected,
            next,
            no_heads,
            serde_json::to_string(&result)?,
            serde_json::to_string(request)?
        ],
    )?;
    tx.commit().map_err(|e| EngineError::Operation(format!("Upstream reconciliation outcome uncertain for request {id}; reconcile identical request: {e}")))?;
    Ok(result)
}
