//! Selected Padstacks, filtered by physical properties in their authored units.
use super::*;
use crate::substrate::library_asset_resolver::LibraryAssetLimits;
use rusqlite::types::Value as Bind;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Query {
    name_prefix: Option<String>,
    #[serde(default)]
    filters: Vec<Filter>,
    limit: usize,
    #[serde(default)]
    offset: usize,
    expected_generation: Option<u64>,
    #[serde(default)]
    explain: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Filter {
    ShapeKind(Option<String>),
    Plated(Option<bool>),
    LayerSpan(crate::pool::PadstackLayerSpan),
    DrillDiameterNm(Option<i64>),
    WidthNm(Option<u64>),
    HeightNm(Option<u64>),
}

fn extent_value(value: Option<u64>) -> Bind {
    match value {
        None => Bind::Null,
        Some(v) => i64::try_from(v).map_or_else(|_| Bind::Text(v.to_string()), Bind::Integer),
    }
}

impl Filter {
    fn bind(self) -> Result<(&'static str, Bind), EngineError> {
        Ok(match self {
            Self::ShapeKind(v) => ("shape_kind", v.map_or(Bind::Null, Bind::Text)),
            Self::Plated(v) => (
                "plated",
                v.map_or(Bind::Null, |v| Bind::Integer(i64::from(v))),
            ),
            Self::LayerSpan(span) => {
                let raw = serde_json::to_value(span)?;
                (
                    "layer_span",
                    Bind::Text(
                        raw.as_str()
                            .map(str::to_owned)
                            .unwrap_or_else(|| raw.to_string()),
                    ),
                )
            }
            Self::DrillDiameterNm(v) => ("drill_diameter_nm", v.map_or(Bind::Null, Bind::Integer)),
            Self::WidthNm(v) => ("width_nm", extent_value(v)),
            Self::HeightNm(v) => ("height_nm", extent_value(v)),
        })
    }
}

pub(super) fn run(
    conn: &mut Connection,
    query: Query,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    if query.limit == 0
        || query.limit > limits.files
        || query.limit > i64::MAX as usize
        || query.offset > i64::MAX as usize
        || (query.offset > 0 && query.expected_generation.is_none())
        || query.filters.len() > 6
    {
        return Err(refusal("invalid padstack query page or filter count"));
    }
    let tx = conn.transaction()?;
    let generation = generation(&tx)?;
    if query.expected_generation.is_some_and(|v| v != generation) {
        return Err(refusal("padstack query generation changed; restart paging"));
    }
    v2::query::verify(&tx)?;
    let hooks: usize=tx.query_row("SELECT count(*) FROM sqlite_schema WHERE name IN ('padstack_meta','project_native_padstack','protect_padstack_edit','protect_padstack_delete','validate_padstack_insert')",[],|r|r.get(0))?;
    let source = match hooks {
        0 => format!("({})", padstack_metadata::source()),
        5 => {
            // An older disposable index only materializes legacy round drills.
            // Immutable releases can still answer from their retained payloads.
            let typed: bool = tx.query_row(
                "SELECT instr(sql, '$.drill.slot.diameter_nm') > 0 FROM sqlite_schema WHERE name='project_native_padstack'",
                [],
                |r| r.get(0),
            )?;
            if typed {
                "padstack_meta".into()
            } else {
                format!("({})", padstack_metadata::source())
            }
        }
        _ => {
            return Err(refusal(
                "incomplete padstack projection; refresh search metadata",
            ));
        }
    };
    let heads = super::retirement::VISIBLE_HEADS;
    let mut sql = format!(
        "SELECT asset_uuid, revision_digest, {} FROM {source} m JOIN {heads} h USING(asset_uuid,revision_digest) WHERE 1",
        padstack_metadata::OBJECT
    );
    let mut values = Vec::new();
    let mut fields = std::collections::BTreeSet::new();
    for filter in query.filters {
        let (name, value) = filter.bind()?;
        if !fields.insert(name) {
            return Err(refusal("duplicate padstack query field"));
        }
        if matches!(&value,Bind::Text(text) if text.len()>limits.metadata_bytes) {
            return Err(refusal("padstack filter exceeds host metadata limit"));
        }
        sql.push_str(&format!(" AND m.{name} IS ?"));
        values.push(value);
    }
    if let Some(prefix) = query.name_prefix {
        if prefix.len() > limits.metadata_bytes {
            return Err(refusal("padstack prefix exceeds host metadata limit"));
        }
        sql.push_str(" AND m.name LIKE ? ESCAPE '!'");
        values.push(Bind::Text(super::query::prefix_pattern(
            &prefix,
            limits.metadata_bytes,
        )?));
    }
    sql.push_str(" ORDER BY asset_uuid LIMIT ? OFFSET ?");
    values.push(Bind::Integer(query.limit as i64));
    values.push(Bind::Integer(query.offset as i64));
    if query.explain {
        let plan = tx
            .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))?
            .query_map(rusqlite::params_from_iter(&values), |row| {
                row.get::<_, String>(3)
            })?
            .collect::<Result<Vec<_>, _>>()?;
        return Ok(json!({"generation":generation,"sql":sql,"plan":plan}));
    }
    let mut stmt = tx.prepare(&sql)?;
    let mut rows = stmt.query(rusqlite::params_from_iter(&values))?;
    let mut result = Vec::new();
    let mut bytes = 0usize;
    while let Some(row) = rows.next()? {
        let id: String = row.get(0)?;
        let digest: String = row.get(1)?;
        let raw: String = row.get(2)?;
        bytes = bytes.saturating_add(raw.len() + id.len() + digest.len());
        if raw.len() > limits.metadata_bytes || bytes > limits.total_bytes {
            return Err(refusal("padstack page exceeds host metadata policy"));
        }
        let metadata: Value = serde_json::from_str(&raw)?;
        result.push(json!({"asset":{"asset_id":id,"revision_id":digest},"metadata":metadata}));
    }
    Ok(json!({"generation":generation,"results":result}))
}
