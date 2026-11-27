//! Advisory intersections of footprint-local restrictions and current board objects.
use super::{DrcLocation, DrcSeverity, DrcViolation};
use crate::{
    board::{
        Board,
        nominal_geometry::{DistanceBoundary, GeometryError},
        occupied_copper::{self, CertifiedPolygon},
    },
    error::EngineError,
    pool::rule_area::{PlacedRuleArea, Restriction},
    rules::ast::RuleType,
    substrate::{DesignModel, SourceShardKind},
};
use uuid::Uuid;

pub(super) fn checks(model: &DesignModel, board: &Board) -> Vec<DrcViolation> {
    match collect(model, board) {
        Ok(v) => v,
        Err(e) => vec![finding(
            board.uuid,
            board.uuid,
            board.uuid,
            "footprint_constraint_unavailable",
            e.to_string(),
            None,
        )],
    }
}
fn collect(model: &DesignModel, board: &Board) -> Result<Vec<DrcViolation>, EngineError> {
    let source = model.materialized_source_shard_value(SourceShardKind::BoardRoot)?;
    if source["uuid"] != serde_json::json!(board.uuid) {
        return Err(EngineError::Validation(
            "Footprint restrictions have a foreign board basis".into(),
        ));
    }
    if !source["component_footprint_sources"]
        .as_object()
        .is_some_and(|rows| {
            rows.values()
                .any(|raw| raw["keepouts"].as_array().is_some_and(|a| !a.is_empty()))
        })
    {
        return Ok(Vec::new());
    }
    let mut results = Vec::new();
    let process = crate::substrate::process_operations::capability_from_board(&source);
    for (key, raw) in source["component_footprint_sources"]
        .as_object()
        .into_iter()
        .flatten()
    {
        let owner = Uuid::parse_str(key)
            .map_err(|_| EngineError::Validation("Invalid constraint owner identity".into()))?;
        for (index, record) in raw["keepouts"].as_array().into_iter().flatten().enumerate() {
            let area_id = record["uuid"]
                .as_str()
                .and_then(|s| Uuid::parse_str(s).ok())
                .unwrap_or_else(|| Uuid::new_v5(&owner, index.to_string().as_bytes()));
            let check = || -> Result<_, EngineError> {
                let part = board
                    .packages
                    .get(&owner)
                    .ok_or_else(|| EngineError::Validation("Missing rule area placement".into()))?;
                let rule: crate::pool::rule_area::RuleArea =
                    serde_json::from_value(record.clone())?;
                let cap = process
                    .as_ref()
                    .map_err(|e| EngineError::Validation(e.to_string()))?;
                let area = rule.placed(part, &board.stackup, cap.as_ref())?;
                let profile = CertifiedPolygon::new(&area.boundary).map_err(|e| {
                    EngineError::Validation(format!("Invalid rule-area boundary: {e:?}"))
                })?;
                Ok((area, profile))
            };
            match check() {
                Ok((area, profile)) => {
                    for kind in &area.restriction_kinds {
                        evaluate(*kind, &area, &profile, board, model, &mut results);
                    }
                }
                Err(e) => results.push(finding(
                    owner,
                    Uuid::new_v5(&owner, area_id.as_bytes()),
                    owner,
                    "footprint_constraint_unavailable",
                    e.to_string(),
                    None,
                )),
            }
        }
    }
    Ok(results)
}
fn finding(
    owner: Uuid,
    area: Uuid,
    object: Uuid,
    code: &str,
    message: String,
    location: Option<DrcLocation>,
) -> DrcViolation {
    DrcViolation {
        id: Uuid::new_v5(&area, format!("{code}/{object}").as_bytes()),
        code: code.into(),
        rule_type: RuleType::FootprintRestriction,
        severity: DrcSeverity::Warning,
        message,
        location,
        objects: vec![owner, area, object],
        fingerprint: None,
        standards_basis: None,
        rule_revision: Some("footprint-restriction.v1".into()),
        import_key: None,
        waived: false,
    }
}
fn evaluate(
    kind: Restriction,
    area: &PlacedRuleArea,
    profile: &CertifiedPolygon,
    board: &Board,
    model: &DesignModel,
    out: &mut Vec<DrcViolation>,
) {
    let in_span = |l: &i32| area.resolved_layers.contains(l);
    let edge = DistanceBoundary::Inclusive;
    let location = |p: crate::ir::geometry::Point, layer: i32| {
        Some(DrcLocation {
            x_nm: p.x,
            y_nm: p.y,
            layer: Some(layer),
        })
    };
    let mut report = |id, where_, result: Result<bool, GeometryError>| {
        let code = match (kind, result) {
            (_, Ok(false)) => return,
            (_, Err(_)) => "footprint_restriction_unresolved",
            (Restriction::Tracks, _) => "footprint_keepout_track",
            (Restriction::Vias, _) => "footprint_keepout_via",
            (Restriction::Pads, _) => "footprint_keepout_pad",
            (Restriction::Footprints, _) => "footprint_keepout_placement",
            (Restriction::CopperPour, _) => "footprint_keepout_pour",
        };
        let name = area.name.as_deref().unwrap_or("Footprint keepout");
        let message = match result {
            Err(e) => format!("{name}: {kind:?} comparison unavailable ({e:?})"),
            _ => format!("{name}: {kind:?} restriction crossed"),
        };
        out.push(finding(area.owner, area.uuid, id, code, message, where_));
    };
    match kind {
        Restriction::Tracks => {
            for t in board.tracks.values().filter(|t| in_span(&t.layer)) {
                report(
                    t.uuid,
                    location(t.from, t.layer),
                    profile.track_within(t, 0, edge),
                );
            }
        }
        Restriction::Vias => {
            for v in board.vias.values() {
                let hit = occupied_copper::via_layers(&board.stackup, v).and_then(|layers| {
                    if layers.iter().any(in_span) {
                        profile.via_within(v, 0, edge)
                    } else {
                        Ok(false)
                    }
                });
                report(v.uuid, location(v.position, v.from_layer), hit);
            }
        }
        Restriction::Pads => {
            for pad in board.pads.values() {
                let hit = occupied_copper::pad_layers(&board.stackup, pad).and_then(|layers| {
                    if !layers.iter().any(in_span) {
                        return Ok(false);
                    }
                    match occupied_copper::polygon_pad_boundary(pad)? {
                        Some(poly) => profile.within(&CertifiedPolygon::new(&poly)?, 0, edge),
                        None => profile.pad_within(pad, 0, edge),
                    }
                });
                report(pad.uuid, location(pad.position, pad.layer), hit);
            }
        }
        Restriction::CopperPour => {
            for zone in board.zones.values().filter(|z| in_span(&z.layer)) {
                let hit = (|| {
                    if !profile.within(&CertifiedPolygon::new(&zone.polygon)?, 0, edge)? {
                        return Ok(false);
                    }
                    let fill = model
                        .current_zone_fill(zone.uuid)
                        .ok_or(GeometryError::UnverifiedFillBasis)?;
                    for island in &fill.islands {
                        if profile.within(&CertifiedPolygon::new(island)?, 0, edge)? {
                            return Ok(true);
                        }
                    }
                    Ok(false)
                })();
                report(zone.uuid, None, hit);
            }
        }
        Restriction::Footprints => {
            for part in board
                .packages
                .values()
                .filter(|p| p.uuid != area.owner && area.component_faces.contains(&p.layer))
            {
                let hit = placement_intersects(profile, part, board, model);
                report(part.uuid, location(part.position, part.layer), hit);
            }
        }
    }
}
fn placement_intersects(
    profile: &CertifiedPolygon,
    part: &crate::board::PlacedPackage,
    board: &Board,
    model: &DesignModel,
) -> Result<bool, GeometryError> {
    use crate::substrate::component_pad_source;
    let unresolved = GeometryError::UnresolvedPredicate;
    let source = component_pad_source::placement_producer(model, part.uuid)
        .map_err(|_| unresolved)?
        .ok_or(unresolved)?;
    let pin = serde_json::from_value(
        source
            .pointer("/pad_source_transition/target_land_pattern")
            .cloned()
            .ok_or(unresolved)?,
    )
    .map_err(|_| unresolved)?;
    let raw = component_pad_source::source_value(model, &pin).map_err(|_| unresolved)?;
    let fp: crate::pool::Footprint = serde_json::from_value(raw).map_err(|_| unresolved)?;
    let front = board
        .stackup
        .layers
        .iter()
        .find(|l| l.layer_type == crate::board::StackupLayerType::Copper)
        .ok_or(GeometryError::UnknownConductiveLayer)?
        .id;
    if fp.drawings.iter().any(|d| {
        matches!(
            d.layer,
            crate::pool::FootprintDrawingLayer::FrontCourtyard
                | crate::pool::FootprintDrawingLayer::BackCourtyard
        )
    }) {
        return Err(unresolved);
    }
    let mut bounded = false;
    for contour in std::iter::once(fp.courtyard).chain(fp.additional_courtyards) {
        if !contour.closed || contour.vertices.len() < 3 {
            continue;
        }
        let world = contour
            .vertices
            .into_iter()
            .map(|p| {
                component_pad_source::place_cardinal_point(p, part, part.layer != front)
                    .map_err(|_| unresolved)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let boundary = CertifiedPolygon::new(&crate::ir::geometry::Polygon::new(world))?;
        if profile.within(&boundary, 0, DistanceBoundary::Inclusive)? {
            return Ok(true);
        }
        bounded = true;
    }
    if bounded { Ok(false) } else { Err(unresolved) }
}
