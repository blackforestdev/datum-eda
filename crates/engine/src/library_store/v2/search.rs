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
    let completed = if has_job {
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
    let supported = "SELECT s.asset_uuid,s.revision_digest,a.kind,s.name,s.description,NULL AS source_key,NULL AS reason,('asset:'||s.asset_uuid) AS sort_key FROM search_documents s JOIN assets a USING(asset_uuid) WHERE (?1 IS NULL OR a.kind=?1) AND instr(lower(s.text),lower(?2))>0";
    let mut union = supported.to_owned();
    if completed && include_unavailable {
        union.push_str(" UNION ALL SELECT DISTINCT NULL,NULL,json_extract(entry,'$.kind'),json_extract(entry,'$.name'),' ',json_extract(entry,'$.source_key'),coalesce(refusal,'Unavailable source; no engineering substitute was created'),('source:'||json_extract(entry,'$.source_key')) FROM migration_inventory WHERE status='refused' AND (?1 IS NULL OR json_extract(entry,'$.kind')=?1) AND instr(lower(json_extract(entry,'$.name')||' '||json_extract(entry,'$.source_key')||' '||coalesce(refusal,'')),lower(?2))>0");
    }
    // Count the same filtered candidate set in one scan, before ranking/paging.
    // Only an explicitly out-of-range offset needs a separate count fallback.
    let count_sql = format!("SELECT count(*) FROM ({union})");
    let mut sql = format!(
        "SELECT asset_uuid,revision_digest,kind,name,description,source_key,reason,count(*) OVER() FROM ({union})"
    );
    sql.push_str(" ORDER BY CASE WHEN ?2<>'' AND asset_uuid IS NOT NULL AND lower(name)=lower(?2) THEN 0 WHEN ?2<>'' AND asset_uuid IS NOT NULL AND lower(description)=lower(?2) THEN 1 ELSE 2 END,name,kind,sort_key LIMIT ?3 OFFSET ?4");
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map(params![kind, text, limit as i64, offset as i64], |r| {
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
    })?;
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
        None => conn.query_row(&count_sql, params![kind, text], |r| r.get(0))?,
    };
    let total = usize::try_from(total).map_err(|_| refusal("SQL match count exceeds this host"))?;
    Ok((entries, total))
}
