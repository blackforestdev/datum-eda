//! Typed, generation-qualified access to the workspace-selected footprint metadata.
use super::*;
use crate::substrate::library_asset_resolver::LibraryAssetLimits;
use rusqlite::types::{Value as Bind, ValueRef};

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(super) enum Field {
    AssetUuid,
    Name,
    LibraryFamily,
    OriginStatus,
    OriginBasis,
    PackageFamily,
    PackageCode,
    MountingTechnology,
    PadCount,
}

impl Field {
    fn name(self) -> &'static str {
        match self {
            Self::AssetUuid => "asset_uuid",
            Self::Name => "name",
            Self::OriginStatus => "origin_status",
            Self::OriginBasis => "origin_basis",
            Self::LibraryFamily => "library_family",
            Self::PackageFamily => "package_family",
            Self::PackageCode => "package_code",
            Self::MountingTechnology => "mounting_technology",
            Self::PadCount => "pad_count",
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Query {
    fields: Vec<Field>,
    name_prefix: Option<String>,
    mounting_technology: Option<String>,
    pad_count: Option<u32>,
    package_family: Option<String>,
    package_code: Option<String>,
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
    if query.fields.is_empty()
        || query.fields.len() > 9
        || query
            .fields
            .iter()
            .enumerate()
            .any(|(i, f)| query.fields[..i].contains(f))
    {
        return Err(refusal("choose distinct footprint result fields"));
    }
    if query.limit == 0
        || query.limit > limits.files
        || query.limit > i64::MAX as usize
        || query.offset > i64::MAX as usize
        || (query.offset != 0 && query.expected_generation.is_none())
    {
        return Err(refusal(
            "invalid footprint query page or missing generation",
        ));
    }
    if [
        query.name_prefix.as_deref(),
        query.mounting_technology.as_deref(),
        query.package_family.as_deref(),
        query.package_code.as_deref(),
    ]
    .into_iter()
    .flatten()
    .any(|text| text.len() > limits.metadata_bytes)
    {
        return Err(refusal("footprint filter exceeds host policy"));
    }
    let tx = conn.transaction()?;
    let gen_id = generation(&tx)?;
    if query.expected_generation.is_some_and(|g| g != gen_id) {
        return Err(refusal(
            "footprint query generation changed; restart paging",
        ));
    }
    v2::query::verify(&tx)?;
    let source = footprint_metadata::physical_source(&tx)?;
    let columns = query
        .fields
        .iter()
        .map(|f| format!("f.{}", f.name()))
        .collect::<Vec<_>>()
        .join(",");
    let mut sql = format!(
        "SELECT {columns} FROM {source} f JOIN workspace_heads h USING(asset_uuid,revision_digest)"
    );
    let mut terms = Vec::new();
    let mut values = Vec::new();
    for (field, value) in [
        (
            Field::MountingTechnology,
            query.mounting_technology.map(Bind::Text),
        ),
        (
            Field::PadCount,
            query.pad_count.map(|v| Bind::Integer(i64::from(v))),
        ),
        (Field::PackageFamily, query.package_family.map(Bind::Text)),
        (Field::PackageCode, query.package_code.map(Bind::Text)),
    ] {
        if let Some(value) = value {
            terms.push(format!("f.{}=?", field.name()));
            values.push(value);
        }
    }
    if let Some(prefix) = query.name_prefix {
        // Escape LIKE wildcards so a literal library name stays a literal prefix.
        let escaped = prefix
            .replace('!', "!!")
            .replace('%', "!%")
            .replace('_', "!_");
        terms.push("f.name LIKE ? ESCAPE '!'".to_owned());
        values.push(Bind::Text(format!("{escaped}%")));
    }
    if !terms.is_empty() {
        sql.push_str(" WHERE ");
        sql.push_str(&terms.join(" AND "));
    }
    sql.push_str(" ORDER BY f.asset_uuid LIMIT ? OFFSET ?");
    values.extend([
        Bind::Integer(query.limit as i64),
        Bind::Integer(query.offset as i64),
    ]);
    if query.explain {
        let mut statement = tx.prepare(&format!("EXPLAIN QUERY PLAN {sql}"))?;
        let plan = statement
            .query_map(rusqlite::params_from_iter(&values), |row| {
                row.get::<_, String>(3)
            })?
            .collect::<Result<Vec<_>, _>>()?;
        drop(statement);
        tx.commit()?;
        return Ok(json!({"generation":gen_id,"sql":sql,"plan":plan}));
    }
    let mut stmt = tx.prepare(&sql)?;
    let mut cursor = stmt.query(rusqlite::params_from_iter(values))?;
    let mut results = Vec::new();
    while let Some(row) = cursor.next()? {
        let mut fields = serde_json::Map::new();
        for (i, field) in query.fields.iter().enumerate() {
            let value = match row.get_ref(i)? {
                ValueRef::Null => Value::Null,
                ValueRef::Integer(n) => Value::from(n),
                ValueRef::Text(_) => Value::String(row.get(i)?),
                _ => return Err(refusal("invalid footprint metadata field type")),
            };
            fields.insert(field.name().to_owned(), value);
        }
        results.push(Value::Object(fields));
    }
    drop(cursor);
    drop(stmt);
    tx.commit()?;
    Ok(json!({"generation":gen_id,"results":results}))
}
