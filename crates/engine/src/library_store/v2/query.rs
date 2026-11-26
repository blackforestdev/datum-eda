//! Paged SQL metadata over the authoritative generation; no payload scans.
use super::*;

pub(crate) fn verify_heads(conn: &Connection) -> Result<(), EngineError> {
    let (epoch, expected, count): (u64, String, u64) = conn.query_row(
        "SELECT generation,heads_digest,head_count FROM head_state",
        [],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    if epoch != generation(conn)? {
        return Err(refusal("SQL catalog generation witness is stale"));
    }
    let (actual, actual_count) = schema_v2::refs_digest(conn, false)?;
    if actual.as_str() != expected || count != actual_count {
        return Err(refusal(
            "SQL head projection is incomplete for its committed generation",
        ));
    }
    let (expected_roots, expected_count): (String, u64) =
        conn.query_row("SELECT roots_digest,root_count FROM head_state", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })?;
    let (actual_roots, actual_count) = schema_v2::refs_digest(conn, true)?;
    if actual_roots.as_str() != expected_roots || actual_count != expected_count {
        return Err(refusal(
            "SQL root projection is incomplete for its committed generation",
        ));
    }
    let bad_roots:i64=conn.query_row("SELECT count(*) FROM collection_members r LEFT JOIN workspace_heads h ON h.asset_uuid=r.asset_uuid AND h.revision_digest=r.revision_digest WHERE h.asset_uuid IS NULL",[],|r|r.get(0))?;
    if bad_roots != 0 {
        return Err(refusal("SQL root is not its committed active revision"));
    }
    Ok(())
}

pub(crate) fn verify(conn: &Connection) -> Result<(), EngineError> {
    verify_heads(conn)?;
    let bad:i64=conn.query_row("SELECT (SELECT count(*) FROM workspace_heads h LEFT JOIN search_documents s USING(asset_uuid) WHERE s.asset_uuid IS NULL OR s.revision_digest!=h.revision_digest OR s.generation!=h.generation)+(SELECT count(*) FROM search_documents s LEFT JOIN workspace_heads h USING(asset_uuid) WHERE h.asset_uuid IS NULL)",[],|r|r.get(0))?;
    if bad != 0 {
        return Err(refusal("SQL search projection is incomplete"));
    }
    Ok(())
}

pub(super) fn inspect(
    conn: &mut Connection,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    let tx = conn.transaction()?;
    verify(&tx)?;
    let mut result = response(&tx)?;
    let digest: String = tx.query_row("SELECT heads_digest FROM head_state", [], |r| r.get(0))?;
    let revisions: u64 = tx.query_row("SELECT count(*) FROM revisions", [], |r| r.get(0))?;
    // Legacy caller compatibility uses one bounded first page. New callers use
    // generation-qualified roots paging; no giant portable manifest is decoded.
    let visible = super::super::retirement::VISIBLE_HEADS;
    let root_source =
        format!("FROM collection_members c JOIN {visible} h USING(asset_uuid,revision_digest)");
    let mut stmt = tx.prepare(&format!(
        "SELECT asset_uuid,revision_digest {root_source} ORDER BY asset_uuid LIMIT ?1"
    ))?;
    let mut page = Vec::new();
    for row in stmt.query_map([limits.files as i64], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
    })? {
        let (id, revision) = row?;
        page.push(json!({"asset_id":id,"revision_id":revision}));
    }
    drop(stmt);
    result["schema_version"] = json!(2);
    result["retained_revisions"] = json!(revisions);
    result["roots"] = json!(page);
    result["roots_complete"] =
        json!(page.len() as u64 == result["root_count"].as_u64().unwrap_or_default());
    result["closure_digest"] = json!(digest);
    result["catalog_scope"] = json!("retained_legacy_exchange_baseline_only");
    tx.commit()?;
    Ok(result)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn search_kind(
    conn: &mut Connection,
    text: &str,
    offset: usize,
    limit: usize,
    expected: Option<u64>,
    kind: Option<&str>,
    include_unavailable: bool,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    validate_search(text, offset, limit, expected, kind, limits)?;
    let tx = conn.transaction()?;
    let result = search_snapshot(
        &tx,
        text,
        offset,
        limit,
        expected,
        kind,
        include_unavailable,
        true,
    )?;
    tx.commit()?;
    Ok(result)
}

pub(crate) fn validate_search(
    text: &str,
    offset: usize,
    limit: usize,
    expected: Option<u64>,
    kind: Option<&str>,
    limits: LibraryAssetLimits,
) -> Result<(), EngineError> {
    if limit == 0
        || limit > limits.files
        || limit > i64::MAX as usize
        || offset > i64::MAX as usize
        || text.len() > limits.metadata_bytes
    {
        return Err(refusal("SQL metadata page exceeds host policy"));
    }
    if offset != 0 && expected.is_none() {
        return Err(refusal("continued SQL page needs its exact generation"));
    }
    if let Some(kind) = kind {
        let _: crate::library_assets::AssetKind = serde_json::from_value(json!(kind))?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn search_snapshot(
    tx: &Connection,
    text: &str,
    offset: usize,
    limit: usize,
    expected: Option<u64>,
    kind: Option<&str>,
    include_unavailable: bool,
    verify_required: bool,
) -> Result<Value, EngineError> {
    let current = generation(&tx)?;
    if expected.is_some_and(|g| g != current) {
        return Err(refusal("SQL metadata generation changed; restart paging"));
    }
    if verify_required {
        verify(tx)?;
    }
    let (entries, total) = super::search::page(tx, text, offset, limit, kind, include_unavailable)?;
    let next = if offset.saturating_add(entries.len()) < total && !entries.is_empty() {
        Some(
            offset
                .checked_add(limit)
                .ok_or_else(|| refusal("SQL page offset overflow"))?,
        )
    } else {
        None
    };
    let mut result = response(&tx)?;
    result["results"] = json!(entries);
    result["total_matches"] = json!(total);
    result["include_unavailable"] = json!(include_unavailable);
    result["next_offset"] = json!(next);
    result["complete"] = json!(true);
    Ok(result)
}

pub(super) fn history(
    conn: &mut Connection,
    id: Uuid,
    offset: usize,
    limit: usize,
    expected: Option<u64>,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    if limit == 0 || limit > limits.files || offset > i64::MAX as usize || limit > i64::MAX as usize
    {
        return Err(refusal("history page exceeds host policy"));
    }
    if offset != 0 && expected.is_none() {
        return Err(refusal("continued history needs generation"));
    }
    let tx = conn.transaction()?;
    let generation = generation(&tx)?;
    if expected.is_some_and(|g| g != generation) {
        return Err(refusal("history generation changed"));
    }
    let mut stmt=tx.prepare("SELECT revision_digest,payload_digest,provenance_digest FROM revisions WHERE asset_uuid=?1 ORDER BY revision_digest LIMIT ?2 OFFSET ?3")?;
    let mut entries = Vec::new();
    let mut used = 0;
    for row in stmt.query_map(
        rusqlite::params![id.to_string(), limit as i64, offset as i64],
        |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        },
    )? {
        let (revision, payload, provenance) = row?;
        entries.push(super::history_metadata::entry(
            &tx,
            id,
            &revision,
            &payload,
            &provenance,
            limits,
            &mut used,
        )?);
    }
    drop(stmt);
    let mut result = response(&tx)?;
    result["next_offset"] = if entries.len() == limit {
        json!(
            offset
                .checked_add(limit)
                .ok_or_else(|| refusal("history offset overflow"))?
        )
    } else {
        Value::Null
    };
    result["revisions"] = json!(entries);
    tx.commit()?;
    Ok(result)
}
