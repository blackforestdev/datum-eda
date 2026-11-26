//! Query a selected revision by one exact scalar property and its declared unit.
use super::*;
use crate::substrate::library_asset_resolver::LibraryAssetLimits;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Query {
    kind: crate::library_assets::AssetKind,
    key: String,
    value: Value,
    #[serde(default)]
    prefix: bool,
    unit: Option<String>,
    limit: usize,
    #[serde(default)]
    offset: usize,
    expected_generation: Option<u64>,
    #[serde(default)]
    explain: bool,
}

pub(super) fn run(
    conn: &mut Connection,
    query: Query,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    let value_type = match &query.value {
        Value::Bool(_) => "bool",
        Value::Number(n) if n.is_i64() => "number",
        Value::String(_) => "text",
        _ => {
            return Err(refusal(
                "choose a text, boolean or signed integer library property",
            ));
        }
    };
    let (predicate, value) = if query.prefix {
        let prefix = query
            .value
            .as_str()
            .ok_or_else(|| refusal("prefix matching requires a text property"))?;
        (
            "json_extract(p.value,'$') LIKE ?5 ESCAPE '!'",
            super::query::prefix_pattern(prefix, limits.metadata_bytes)?,
        )
    } else {
        ("p.value=?5", serde_json::to_string(&query.value)?)
    };
    if query.key.is_empty()
        || query.key.len() > limits.metadata_bytes
        || query
            .unit
            .as_ref()
            .is_some_and(|u| u.len() > limits.metadata_bytes)
        || value.len() > limits.metadata_bytes
        || query.limit == 0
        || query.limit > limits.files
        || query.offset > i64::MAX as usize
        || query.limit > i64::MAX as usize
        || (query.offset > 0 && query.expected_generation.is_none())
    {
        return Err(refusal("invalid library property filter or page"));
    }
    let tx = conn.transaction()?;
    let generation = generation(&tx)?;
    if query
        .expected_generation
        .is_some_and(|expected| expected != generation)
    {
        return Err(refusal("property query generation changed; restart paging"));
    }
    v2::query::verify(&tx)?;
    let kind = serde_json::to_value(query.kind)?;
    // EXISTS keeps multi-valued properties from duplicating an asset in a page.
    let heads = super::retirement::VISIBLE_HEADS;
    let sql = format!(
        "SELECT h.asset_uuid FROM {heads} h JOIN assets a USING(asset_uuid)
        WHERE a.kind=?1 AND EXISTS (SELECT 1 FROM properties p
        WHERE p.asset_uuid=h.asset_uuid AND p.revision_digest=h.revision_digest AND p.key=?2
        AND p.type=?3 AND p.unit IS ?4 AND {predicate})
        ORDER BY h.asset_uuid LIMIT ?6 OFFSET ?7"
    );
    let binds = rusqlite::params![
        kind.as_str(),
        query.key,
        value_type,
        query.unit,
        value,
        query.limit as i64,
        query.offset as i64
    ];
    if query.explain {
        let plan = tx
            .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))?
            .query_map(binds, |r| r.get::<_, String>(3))?
            .collect::<Result<Vec<_>, _>>()?;
        return Ok(json!({"generation":generation,"sql":sql,"plan":plan}));
    }
    let mut stmt = tx.prepare(&sql)?;
    let rows = stmt.query_map(binds, |r| r.get::<_, String>(0))?;
    let mut result = Vec::new();
    let mut size = 0usize;
    for row in rows {
        let id = row?;
        let row = json!({"asset_uuid":id});
        size = size.saturating_add(serde_json::to_vec(&row)?.len() + 1);
        if size > limits.total_bytes {
            return Err(refusal("property query exceeds host metadata policy"));
        }
        result.push(row);
    }
    Ok(json!({"generation":generation,"results":result}))
}
