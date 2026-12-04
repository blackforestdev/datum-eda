//! Read-only route selection and action geometry from one resolved Project.
use super::*;
use crate::{
    board::Board,
    error::EngineError,
    export::SourceCopperPads,
    substrate::{DesignModel, SourceShardKind},
};
use serde_json::Value;

pub fn review_model_route(
    model: &DesignModel,
    net: Uuid,
    from: Uuid,
    to: Uuid,
    profile: RouteProposalProfile,
) -> Result<(RouteProposalSelectionOutcome, Vec<RouteProposalAction>), EngineError> {
    let board = project_board(model)?;
    let mut winner = Vec::new();
    let selection = run_route_proposal_selection(profile, |candidate| {
        let actions = build_route_proposal_actions(&board, net, from, to, *candidate)?;
        if winner.is_empty() {
            winner = actions.clone();
        }
        Ok(actions)
    })
    .map_err(EngineError::Operation)?;
    Ok((selection, winner))
}

fn project_board(model: &DesignModel) -> Result<Board, EngineError> {
    let mut value = model.materialized_source_shard_value(SourceShardKind::BoardRoot)?;
    crate::pool::instance_delta::project_text(model, &mut value)?;
    let source = value
        .as_object_mut()
        .ok_or_else(|| EngineError::Validation("Invalid native Board source".into()))?;
    let mut needs_placed_pads = false;
    if let Some(component_pads) = source.get("component_pads") {
        let components = component_pads
            .as_object()
            .ok_or_else(|| EngineError::Validation("Invalid native component pad map".into()))?;
        for pads in components.values() {
            let pads = pads.as_array().ok_or_else(|| {
                EngineError::Validation("Invalid native component pad list".into())
            })?;
            needs_placed_pads |= !pads.is_empty();
        }
    }
    for key in [
        "packages",
        "pads",
        "tracks",
        "vias",
        "zones",
        "nets",
        "net_classes",
    ] {
        source
            .entry(key)
            .or_insert_with(|| Value::Object(Default::default()));
    }
    for key in ["keepouts", "dimensions", "texts"] {
        source
            .entry(key)
            .or_insert_with(|| Value::Array(Vec::new()));
    }

    let rules = model.materialized_source_shard_value(SourceShardKind::RulesRoot)?;
    let values = rules["rules"]
        .as_array()
        .ok_or_else(|| EngineError::Validation("Invalid native Rules source".into()))?;
    let mut legacy = Vec::new();
    for value in values {
        if value.get("params").is_none() {
            legacy.push(value.clone());
        } else {
            crate::substrate::validate_native_project_rule_payload(value)?;
            let kind = value["rule_type"].as_str().unwrap_or("unknown");
            if !matches!(kind, "clearance_copper" | "track_width") {
                return Err(EngineError::Validation(format!(
                    "Authored native Rule kind {kind} has no supported native Board evaluator"
                )));
            }
        }
    }
    source.insert("rules".into(), Value::Array(legacy));
    let mut board: Board = serde_json::from_value(value)?;
    if needs_placed_pads {
        for pad in SourceCopperPads::capture(model)?.into_pads() {
            if board.pads.insert(pad.uuid, pad).is_some() {
                return Err(EngineError::Validation(
                    "placed Pad source collision".into(),
                ));
            }
        }
    }
    Ok(board)
}
