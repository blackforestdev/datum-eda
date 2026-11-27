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
    matches!(op, Operation::MigratePlacedCourtyard { .. })
        || matches!(op, Operation::CreateBoardPackage{materialized,..} | Operation::SetBoardPackagePackage{materialized,..}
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
    let mut migrations = BTreeMap::new();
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
                Operation::MigratePlacedCourtyard {
                    package_id,
                    projection,
                    install: true,
                    ..
                } if !seen.contains(package_id) => {
                    if migrations
                        .insert(
                            *package_id,
                            (projection, authenticated.contains(&tx.transaction_id)),
                        )
                        .is_some()
                    {
                        return Err(invalid("duplicate courtyard migration"));
                    }
                    continue;
                }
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
            let migrated = migrations.remove(&id);
            if let Some((row, trusted)) = migrated {
                let raw = &payload["component_footprint_sources"];
                if payload.get(FIELD).is_some()
                    || row["version"] != 1
                    || row["source_hash"]
                        != payload["pad_source_transition"]["target_land_pattern"]["owner_value_hash"]
                    || row["source_hash"].as_str() != Some(&hash_value(raw)?)
                    || (!trusted
                        && CourtyardUpgrade::for_placement(raw)?
                            != Some(serde_json::from_value(row["upgrade"].clone())?))
                {
                    return Err(invalid("invalid historical courtyard migration"));
                }
            }
            if projection != migrated.map(|(row, _)| row).or(payload.get(FIELD)) {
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
    if !migrations.is_empty() || verified != rows.map_or(0, |r| r.len()) {
        return Err(invalid("orphaned frozen courtyard projection"));
    }
    Ok(())
}

/// Materialize against the historical placement pin, even when the library head has moved.
pub(crate) fn migration_projection(
    model: &DesignModel,
    board: &Value,
    id: Uuid,
) -> Result<Option<Value>, EngineError> {
    let key = id.to_string();
    if board[FIELD].get(&key).is_some() {
        return Ok(None);
    }
    let Some(raw) = board["component_footprint_sources"].get(&key) else {
        return Ok(None);
    };
    let Some(upgrade) = CourtyardUpgrade::for_placement(raw)? else {
        return Ok(None);
    };
    let hash = hash_value(raw)?;
    let producer = super::placement_producer(model, id)?
        .ok_or_else(|| invalid("missing frozen footprint producer"))?;
    if producer.get("component_footprint_sources") != Some(raw)
        || producer["pad_source_transition"]["target_land_pattern"]["owner_value_hash"].as_str()
            != Some(&hash)
    {
        return Err(invalid("frozen footprint differs from the placement pin"));
    }
    Ok(Some(
        serde_json::json!({"version":1,"source_hash":hash,"upgrade":upgrade}),
    ))
}

pub(crate) fn apply_migration(
    board: &mut Value,
    id: Uuid,
    projection: &Value,
    install: bool,
    creates_map: bool,
) -> Result<(), EngineError> {
    let key = id.to_string();
    if board["packages"].get(&key).is_none()
        || board["component_footprint_sources"].get(&key).is_none()
    {
        return Err(invalid("courtyard migration requires a frozen placement"));
    }
    if install {
        if creates_map != board.get(FIELD).is_none()
            || board.get(FIELD).is_some_and(|v| !v.is_object())
        {
            return Err(invalid("changed courtyard map preimage"));
        }
        if board[FIELD].get(&key).is_some() {
            return Err(invalid("courtyard projection already exists"));
        }
        board[FIELD][key] = projection.clone();
    } else {
        let rows = board[FIELD]
            .as_object_mut()
            .ok_or_else(|| invalid("missing courtyard migration preimage"))?;
        if rows.get(&key) != Some(projection) {
            return Err(invalid("changed courtyard migration preimage"));
        }
        rows.remove(&key);
        if creates_map {
            if !rows.is_empty() {
                return Err(invalid("courtyard map retains other placements"));
            }
            board.as_object_mut().unwrap().remove(FIELD);
        }
    }
    Ok(())
}

pub(super) fn check_migration_batch(
    batch: &crate::substrate::OperationBatch,
    kind: crate::substrate::TransactionKind,
) -> Result<(), EngineError> {
    if kind == crate::substrate::TransactionKind::Normal
        && batch
            .operations
            .iter()
            .any(|op| matches!(op, Operation::MigratePlacedCourtyard { .. }))
        && !batch.operations.iter().all(|op| {
            matches!(
                op,
                Operation::GuardObjectRevision { .. }
                    | Operation::MigratePlacedCourtyard { install: true, .. }
            )
        })
    {
        return Err(invalid(
            "courtyard migration requires a dedicated install batch",
        ));
    }
    Ok(())
}

/// A projection digest covers its source hash, schema version and complete patch.
/// Only installed outputs from covered normal transactions supply this evidence.
pub(crate) fn covered_projection_hashes(
    journal: &[crate::substrate::TransactionRecord],
    covered: &BTreeSet<Uuid>,
) -> Result<BTreeSet<String>, EngineError> {
    let mut hashes = BTreeSet::new();
    for tx in journal.iter().filter(|tx| {
        tx.transaction_kind == crate::substrate::TransactionKind::Normal
            && covered.contains(&tx.transaction_id)
    }) {
        for op in &tx.operations {
            let row = match op {
                Operation::MigratePlacedCourtyard {
                    projection,
                    install: true,
                    ..
                } => Some(projection),
                Operation::CreateBoardPackage { materialized, .. }
                | Operation::SetBoardPackagePackage { materialized, .. } => materialized.get(FIELD),
                _ => None,
            };
            if let Some(row) = row {
                hashes.insert(hash_value(row)?);
            }
        }
    }
    Ok(hashes)
}
