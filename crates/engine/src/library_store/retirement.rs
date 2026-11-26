//! Asset visibility belongs to the workspace, independently of exact retained definitions.
use super::*;
use rusqlite::params;

// Historical schema-2 databases already have the transaction ledger. SQLite builds
// this uncorrelated exclusion set once per query, including on a read-only reopen.
pub(super) const VISIBLE_HEADS: &str = "(SELECT w.* FROM workspace_heads w WHERE w.asset_uuid NOT IN
    (SELECT json_extract(result,'$.asset.asset_id') FROM workspace_transactions WHERE operation='retire'))";

pub(super) fn retire(
    conn: &mut Connection,
    id: Uuid,
    expected: u64,
    asset: AssetRevisionRef,
    request: &Value,
) -> Result<Value, EngineError> {
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    if let Some(saved) = v2::retry(&tx, id, request)? {
        return Ok(saved);
    }
    if generation(&tx)? != expected || v2::current(&tx, asset.asset_id)?.as_ref() != Some(&asset) {
        return Err(refusal(
            "Retirement requires the selected revision and current generation",
        ));
    }
    v2::query::verify(&tx)?;
    tx.execute_batch("CREATE UNIQUE INDEX IF NOT EXISTS retired_asset_identity
        ON workspace_transactions(json_extract(result,'$.asset.asset_id')) WHERE operation='retire'")?;
    let already_retired: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM workspace_transactions
        WHERE operation='retire' AND json_extract(result,'$.asset.asset_id')=?1)",
        [asset.asset_id.to_string()],
        |row| row.get(0),
    )?;
    if already_retired {
        return Err(refusal("Asset is already retired"));
    }
    let next = expected
        .checked_add(1)
        .filter(|g| *g <= i64::MAX as u64)
        .ok_or_else(|| refusal("SQL generation exhausted"))?;
    tx.execute("UPDATE store_metadata SET generation=?1", [next])?;
    tx.execute("UPDATE head_state SET generation=?1", [next])?;
    let unchanged = canonical_text(&json!({"heads":[],"roots":[]}))?;
    let result =
        json!({"generation":next,"asset":asset,"visibility":"retired","transaction_id":id});
    tx.execute(
        "INSERT INTO workspace_transactions VALUES(?1,?2,'retire',?3,?4,?5,?5,?6,?7)",
        params![
            id.to_string(),
            writer::request_hash(request)?.as_str(),
            expected,
            next,
            unchanged,
            serde_json::to_string(&result)?,
            serde_json::to_string(request)?
        ],
    )?;
    tx.commit()?;
    Ok(result)
}
