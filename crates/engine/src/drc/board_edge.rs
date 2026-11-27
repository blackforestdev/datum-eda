//! The authored board profile remains authoritative when a component overhangs it.
use super::{DrcLocation, DrcSeverity, DrcViolation};
use crate::{
    board::{Board, occupied_copper},
    rules::ast::RuleType,
};
use uuid::Uuid;

pub(super) fn check(board: &Board) -> Vec<DrcViolation> {
    check_pads(
        &board.outline,
        board
            .pads
            .values()
            .filter_map(|pad| Some((pad, board.packages.get(&pad.package)?.reference.as_str()))),
    )
}

pub fn check_pads<'a>(
    profile: &crate::ir::geometry::Polygon,
    pads: impl IntoIterator<Item = (&'a crate::board::PlacedPad, &'a str)>,
) -> Vec<DrcViolation> {
    if profile.vertices.is_empty() {
        return Vec::new();
    }
    let outline = occupied_copper::CertifiedPolygon::new(profile);
    pads.into_iter()
        .filter_map(|(pad, reference)| {
            let (code, detail) = match outline.as_ref() {
                Err(e) => (
                    "component_edge_unresolved",
                    format!("Malformed authored board outline ({e:?})"),
                ),
                Ok(profile) => match occupied_copper::pad_escapes_outline(pad, profile) {
                    Ok(false) => return None,
                    Ok(true) => (
                        "component_copper_crosses_board_edge",
                        "Copper extends outside the authored board outline".into(),
                    ),
                    Err(e) => (
                        "component_edge_unresolved",
                        format!("Pad edge comparison unavailable ({e:?})"),
                    ),
                },
            };
            Some(DrcViolation {
                id: Uuid::new_v5(&pad.uuid, code.as_bytes()),
                code: code.into(),
                rule_type: RuleType::BoardEdge,
                severity: DrcSeverity::Warning,
                message: format!("{} pad {}: {detail}", reference, pad.name),
                location: Some(DrcLocation {
                    x_nm: pad.position.x,
                    y_nm: pad.position.y,
                    layer: Some(pad.layer),
                }),
                objects: vec![pad.package, pad.uuid],
                fingerprint: None,
                standards_basis: None,
                rule_revision: Some("component-edge.v1".into()),
                import_key: None,
                waived: false,
            })
        })
        .collect()
}
