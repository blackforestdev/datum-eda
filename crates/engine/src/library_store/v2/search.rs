//! One generation-qualified page spans working definitions and retained source
//! refusals. In-flight migration inventory never participates in public search.
use super::*;
use rusqlite::{OptionalExtension, params};

pub(super) fn page(
    conn: &Connection,
    text: &str,
    offset: usize,
    limit: usize,
    kind: Option<&str>,
    include_unavailable: bool,
) -> Result<(Vec<Value>, usize), EngineError> {
    let has_job: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='migration_job')",
        [],
        |r| r.get(0),
    )?;
    let compact = super::super::migration::receipt::exists(conn)?;
    let completed = if compact {
        true
    } else if has_job {
        conn.query_row(
            "SELECT phase FROM migration_job WHERE singleton=1",
            [],
            |r| r.get::<_, String>(0),
        )
        .optional()?
        .as_deref()
            == Some("complete")
            && generation(conn)? > 0
    } else {
        false
    };
    let terms = serde_json::to_string(
        &text
            .split_whitespace()
            .map(str::to_uppercase)
            .collect::<Vec<_>>(),
    )?;
    let symbols = super::super::symbol_metadata::selected_source(conn)?;
    let footprints = super::super::footprint_metadata::discovery_source(conn)?;
    let heads = super::super::retirement::VISIBLE_HEADS;
    let mut union = format!("SELECT s.asset_uuid,s.revision_digest,a.kind,s.name,s.description,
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
              instr(datum_search_upper(coalesce(m.name,'')||' '||coalesce(m.description,'')||' '||
               coalesce(m.keywords,'')||' '||coalesce(m.datasheet,'')||' '||
               coalesce(m.footprint_filters,'')||' '||coalesce(m.source_footprint_ref,'')),term.value)=0)))
        ELSE instr(lower(s.text),lower(?2))>0 END");
    if completed && include_unavailable {
        // A repair adds a normal library revision and leaves the original
        // migration ledger intact. In the picker, hide the historical refusal
        // only while a footprint from those exact source bytes is active.
        // Cutover publishes its initial heads at generation 1. Only heads
        // written afterwards can supersede a refusal in that same inventory.
        let refusals = if compact {
            "source_refusals"
        } else {
            "(SELECT entry,refusal FROM migration_inventory WHERE status='refused')"
        };
        union.push_str(&format!(" UNION ALL SELECT DISTINCT NULL,NULL,json_extract(entry,'$.kind'),json_extract(entry,'$.name'),' ',json_extract(entry,'$.source_key'),coalesce(refusal,'Unavailable source; no engineering substitute was created'),('source:'||json_extract(entry,'$.source_key')) FROM {refusals} WHERE (?1 IS NULL OR json_extract(entry,'$.kind')=?1) AND instr(lower(json_extract(entry,'$.name')||' '||json_extract(entry,'$.source_key')||' '||coalesce(refusal,'')),lower(?2))>0
            AND (json_extract(entry,'$.source_kind') IS NOT 'installed_footprints'
              OR json_type(entry,'$.locator') IS NOT 'text'
              OR json_type(entry,'$.source_fingerprint') IS NOT 'text'
              OR json_array(json_extract(entry,'$.locator'),json_extract(entry,'$.source_fingerprint')) NOT IN (
                WITH RECURSIVE active_lineage(asset_uuid,revision_digest) AS (
                    SELECT h.asset_uuid,h.revision_digest FROM workspace_heads h
                    JOIN assets a USING(asset_uuid) WHERE a.kind='footprint' AND h.generation>1
                    UNION SELECT l.asset_uuid,p.parent_revision FROM active_lineage l
                    JOIN revision_parents p ON p.owner_revision=l.revision_digest AND p.parent_asset=l.asset_uuid
                )
                SELECT json_array(json_extract(source.value,'$.locator'),json_extract(source.value,'$.retained_blob'))
                FROM active_lineage l CROSS JOIN revisions r ON r.revision_digest=l.revision_digest
                JOIN records p ON p.digest=r.provenance_digest
                JOIN content c ON c.digest=p.raw_content_digest, json_each(c.bytes,'$.sources') source
                WHERE json_extract(c.bytes,'$.origin_kind')='migration'
                  AND json_type(source.value,'$.locator')='text'
                  AND json_type(source.value,'$.retained_blob')='text'))"));
    }
    // Count the same filtered candidate set in one scan, before ranking/paging.
    // Only an explicitly out-of-range offset needs a separate count fallback.
    let count_sql = format!("SELECT count(*) FROM ({union})");
    let mut sql = format!(
        "SELECT asset_uuid,revision_digest,kind,name,description,source_key,reason,count(*) OVER() FROM ({union})"
    );
    sql.push_str(" ORDER BY CASE WHEN ?2<>'' AND asset_uuid IS NOT NULL AND lower(name)=lower(?2) THEN 0 WHEN ?2<>'' AND asset_uuid IS NOT NULL AND lower(description)=lower(?2) THEN 1 ELSE 2 END,name,kind,sort_key LIMIT ?4 OFFSET ?5");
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
        None => conn.query_row(&count_sql, params![kind, text, terms], |r| r.get(0))?,
    };
    let total = usize::try_from(total).map_err(|_| refusal("SQL match count exceeds this host"))?;
    Ok((entries, total))
}
