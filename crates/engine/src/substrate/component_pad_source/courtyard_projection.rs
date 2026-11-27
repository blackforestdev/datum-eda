//! Placement-local typed geometry. The pinned owner remains the exact source.
use super::*;
use crate::{
    library_assets::CourtyardUpgrade,
    substrate::{Operation, SourceShardKind},
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const FIELD: &str = "component_courtyard_projections";
const COMMITMENT: &str = "courtyard_projection_hash";

pub(crate) fn frozen_footprint(
    board: &Value,
    key: &str,
    raw: &Value,
) -> Result<crate::pool::Footprint, EngineError> {
    crate::pool::Footprint::from_frozen_source(raw, board[FIELD].get(key))
}

/// Authenticated journal generations already cover the complete transaction,
/// including its commitment. Historical journals without that coverage need
/// conversion from the owner before their projection can be reused.
pub(super) fn verify_payload(
    payload: &Value,
    raw: Option<&Value>,
    derive: bool,
) -> Result<(), EngineError> {
    let projection = payload.get(FIELD);
    let transition = &payload["pad_source_transition"];
    let expected = transition.get(COMMITMENT);
    if expected.is_none() && projection.is_none() {
        return Ok(());
    }
    let raw = raw.ok_or_else(|| invalid("courtyard projection lacks its frozen owner"))?;
    let projection = projection.ok_or_else(|| invalid("missing committed courtyard projection"))?;
    if projection["version"] != 1
        || expected.and_then(Value::as_str) != Some(&hash_value(projection)?)
        || projection["source_hash"] != transition["target_land_pattern"]["owner_value_hash"]
        || projection["source_hash"].as_str() != Some(&hash_value(raw)?)
    {
        return Err(invalid(
            "courtyard projection does not match its placement commitment",
        ));
    }
    if derive
        && CourtyardUpgrade::for_placement(raw)?
            != Some(serde_json::from_value(projection["upgrade"].clone())?)
    {
        return Err(invalid(
            "courtyard projection differs from its pinned footprint",
        ));
    }
    Ok(())
}

pub(crate) fn records_courtyard_projection(op: &Operation) -> bool {
    matches!(op, Operation::CreateBoardPackage{materialized,..} | Operation::SetBoardPackagePackage{materialized,..}
        if materialized.get(FIELD).is_some() || materialized["pad_source_transition"].get(COMMITMENT).is_some())
}

pub(crate) fn validate_courtyard_projections(
    model: &DesignModel,
    authenticated: &BTreeSet<Uuid>,
) -> Result<(), EngineError> {
    let board = model.materialized_source_shard_value(SourceShardKind::BoardRoot)?;
    let rows = board
        .get(FIELD)
        .map(|v| {
            v.as_object()
                .ok_or_else(|| invalid("invalid courtyard projection map"))
        })
        .transpose()?;
    let history = model
        .journal
        .get(..model.journal_cursor.applied_transaction_count)
        .ok_or_else(|| invalid("invalid courtyard projection cursor"))?;
    let index: BTreeMap<_, _> = history
        .iter()
        .enumerate()
        .map(|(i, t)| (t.transaction_id, i))
        .collect();
    let mut seen = BTreeSet::new();
    let mut verified = 0;
    let mut end = history.len();
    // Undo/redo returns to the target transaction's preimage. Walk that same
    // producer chain once for all placements, newest live operation first.
    while end > 0 {
        end -= 1;
        let tx = &history[end];
        if let Some(target) = tx.undo_of.or(tx.redo_of) {
            end = *index
                .get(&target)
                .filter(|i| **i < end)
                .ok_or_else(|| invalid("invalid courtyard compensation target"))?;
            continue;
        }
        for op in tx.operations.iter().rev() {
            let (id, payload) = match op {
                Operation::CreateBoardPackage {
                    package_id,
                    materialized,
                    ..
                }
                | Operation::SetBoardPackagePackage {
                    package_id,
                    materialized,
                    ..
                } => (*package_id, materialized),
                Operation::DeleteBoardPackage { package_id, .. } => {
                    seen.insert(*package_id);
                    continue;
                }
                _ => continue,
            };
            if !seen.insert(id) {
                continue;
            }
            let key = id.to_string();
            let projection = rows.and_then(|r| r.get(&key));
            if projection != payload.get(FIELD) {
                return Err(invalid(
                    "frozen courtyard projection differs from its journal producer",
                ));
            }
            if projection.is_some() {
                if board["component_footprint_sources"].get(&key)
                    != payload.get("component_footprint_sources")
                {
                    return Err(invalid(
                        "courtyard projection has a different frozen source",
                    ));
                }
                verified += 1;
            }
            verify_payload(
                payload,
                payload.get("component_footprint_sources"),
                !authenticated.contains(&tx.transaction_id),
            )?;
        }
    }
    if verified != rows.map_or(0, |r| r.len()) {
        return Err(invalid("orphaned frozen courtyard projection"));
    }
    Ok(())
}
