//! Per-asset save sequence, sealed in the revision so a partial release keeps its label.
use super::*;

const ORDINAL: &str =
    r#"json_extract(CAST(c.bytes AS TEXT),'$.extensions."datum.revision_ordinal"')"#;

pub(super) fn next(
    conn: &Connection,
    id: Uuid,
    request: &Value,
) -> Result<(Option<u64>, Option<String>), EngineError> {
    let note = request["revision_note"].as_str();
    if note.is_some_and(|text| !crate::library_assets::AssetRevision::one_line_note(text)) {
        return Err(refusal("revision note must be one line"));
    }
    let (unknown, last): (i64, i64) = conn.query_row(
        &format!(
            "{} SELECT count(*)-count(number),coalesce(max(number),0) FROM numbered",
            numbered(conn, id)?
        ),
        [id.to_string()],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let ordinal = if unknown == 0 {
        Some(
            last.checked_add(1)
                .ok_or_else(|| refusal("revision sequence exhausted"))? as u64,
        )
    } else {
        None
    };
    Ok((ordinal, note.map(str::to_owned)))
}

pub(super) fn check_retained(
    conn: &Connection,
    reference: &crate::library_assets::AssetRevisionRef,
    revision: &crate::library_assets::AssetRevision,
) -> Result<(), EngineError> {
    let Some(ordinal) = revision
        .extensions
        .as_ref()
        .and_then(|e| e.get(crate::library_assets::AssetRevision::ORDINAL_KEY))
        .and_then(Value::as_i64)
    else {
        return Ok(());
    };
    let occupied: bool = conn.query_row(
        &format!(
            "{} SELECT EXISTS(SELECT 1 FROM numbered WHERE revision_digest<>?2 AND number=?3)",
            numbered(conn, reference.asset_id)?
        ),
        rusqlite::params![
            reference.asset_id.to_string(),
            reference.revision_id.as_str(),
            ordinal
        ],
        |row| row.get(0),
    )?;
    if occupied {
        return Err(refusal(
            "a different retained revision already occupies this asset revision label",
        ));
    }
    Ok(())
}

pub(super) fn save_time(
    conn: &Connection,
    supplied: Option<String>,
) -> Result<Option<String>, EngineError> {
    if supplied.is_some() {
        return Ok(supplied);
    }
    Ok(Some(conn.query_row(
        "SELECT strftime('%Y-%m-%dT%H:%M:%fZ','now')",
        [],
        |row| row.get(0),
    )?))
}

pub(crate) fn label(mut ordinal: u64) -> String {
    let mut letters = Vec::new();
    while ordinal > 0 {
        ordinal -= 1;
        letters.push((b'A' + (ordinal % 26) as u8) as char);
        ordinal /= 26;
    }
    format!("Rev_{}", letters.into_iter().rev().collect::<String>())
}

fn numbered(conn: &Connection, id: Uuid) -> Result<String, EngineError> {
    let retained = format!(
        r#"SELECT r.revision_digest,r.payload_digest,r.provenance_digest,{ORDINAL} AS ordinal
        FROM revisions r JOIN records m ON m.digest=r.revision_digest
        JOIN content c ON c.digest=m.raw_content_digest WHERE r.asset_uuid=?1"#
    );
    let has_legacy: bool = conn.query_row(
        &format!("SELECT EXISTS(SELECT 1 FROM ({retained}) WHERE ordinal IS NULL)"),
        [id.to_string()],
        |row| row.get(0),
    )?;
    if !has_legacy {
        return Ok(format!(
            "WITH retained AS ({retained}), numbered AS (SELECT *, ordinal AS number FROM retained)"
        ));
    }
    // Only a complete local creation/save ledger attests to absolute labels.
    // Two derivations A -> C can also mean A, B, undo, C with B absent from a release.
    let births = if schema_v2::version(conn)? == 2 {
        "SELECT r.revision_digest,min(t.new_generation) AS generation
        FROM workspace_transactions t, json_each(t.after_heads,'$.heads') item
        JOIN retained r ON r.revision_digest=json_extract(item.value,'$.revision_id')
        WHERE t.operation IN ('create','revise','commit_definition') AND r.ordinal IS NULL
        AND json_extract(item.value,'$.asset_id')=?1 GROUP BY r.revision_digest"
    } else {
        "SELECT revision_digest,0 AS generation FROM retained WHERE 0"
    };
    Ok(format!(
        r#"WITH retained AS MATERIALIZED ({retained}),
    births AS ({births}),
    ranked AS (SELECT revision_digest,row_number() OVER(ORDER BY generation) AS n FROM births),
    numbered AS (
        SELECT r.*,coalesce(r.ordinal,
           CASE WHEN (SELECT count(*) FROM births)=(SELECT count(*) FROM retained WHERE ordinal IS NULL)
             AND NOT EXISTS (SELECT 1 FROM births GROUP BY generation HAVING count(*)>1)
             AND EXISTS (SELECT 1 FROM ranked first WHERE first.n=1 AND NOT EXISTS
                (SELECT 1 FROM revision_parents WHERE owner_revision=first.revision_digest))
             THEN ranked.n END) AS number
        FROM retained r LEFT JOIN ranked USING(revision_digest))
    "#
    ))
}

pub(super) fn page(
    tx: &Connection,
    id: Uuid,
    offset: usize,
    limit: usize,
    limits: crate::substrate::library_asset_resolver::LibraryAssetLimits,
) -> Result<Vec<Value>, EngineError> {
    let mut stmt = tx.prepare(&format!(
        "{} SELECT revision_digest,payload_digest,provenance_digest,number
        FROM numbered ORDER BY number IS NULL,number,revision_digest LIMIT ?2 OFFSET ?3",
        numbered(tx, id)?
    ))?;
    let mut entries = Vec::new();
    let mut used = 0;
    for row in stmt.query_map(
        rusqlite::params![id.to_string(), limit as i64, offset as i64],
        |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<u64>>(3)?,
            ))
        },
    )? {
        let (revision, payload, provenance, ordinal) = row?;
        let mut entry = super::v2::history_metadata::entry(
            tx,
            id,
            &revision,
            &payload,
            &provenance,
            limits,
            &mut used,
        )?;
        entry["revision_label"] = json!(ordinal.map(label));
        entry["previous_revision_label"] = json!(ordinal.filter(|n| *n > 1).map(|n| label(n - 1)));
        entries.push(entry);
    }
    drop(stmt);
    Ok(entries)
}
