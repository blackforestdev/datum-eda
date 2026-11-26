//! Compare disposable exact-revision metadata with its authoritative definition.
use super::*;

pub(super) fn get(
    conn: &Connection,
    reference: &AssetRevisionRef,
    table: &str,
    source: &str,
    object: &str,
) -> Result<Value, EngineError> {
    let key = rusqlite::params![
        reference.asset_id.to_string(),
        reference.revision_id.as_str()
    ];
    let projected: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name=?1)",
        [table],
        |row| row.get(0),
    )?;
    let source = format!("{source} AND r.asset_uuid=?1 AND r.revision_digest=?2");
    let exact = if projected {
        let projected = format!("SELECT * FROM {table} WHERE asset_uuid=?1 AND revision_digest=?2");
        let differs: bool = conn.query_row(
            &format!("SELECT EXISTS({source} EXCEPT {projected})"),
            key,
            |row| row.get(0),
        )?;
        if differs {
            return Err(refusal(&format!(
                "{table} metadata differs from native revision; refresh search metadata"
            )));
        }
        projected
    } else {
        source
    };
    let json: String = conn.query_row(&format!("SELECT {object} FROM ({exact})"), key, |row| {
        row.get(0)
    })?;
    Ok(serde_json::from_str(&json)?)
}
