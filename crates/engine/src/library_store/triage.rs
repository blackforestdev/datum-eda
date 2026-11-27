//! Authoritative review facts about exact revisions. A grade never rewrites its subject.
use super::*;
use crate::substrate::library_asset_resolver::LibraryAssetLimits;
use rusqlite::params;

pub(super) fn install(conn: &Connection) -> Result<(), EngineError> {
    // The transaction history predates this marker. It also lets recovery
    // recognize a graded store whose disposable tables have all been lost.
    if !exists(conn)? && authority_expected(conn)? {
        return Err(refusal(
            "authoritative triage records missing; restore the store",
        ));
    }
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS triage_authority(singleton INTEGER PRIMARY KEY CHECK(singleton=1));
        INSERT OR IGNORE INTO triage_authority VALUES(1);
        CREATE TABLE IF NOT EXISTS asset_triage(
            asset_uuid TEXT NOT NULL,revision_digest TEXT NOT NULL,criterion TEXT NOT NULL CHECK(length(trim(criterion))>0),
            state TEXT NOT NULL CHECK(state IN ('pass','fail','pending','not_applicable')),
            basis TEXT NOT NULL CHECK(state NOT IN ('pass','fail') OR length(trim(basis,char(9,10,11,12,13,32)))>0),
            recorded_at TEXT NOT NULL CHECK(length(trim(recorded_at))>0),
            PRIMARY KEY(asset_uuid,revision_digest,criterion),
            FOREIGN KEY(asset_uuid,revision_digest) REFERENCES revisions(asset_uuid,revision_digest)
        ) WITHOUT ROWID;"
    )?;
    Ok(())
}

pub(super) fn authority_expected(conn: &Connection) -> Result<bool, EngineError> {
    if super::footprint_metadata::has_origin_columns(conn)? {
        return Ok(true);
    }
    let (marker, history): (bool, bool) = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='triage_authority'),
          EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='workspace_transactions')",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    if marker || !history {
        return Ok(marker);
    }
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM workspace_transactions WHERE operation='record_triage')",
        [],
        |r| r.get(0),
    )?)
}

pub(super) fn exists(conn: &Connection) -> Result<bool, EngineError> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='asset_triage')",
        [],
        |r| r.get(0),
    )?)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Finding {
    pub(super) criterion: String,
    state: String,
    basis: String,
    recorded_at: String,
}

pub(super) fn record(
    conn: &mut Connection,
    request_id: Uuid,
    expected: u64,
    reference: &AssetRevisionRef,
    finding: Finding,
    request: &Value,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    install(&tx)?;
    if canonical_text(request)?.len() > limits.metadata_bytes {
        return Err(refusal("triage finding exceeds host metadata admission"));
    }
    if let Some(result) = v2::retry(&tx, request_id, request)? {
        return Ok(result);
    }
    if expected != generation(&tx)? {
        return Err(refusal("stale triage generation"));
    }
    v2::query::verify(&tx)?;
    super::courtyard_migration::upgrade_writable_projection(&tx)?;
    if !super::footprint_metadata::has_origin_columns(&tx)? {
        super::footprint_metadata::rebuild(&tx)?;
    }
    super::footprint_metadata::physical_source(&tx)?;
    if finding.criterion.trim().is_empty()
        || finding.recorded_at.trim().is_empty()
        || (matches!(finding.state.as_str(), "pass" | "fail") && finding.basis.trim().is_empty())
    {
        return Err(refusal(
            "triage needs a named criterion and time, and a basis for every grade",
        ));
    }
    tx.execute(
        "INSERT INTO asset_triage(asset_uuid,revision_digest,criterion,state,basis,recorded_at)
        VALUES(?1,?2,?3,?4,?5,?6) ON CONFLICT(asset_uuid,revision_digest,criterion)
        DO UPDATE SET state=excluded.state,basis=excluded.basis,recorded_at=excluded.recorded_at",
        params![
            reference.asset_id.to_string(),
            reference.revision_id.as_str(),
            finding.criterion,
            finding.state,
            finding.basis,
            finding.recorded_at
        ],
    )?;
    let next = expected
        .checked_add(1)
        .ok_or_else(|| refusal("triage generation overflow"))?;
    tx.execute("UPDATE store_metadata SET generation=?1", [next])?;
    // Membership, roots and their digests were verified in the same write transaction.
    tx.execute("UPDATE head_state SET generation=?1", [next])?;
    let result = json!({"generation":next,"asset":reference,"criterion":finding.criterion,"state":finding.state,
        "basis":finding.basis,"recorded_at":finding.recorded_at});
    let unchanged = canonical_text(&json!({"heads":[],"roots":[]}))?;
    tx.execute(
        "INSERT INTO workspace_transactions VALUES(?1,?2,'record_triage',?3,?4,?5,?5,?6,?7)",
        params![
            request_id.to_string(),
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

pub(super) fn load(
    conn: &Connection,
    reference: &AssetRevisionRef,
    limits: LibraryAssetLimits,
    bytes_used: usize,
) -> Result<Vec<Value>, EngineError> {
    if !exists(conn)? {
        if authority_expected(conn)? {
            return Err(refusal(
                "authoritative triage records missing; restore the store",
            ));
        }
        return Ok(vec![]);
    }
    let (count,bytes,max_row):(usize,usize,usize)=conn.query_row(
        "SELECT count(*),coalesce(sum(n),0),coalesce(max(n),0) FROM
        (SELECT length(CAST(json_object('criterion',criterion,'state',state,'basis',basis,'recorded_at',recorded_at) AS BLOB)) AS n
         FROM asset_triage WHERE asset_uuid=?1 AND revision_digest=?2)",
        params![reference.asset_id.to_string(),reference.revision_id.as_str()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
    if count > limits.files
        || max_row > limits.metadata_bytes
        || bytes > limits.total_bytes.saturating_sub(bytes_used)
    {
        return Err(refusal("revision triage exceeds host admission"));
    }
    let mut stmt = conn.prepare(
        "SELECT criterion,state,basis,recorded_at FROM asset_triage
        WHERE asset_uuid=?1 AND revision_digest=?2 ORDER BY criterion",
    )?;
    let items = stmt
        .query_map(
            params![
                reference.asset_id.to_string(),
                reference.revision_id.as_str()
            ],
            |row| {
                Ok(
                    json!({"criterion":row.get::<_,String>(0)?,"state":row.get::<_,String>(1)?,
            "basis":row.get::<_,String>(2)?,"recorded_at":row.get::<_,String>(3)?}),
                )
            },
        )?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(items)
}
