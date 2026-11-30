//! One generation-qualified page spans working definitions and retained source
//! refusals. In-flight migration inventory never participates in public search.
use super::*;
use crate::library_store::publish::source_inventory::Inventory;
use rusqlite::params;

pub(super) fn page(
    conn: &Connection,
    text: &str,
    offset: usize,
    limit: usize,
    kind: Option<&str>,
    include_unavailable: bool,
) -> Result<(Vec<Value>, usize), EngineError> {
    let terms = serde_json::to_string(
        &text
            .split_whitespace()
            .map(str::to_uppercase)
            .collect::<Vec<_>>(),
    )?;
    let mut union = if text.is_empty() {
        browse_rows(conn, kind)?
    } else {
        match kind {
            Some("part" | "symbol") => component_rows(conn, kind == Some("symbol"))?,
            Some("footprint") => footprint_rows(conn)?,
            _ => all_kinds(conn, kind.is_some())?,
        }
    };
    if include_unavailable && let Some(inventory) = Inventory::read(conn)? {
        let refusals = inventory.refusals();
        let keys = inventory.picker_keys();
        union.push_str(&format!(" UNION ALL SELECT DISTINCT NULL,NULL,json_extract(entry,'$.kind'),json_extract(entry,'$.name'),' ',json_extract(entry,'$.source_key'),coalesce(refusal,'Unavailable source; no engineering substitute was created'),('source:'||json_extract(entry,'$.source_key')) FROM {refusals} WHERE (?1 IS NULL OR json_extract(entry,'$.kind')=?1) AND instr(lower(json_extract(entry,'$.name')||' '||json_extract(entry,'$.source_key')||' '||coalesce(refusal,'')),lower(?2))>0
            AND (json_extract(entry,'$.source_kind') IS NOT 'installed_footprints'
              OR json_type(entry,'$.locator') IS NOT 'text'
              OR json_type(entry,'$.source_fingerprint') IS NOT 'text'
              OR json_array(json_extract(entry,'$.locator'),json_extract(entry,'$.source_fingerprint')) NOT IN ({keys}))"));
    }
    // Count the same filtered candidate set in one scan, before ranking/paging.
    // Only an explicitly out-of-range offset needs a separate count fallback.
    let count_sql = format!("SELECT count(*) FROM ({union})");
    let sql = if text.is_empty() {
        // Keep the exact count, but don't spool every description into a
        // window table before returning the first visible page.
        format!(
            "WITH hits AS NOT MATERIALIZED ({union})
            SELECT asset_uuid,revision_digest,kind,name,description,source_key,reason,
            (SELECT count(*) FROM hits) FROM hits ORDER BY name,kind,sort_key LIMIT ?4 OFFSET ?5"
        )
    } else {
        format!("SELECT asset_uuid,revision_digest,kind,name,description,source_key,reason,count(*) OVER() FROM ({union})
            ORDER BY CASE WHEN asset_uuid IS NOT NULL AND lower(name)=lower(?2) THEN 0 WHEN asset_uuid IS NOT NULL AND lower(description)=lower(?2) THEN 1 ELSE 2 END,name,kind,sort_key LIMIT ?4 OFFSET ?5")
    };
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map(
        params![kind, text, terms, limit as i64, offset as i64],
        |r| {
            Ok((
                r.get::<_, Option<String>>(0)?,
                r.get::<_, Option<String>>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, Option<String>>(5)?,
                r.get::<_, Option<String>>(6)?,
                r.get::<_, u64>(7)?,
            ))
        },
    )?;
    let mut entries = Vec::new();
    let mut total = None;
    for row in rows {
        let (id, revision, kind, name, description, source_key, reason, count) = row?;
        total = Some(count);
        if let (Some(id), Some(revision)) = (id, revision) {
            entries.push(
                json!({"asset":{"asset_id":id,"revision_id":revision},"kind":kind,
                "name":name,"description":description,"status":"supported"}),
            );
        } else {
            let source_key = source_key
                .ok_or_else(|| refusal("unavailable search row has no source identity"))?;
            entries.push(
                json!({"asset":null,"kind":kind,"name":name,"description":description,
                "status":"unavailable","source_key":source_key,"reason":reason}),
            );
        }
    }
    let total = match total {
        Some(count) => count,
        None if offset == 0 => 0,
        None => {
            let mut count = conn.prepare(&count_sql)?;
            let bindings = params![kind, text, terms];
            count.query_row(&bindings[..count.parameter_count()], |r| r.get(0))?
        }
    };
    let total = usize::try_from(total).map_err(|_| refusal("SQL match count exceeds this host"))?;
    Ok((entries, total))
}

const SYMBOL_TERMS: &str =
    "datum_search_upper(coalesce(m.name,'')||' '||coalesce(m.description,'')||' '||
               coalesce(m.keywords,'')||' '||coalesce(m.datasheet,'')||' '||
               coalesce(m.footprint_filters,'')||' '||coalesce(m.source_footprint_ref,''))";

/// Opening the catalog has no search terms. Names and descriptions come
/// directly from its verified search documents, even on older V2 stores that
/// would otherwise decode engineering payloads to calculate keyword matches.
fn browse_rows(conn: &Connection, kind: Option<&str>) -> Result<String, EngineError> {
    let heads = super::super::retirement::VISIBLE_HEADS;
    if !matches!(kind, Some("part" | "footprint")) {
        super::super::symbol_metadata::selected_source(conn)?;
    }
    let footprint_membership = if kind != Some("part") && kind != Some("symbol") {
        let footprints = super::super::footprint_metadata::discovery_source(conn)?;
        if kind.is_none() || kind == Some("footprint") {
            format!(
                "AND (a.kind!='footprint' OR EXISTS(SELECT 1 FROM {footprints} f
                WHERE f.asset_uuid=h.asset_uuid AND f.revision_digest=h.revision_digest))"
            )
        } else {
            String::new()
        }
    } else {
        String::new()
    };
    let kind_filter = if kind.is_some() {
        "a.kind=?1"
    } else {
        "?1 IS NULL"
    };
    Ok(format!(
        "SELECT s.asset_uuid,s.revision_digest,a.kind,s.name,s.description,
        NULL AS source_key,NULL AS reason,'asset:'||s.asset_uuid AS sort_key
        FROM search_documents s JOIN assets a USING(asset_uuid)
        JOIN {heads} h USING(asset_uuid,revision_digest)
        WHERE {kind_filter} {footprint_membership}"
    ))
}

fn all_kinds(conn: &Connection, literal_kind: bool) -> Result<String, EngineError> {
    let symbols = super::super::symbol_metadata::selected_source(conn)?;
    let footprints = super::super::footprint_metadata::discovery_source(conn)?;
    let heads = super::super::retirement::VISIBLE_HEADS;
    if literal_kind {
        // A scoped Unit/Package/etc. has literal metadata matching only. Start
        // at asset kind so opening Unit never reads descriptions for every padstack.
        return Ok(format!(
            "SELECT s.asset_uuid,s.revision_digest,a.kind,s.name,s.description,
            NULL AS source_key,NULL AS reason,('asset:'||s.asset_uuid) AS sort_key
            FROM assets a CROSS JOIN {heads} h USING(asset_uuid)
            JOIN search_documents s USING(asset_uuid,revision_digest)
            WHERE a.kind=?1 AND (?2='' OR instr(lower(s.text),lower(?2))>0)"
        ));
    }
    Ok(format!("SELECT s.asset_uuid,s.revision_digest,a.kind,s.name,s.description,
        NULL AS source_key,NULL AS reason,('asset:'||s.asset_uuid) AS sort_key
        FROM search_documents s JOIN assets a USING(asset_uuid)
        JOIN {heads} h USING(asset_uuid,revision_digest)
        WHERE (?1 IS NULL OR a.kind=?1)
        AND CASE WHEN a.kind='footprint' THEN (SELECT NOT EXISTS (
            SELECT 1 FROM json_each(?3) term
            WHERE instr(datum_search_upper(coalesce(f.name,s.name)),term.value)=0
              AND instr(datum_search_upper(coalesce(f.description,s.description)),term.value)=0
              AND instr(datum_search_upper(coalesce(f.library_family,'')),term.value)=0
              AND NOT EXISTS (SELECT 1 FROM json_each(f.tags) tag
                              WHERE instr(datum_search_upper(tag.value),term.value)>0)
        ) FROM {footprints} f WHERE f.asset_uuid=h.asset_uuid AND f.revision_digest=h.revision_digest)
        WHEN a.kind='symbol' THEN (instr(lower(s.text),lower(?2))>0 OR EXISTS(
            SELECT 1 FROM {symbols} m WHERE m.asset_uuid=h.asset_uuid AND m.revision_digest=h.revision_digest
            AND NOT EXISTS(SELECT 1 FROM json_each(?3) term WHERE
              instr({SYMBOL_TERMS},term.value)=0)))
        ELSE instr(lower(s.text),lower(?2))>0 END"))
}

// A scoped table belongs to this read connection and verified snapshot. Store
// only search keys and result columns, never geometry or resolved definitions.
fn component_rows(conn: &Connection, symbol: bool) -> Result<String, EngineError> {
    let (table, kind) = if symbol {
        ("picker_symbols", "symbol")
    } else {
        ("picker_parts", "part")
    };
    if !picker_table_exists(conn, table)? {
        let heads = super::super::retirement::VISIBLE_HEADS;
        let (extra, join) = if symbol {
            let source = super::super::symbol_metadata::picker_source(conn)?;
            (
                format!("CASE WHEN m.asset_uuid IS NOT NULL THEN {SYMBOL_TERMS} END"),
                format!("LEFT JOIN {source} m USING(asset_uuid,revision_digest)"),
            )
        } else {
            ("NULL".to_owned(), String::new())
        };
        conn.execute_batch(&format!(
            "CREATE TEMP TABLE {table} AS
            SELECT s.asset_uuid,s.revision_digest,s.name,s.description,lower(s.text) AS literal,
                   {extra} AS terms
            FROM search_documents s JOIN assets a USING(asset_uuid)
            JOIN {heads} h USING(asset_uuid,revision_digest) {join} WHERE a.kind='{kind}'"
        ))?;
    }
    Ok(format!(
        "SELECT asset_uuid,revision_digest,?1 AS kind,name,description,
        NULL AS source_key,NULL AS reason,'asset:'||asset_uuid AS sort_key
        FROM temp.{table} WHERE instr(literal,lower(?2))>0 OR
        (terms IS NOT NULL AND NOT EXISTS(SELECT 1 FROM json_each(?3) t
                                         WHERE instr(terms,t.value)=0))"
    ))
}

// Keep the same per-field, per-tag substring predicate as all-kinds search.
// A term cannot span a field boundary; whitespace separates query terms.
fn footprint_rows(conn: &Connection) -> Result<String, EngineError> {
    if !picker_table_exists(conn, "picker_footprints")? {
        let source = super::super::footprint_metadata::discovery_source(conn)?;
        let heads = super::super::retirement::VISIBLE_HEADS;
        conn.execute_batch(&format!(
            "CREATE TEMP TABLE picker_footprints AS
             SELECT s.asset_uuid,s.revision_digest,s.name,s.description,
               datum_search_upper(coalesce(f.name,s.name)||' '||coalesce(f.description,s.description)
               ||' '||coalesce(f.library_family,'')||' '||coalesce((
                   SELECT group_concat(tag.value,' ') FROM json_each(f.tags) tag),'')) AS terms
             FROM search_documents s JOIN {heads} h USING(asset_uuid,revision_digest)
             JOIN {source} f USING(asset_uuid,revision_digest)"
        ))?;
    }
    Ok(
        "SELECT asset_uuid,revision_digest,?1 AS kind,name,description,
        NULL AS source_key,NULL AS reason,'asset:'||asset_uuid AS sort_key
        FROM temp.picker_footprints WHERE NOT EXISTS(
            SELECT 1 FROM json_each(?3) term WHERE instr(terms,term.value)=0)"
            .into(),
    )
}

fn picker_table_exists(conn: &Connection, table: &str) -> Result<bool, EngineError> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM temp.sqlite_schema WHERE type='table' AND name=?1)",
        [table],
        |row| row.get(0),
    )?)
}
