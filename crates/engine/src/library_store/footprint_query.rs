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
    CourtyardState,
    PadCount,
    AdhesiveDeposits,
    BodyFeatures,
    Keepouts,
}

impl Field {
    fn payload_path(self) -> Option<&'static str> {
        match self {
            Self::AdhesiveDeposits => Some("/process_definition/adhesive_deposits"),
            Self::BodyFeatures => Some("/body_features"),
            Self::Keepouts => Some("/keepouts"),
            _ => None,
        }
    }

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
            Self::AdhesiveDeposits => "adhesive_deposits",
            Self::BodyFeatures => "body_features",
            Self::Keepouts => "keepouts",
            Self::CourtyardState => "courtyard_state",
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
    courtyard_state: Option<crate::pool::courtyard::CourtyardState>,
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
    let mut columns: Vec<_> = query
        .fields
        .iter()
        .filter(|f| f.payload_path().is_none())
        .map(|f| format!("f.{}", f.name()))
        .collect();
    let metadata_count = columns.len();
    let fetch_payload = metadata_count != query.fields.len();
    if fetch_payload {
        columns.extend(["f.asset_uuid".to_owned(), "f.revision_digest".to_owned()]);
    }
    let columns = columns.join(",");
    let heads = super::retirement::VISIBLE_HEADS;
    let mut sql = format!(
        "SELECT {columns} FROM {source} f JOIN {heads} h USING(asset_uuid,revision_digest)"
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
        (
            Field::CourtyardState,
            query.courtyard_state.map(|v| Bind::Text(v.as_str().into())),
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
        terms.push("f.name LIKE ? ESCAPE '!'".to_owned());
        // Escape LIKE wildcards so a literal library name stays a literal prefix.
        values.push(Bind::Text(super::query::prefix_pattern(
            &prefix,
            limits.metadata_bytes,
        )?));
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
    let mut bytes_used = 0;
    while let Some(row) = cursor.next()? {
        let exact = if fetch_payload {
            let id: String = row.get(metadata_count)?;
            let reference = AssetRevisionRef {
                asset_id: Uuid::parse_str(&id)
                    .map_err(|_| refusal("Invalid selected footprint identity"))?,
                revision_id: AssetDigest::parse(row.get(metadata_count + 1)?)?,
            };
            let exact = super::closure::exact(&tx, &reference, limits, &mut bytes_used)?;
            let mut payload = exact.asset.payload().value().clone();
            crate::pool::legacy_footprint::decode(&mut payload)?;
            Some(payload)
        } else {
            None
        };
        let mut fields = serde_json::Map::new();
        let mut i = 0;
        for field in &query.fields {
            if let (Some(exact), Some(path)) = (&exact, field.payload_path()) {
                let v = exact.pointer(path).cloned().unwrap_or_else(|| json!([]));
                fields.insert(field.name().to_owned(), v);
                continue;
            }
            let value = match row.get_ref(i)? {
                ValueRef::Null => Value::Null,
                ValueRef::Integer(n) => Value::from(n),
                ValueRef::Text(_) => Value::String(row.get(i)?),
                _ => return Err(refusal("invalid footprint metadata field type")),
            };
            fields.insert(field.name().to_owned(), value);
            i += 1;
        }
        results.push(Value::Object(fields));
    }
    drop(cursor);
    drop(stmt);
    tx.commit()?;
    Ok(json!({"generation":gen_id,"results":results}))
}
