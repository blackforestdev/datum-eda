//! Read selected electrical revisions through a named, typed metadata projection.
use super::*;
use crate::substrate::library_asset_resolver::LibraryAssetLimits;
use rusqlite::types::Value as Bind;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Page<F> {
    #[serde(default)]
    filter: F,
    name_prefix: Option<String>,
    limit: usize,
    #[serde(default)]
    offset: usize,
    expected_generation: Option<u64>,
    #[serde(default)]
    explain: bool,
}
pub(super) trait ElectricalFilter {
    const KIND: &'static str;
    fn object() -> std::borrow::Cow<'static, str>;
    fn source(conn: &Connection) -> Result<String, EngineError>;
    fn bindings(self) -> Vec<(&'static str, Bind)>;
}

pub(super) fn run<F: ElectricalFilter>(
    conn: &mut Connection,
    page: Page<F>,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    run_page(conn, page, limits, F::KIND, |tx, filter| {
        Ok((F::source(tx)?, F::object().into_owned(), filter.bindings()))
    })
}

type Projection = (String, String, Vec<(&'static str, Bind)>);

pub(super) fn run_page<F>(
    conn: &mut Connection,
    page: Page<F>,
    limits: LibraryAssetLimits,
    kind: &str,
    projection: impl FnOnce(&Connection, F) -> Result<Projection, EngineError>,
) -> Result<Value, EngineError> {
    v2::query::validate_search(
        page.name_prefix.as_deref().unwrap_or_default(),
        page.offset,
        page.limit,
        page.expected_generation,
        Some(kind),
        limits,
    )?;
    let tx = conn.transaction()?;
    let generation = generation(&tx)?;
    if page.expected_generation.is_some_and(|g| g != generation) {
        return Err(refusal("SQL metadata generation changed; restart paging"));
    }
    v2::query::verify(&tx)?;
    let (source, object, bindings) = projection(&tx, page.filter)?;
    let heads = super::retirement::VISIBLE_HEADS;
    let mut sql = format!(
        "SELECT m.asset_uuid,m.revision_digest,{object} FROM {source} m JOIN {heads} h USING(asset_uuid,revision_digest) WHERE 1"
    );
    let mut values = Vec::new();
    for (column, value) in bindings {
        if matches!(&value,Bind::Text(s) if s.len()>limits.metadata_bytes) {
            return Err(refusal("typed filter exceeds host metadata limit"));
        }
        sql.push_str(&format!(" AND m.{column}=?"));
        values.push(value);
    }
    if let Some(prefix) = page.name_prefix {
        sql.push_str(" AND m.name LIKE ? ESCAPE '!'");
        values.push(Bind::Text(super::query::prefix_pattern(
            &prefix,
            limits.metadata_bytes,
        )?));
    }
    sql.push_str(" ORDER BY m.asset_uuid LIMIT ? OFFSET ?");
    values.extend([
        Bind::Integer(page.limit as i64),
        Bind::Integer(page.offset as i64),
    ]);
    if page.explain {
        let plan = tx
            .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))?
            .query_map(rusqlite::params_from_iter(&values), |r| {
                r.get::<_, String>(3)
            })?
            .collect::<Result<Vec<_>, _>>()?;
        return Ok(json!({"generation":generation,"sql":sql,"plan":plan}));
    }
    let mut stmt = tx.prepare(&sql)?;
    let mut rows = stmt.query(rusqlite::params_from_iter(values))?;
    let mut results = Vec::new();
    let mut bytes = 0usize;
    while let Some(row) = rows.next()? {
        let id: String = row.get(0)?;
        let digest: String = row.get(1)?;
        let object: String = row.get(2)?;
        bytes = bytes.saturating_add(id.len() + digest.len() + object.len());
        if object.len() > limits.metadata_bytes || bytes > limits.total_bytes {
            return Err(refusal("typed metadata page exceeds host policy"));
        }
        results.push(json!({"asset":{"asset_id":id,"revision_id":digest},"metadata":serde_json::from_str::<Value>(&object)?}));
    }
    Ok(json!({"generation":generation,"results":results}))
}
