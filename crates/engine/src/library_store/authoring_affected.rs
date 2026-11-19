//! Informational preview metadata over already checked exact related sources.
use super::*;
use rusqlite::{OptionalExtension, params};

pub(super) fn rows(
    conn: &Connection,
    plan: &DefinitionPlan,
    changed: &BTreeSet<Uuid>,
    max: usize,
) -> Result<Vec<Value>, EngineError> {
    let checked = plan.dependencies.iter().collect::<BTreeSet<_>>();
    let mut related = BTreeSet::new();
    for base in plan
        .changes
        .iter()
        .filter_map(|change| change.base.as_ref())
    {
        for reference in v2::affected(conn, base, max)? {
            if changed.contains(&reference.asset_id) {
                continue;
            }
            if !checked.contains(&reference) {
                return Err(refusal(
                    "related preview definition was not checked by this exact plan",
                ));
            }
            related.insert(reference);
            if related.len() > max {
                return Err(refusal(
                    "related preview definitions exceed bounded job policy",
                ));
            }
        }
    }
    let mut statement = conn.prepare(
        "SELECT a.kind,s.name FROM workspace_heads h JOIN assets a USING(asset_uuid) \
         JOIN search_documents s ON s.asset_uuid=h.asset_uuid AND s.revision_digest=h.revision_digest \
         WHERE h.asset_uuid=?1 AND h.revision_digest=?2 AND s.generation=h.generation")?;
    let mut rows = Vec::new();
    for reference in related {
        let (kind, name): (String, String) = statement
            .query_row(
                params![
                    reference.asset_id.to_string(),
                    reference.revision_id.as_str()
                ],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?
            .ok_or_else(|| {
                refusal("related preview metadata differs from its checked head or generation")
            })?;
        rows.push(json!({"asset":reference,"kind":kind,"name":name}));
    }
    Ok(rows)
}
