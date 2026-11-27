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
    parameter_shape: Option<Shape>,
    definition_source: Option<String>,
    limit: usize,
    #[serde(default)]
    offset: usize,
    expected_generation: Option<u64>,
    #[serde(default)]
    explain: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Shape {
    Measured,
    Ranged,
    Enumerated,
    Textual,
}

pub(super) fn run(
    conn: &mut Connection,
    query: Query,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    if matches!(query.parameter_shape, Some(Shape::Measured | Shape::Ranged)) {
        register_numeric_comparison(conn)?;
    }
    let value_type = if query.parameter_shape.is_some() {
        "parameter"
    } else {
        if query.definition_source.is_some() {
            return Err(refusal("definition_source requires a parameter shape"));
        }
        match &query.value {
            Value::Bool(_) => "bool",
            Value::Number(n) if n.is_i64() => "number",
            Value::String(_) => "text",
            _ => {
                return Err(refusal(
                    "choose a text, boolean or signed integer library property",
                ));
            }
        }
    };
    let (predicate, value) = if let Some(shape) = query.parameter_shape {
        if query.prefix || query.kind != crate::library_assets::AssetKind::Part {
            return Err(refusal("choose a Part and an exact typed parameter filter"));
        }
        let predicate = match shape {
            Shape::Measured | Shape::Ranged => {
                if !(query.value.is_number() || query.value.is_string())
                    || query.unit.as_deref().is_none_or(|u| u.trim().is_empty())
                {
                    return Err(refusal(
                        "numeric parameter filters require a number and unit",
                    ));
                }
                match shape {
                    Shape::Measured => {
                        "json_extract(p.value,'$.shape')='measured' AND datum_parameter_cmp(p.value -> '$.value',?5)=0"
                    }
                    _ => {
                        "json_extract(p.value,'$.shape')='ranged' AND datum_parameter_cmp(p.value -> '$.lower',?5)<=0 AND datum_parameter_cmp(p.value -> '$.upper',?5)>=0"
                    }
                }
            }
            Shape::Textual | Shape::Enumerated => {
                if !query.value.is_string() || query.unit.is_some() {
                    return Err(refusal(
                        "text and enumeration filters require a string without a unit",
                    ));
                }
                match shape {
                    Shape::Textual => {
                        "json_extract(p.value,'$.shape')='textual' AND json_extract(p.value,'$.value')=json_extract(?5,'$')"
                    }
                    _ => {
                        "json_extract(p.value,'$.shape')='enumerated' AND json_extract(p.value,'$.value')=json_extract(?5,'$')"
                    }
                }
            }
        };
        let token = if matches!(shape, Shape::Measured | Shape::Ranged) {
            let token = query
                .value
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| query.value.to_string());
            if token.len() > limits.metadata_bytes {
                return Err(refusal("parameter exceeds host metadata policy"));
            }
            crate::library_assets::compare_decimal_tokens(&token, "0")?;
            token
        } else {
            serde_json::to_string(&query.value)?
        };
        (predicate, token)
    } else if query.prefix {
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
            .definition_source
            .as_ref()
            .is_some_and(|source| source.trim().is_empty() || source.len() > limits.metadata_bytes)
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
        AND p.type=?3 AND p.unit IS ?4 AND (?8 IS NULL OR json_extract(p.value,'$.definition_source')=?8) AND {predicate})
        ORDER BY h.asset_uuid LIMIT ?6 OFFSET ?7"
    );
    let binds = rusqlite::params![
        kind.as_str(),
        query.key,
        value_type,
        query.unit,
        value,
        query.limit as i64,
        query.offset as i64,
        query.definition_source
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

fn register_numeric_comparison(conn: &Connection) -> Result<(), EngineError> {
    use rusqlite::functions::FunctionFlags;
    conn.create_scalar_function(
        "datum_parameter_cmp",
        2,
        FunctionFlags::SQLITE_UTF8
            | FunctionFlags::SQLITE_DETERMINISTIC
            | FunctionFlags::SQLITE_INNOCUOUS,
        |ctx| {
            crate::library_assets::compare_decimal_tokens(
                &ctx.get::<String>(0)?,
                &ctx.get::<String>(1)?,
            )
            .map(|order| order as i32)
            .map_err(|err| rusqlite::Error::UserFunctionError(Box::new(err)))
        },
    )?;
    Ok(())
}
