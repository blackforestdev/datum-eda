//! Positive edge gaps to the filled copper between net-tie terminals. Actual
//! contacts use the physical connectivity graph's terminal-group witnesses.
use super::{
    native_clearance_policy::{ClearancePolicies, ComparisonError},
    *,
};
use crate::{
    board::{nominal_geometry::DistanceBoundary, occupied_copper as copper},
    connectivity::FootprintConductors,
    substrate::{DesignModel, SourceShardKind},
};

pub(in crate::drc) fn check(board: &Board, model: &DesignModel) -> Vec<DrcViolation> {
    let copper = model
        .materialized_source_shard_value(SourceShardKind::BoardRoot)
        .and_then(|raw| FootprintConductors::capture(&raw));
    let copper = match copper {
        Ok(copper) => copper,
        Err(e) => {
            return vec![super::native_clearance_unavailable(
                board.uuid,
                e.to_string(),
            )];
        }
    };
    if copper.placed_regions().next().is_none() {
        return Vec::new();
    }
    let policy = ClearancePolicies::capture(board, Some(model));
    let mut result = Vec::new();
    for (id, layer, polygon) in copper.placed_regions() {
        let required = |net| -> Result<i64, ComparisonError> {
            Ok(policy
                .netless(layer)?
                .max(policy.required(net, net, layer)?))
        };
        let mut record = |peer, gap: Result<bool, ComparisonError>| {
            let (code, message) = match gap {
                Ok(false) => return,
                Ok(true) => (
                    "clearance_copper",
                    format!(
                        "Copper is closer than its required clearance to footprint copper on layer {layer}"
                    ),
                ),
                Err(e) => (
                    "nominal_geometry_unavailable",
                    format!("Footprint copper clearance unavailable on layer {layer}: {e:?}"),
                ),
            };
            let mut objects = vec![id, peer];
            objects.sort();
            result.push(DrcViolation {
                id: stable_violation_id(code, RuleType::ClearanceCopper, None, &objects),
                code: code.into(),
                rule_type: RuleType::ClearanceCopper,
                severity: DrcSeverity::Error,
                message,
                location: None,
                objects,
                fingerprint: None,
                standards_basis: None,
                rule_revision: None,
                import_key: None,
                waived: false,
            });
        };
        for track in board.tracks.values().filter(|t| t.layer == layer) {
            record(
                track.uuid,
                (|| {
                    Ok(!copper::track_polygon_within(
                        track,
                        polygon,
                        0,
                        DistanceBoundary::Inclusive,
                    )? && copper::track_polygon_within(
                        track,
                        polygon,
                        required(track.net)?,
                        DistanceBoundary::Strict,
                    )?)
                })(),
            );
        }
        for via in board.vias.values() {
            record(
                via.uuid,
                (|| {
                    Ok(copper::via_layers(&board.stackup, via)?.contains(&layer)
                        && !copper::via_polygon_within(
                            via,
                            polygon,
                            0,
                            DistanceBoundary::Inclusive,
                        )?
                        && copper::via_polygon_within(
                            via,
                            polygon,
                            required(via.net)?,
                            DistanceBoundary::Strict,
                        )?)
                })(),
            );
        }
    }
    result
}
