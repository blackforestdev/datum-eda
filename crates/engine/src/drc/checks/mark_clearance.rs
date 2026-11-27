//! Copper markings share net-aware spacing and occupied-land geometry checks.
use super::native_clearance_policy::{ClearancePolicies, ComparisonError};
use super::*;
use crate::{
    board::{
        nominal_geometry::{DistanceBoundary, GeometryError},
        occupied_copper,
        query_pad::QueryPadGeometry,
    },
    pool::instance_delta::copper::{CopperOccurrence, CopperShape},
    substrate::{DesignModel, SourceShardKind},
};

pub(in crate::drc) fn checks(board: &Board, model: &DesignModel) -> Vec<DrcViolation> {
    let result = (|| {
        let raw = model.materialized_source_shard_value(SourceShardKind::BoardRoot)?;
        let marks = crate::pool::instance_delta::copper::occurrences(&raw)?;
        if marks.is_empty() {
            return Ok(Vec::new());
        }
        let projection =
            crate::substrate::component_pad_source::component_pad_projection(model, &raw)?;
        let policy = ClearancePolicies::capture(board, Some(model));
        let mut pads = projection.query_pads;
        for (id, pad) in &board.pads {
            pads.entry(*id)
                .or_insert_with(|| QueryPadGeometry::Integer(pad.clone()));
        }
        let mut results = Vec::new();
        for (index, mark) in marks.iter().enumerate() {
            let mut compare = |id,
                               net: Option<Uuid>,
                               local: i64,
                               layers: Result<Vec<LayerId>, GeometryError>,
                               inside: &dyn Fn(
                &CopperShape,
                i64,
            ) -> Result<bool, GeometryError>| {
                let measured = (|| -> Result<Option<i64>, ComparisonError> {
                    if !layers?.contains(&mark.layer) {
                        return Ok(None);
                    }
                    let mut gap = policy.netless(mark.layer)?.max(local);
                    if let Some(n) = net {
                        gap = gap.max(policy.required(n, n, mark.layer)?);
                    }
                    for shape in &mark.shapes {
                        if inside(shape, gap)? {
                            return Ok(Some(gap));
                        }
                    }
                    Ok(None)
                })();
                if !matches!(measured, Ok(None)) {
                    results.push(finding(mark, id, measured, false));
                }
            };
            for t in board.tracks.values() {
                compare(
                    t.uuid,
                    Some(t.net),
                    0,
                    occupied_copper::track_layers(&board.stackup, t),
                    &|s, n| s.track(t, n, spacing_boundary(n)),
                );
            }
            for v in board.vias.values() {
                compare(
                    v.uuid,
                    Some(v.net),
                    0,
                    occupied_copper::via_layers(&board.stackup, v),
                    &|s, n| s.via(v, n, spacing_boundary(n)),
                );
            }
            for (id, p) in &pads {
                let local = match projection.electrical_clearances.get(id) {
                    Some(crate::pool::PadstackClearancePolicy::OverrideNm(n)) => *n,
                    _ => 0,
                };
                let term = p.terminal();
                compare(
                    *id,
                    term.net,
                    local,
                    occupied_copper::pad_layers(&board.stackup, term),
                    &|s, n| s.pad(p, n, spacing_boundary(n)),
                );
            }
            for z in board.zones.values() {
                compare(z.uuid, Some(z.net), 0, Ok(vec![z.layer]), &|s, n| {
                    if !s.polygon(&z.polygon, n, DistanceBoundary::Inclusive)? {
                        return Ok(false);
                    }
                    let fill = model
                        .current_zone_fill(z.uuid)
                        .ok_or(GeometryError::UnverifiedFillBasis)?;
                    for island in &fill.islands {
                        if s.polygon(island, n, spacing_boundary(n))? {
                            return Ok(true);
                        }
                    }
                    Ok(false)
                });
            }
            for other in &marks[index + 1..] {
                if other.element == mark.element && other.placement == mark.placement {
                    continue;
                }
                compare(other.id, None, 0, Ok(vec![other.layer]), &|s, n| {
                    for peer in &other.shapes {
                        let hit = match peer {
                            CopperShape::Stroke(t) => s.track(t, n, spacing_boundary(n))?,
                            CopperShape::Disk(v) => s.via(v, n, spacing_boundary(n))?,
                            CopperShape::Region(p) => s.polygon(p, n, spacing_boundary(n))?,
                        };
                        if hit {
                            return Ok(true);
                        }
                    }
                    Ok(false)
                });
            }
            for k in board
                .keepouts
                .iter()
                .filter(|k| k.kind == "copper" && k.layers.contains(&mark.layer))
            {
                let mut hit = Ok(None);
                for s in &mark.shapes {
                    match s.polygon(&k.polygon, 0, DistanceBoundary::Inclusive) {
                        Ok(false) => (),
                        Ok(true) => {
                            hit = Ok(Some(0));
                            break;
                        }
                        Err(e) => {
                            hit = Err(ComparisonError::Geometry(e));
                            break;
                        }
                    }
                }
                if !matches!(hit, Ok(None)) {
                    results.push(finding(mark, k.uuid, hit, true));
                }
            }
        }
        Ok::<_, crate::error::EngineError>(results)
    })();
    result.unwrap_or_else(|e| {
        vec![super::native_clearance_unavailable(
            board.uuid,
            e.to_string(),
        )]
    })
}
fn spacing_boundary(gap: i64) -> DistanceBoundary {
    if gap == 0 {
        DistanceBoundary::Inclusive
    } else {
        DistanceBoundary::Strict
    }
}
fn finding(
    mark: &CopperOccurrence,
    other: Uuid,
    observed: Result<Option<i64>, ComparisonError>,
    keepout: bool,
) -> DrcViolation {
    let (code, message) = match observed {
        Ok(Some(_)) if keepout => (
            "footprint_copper_mark_keepout",
            "Exposed footprint copper enters a copper keepout".to_owned(),
        ),
        Ok(Some(n)) => (
            "footprint_copper_mark_clearance",
            format!(
                "Exposed footprint copper violates {n} nm clearance on layer {}",
                mark.layer
            ),
        ),
        other => (
            "nominal_geometry_unavailable",
            format!(
                "Cannot verify exposed footprint copper on layer {}: {other:?}",
                mark.layer
            ),
        ),
    };
    let objects = vec![mark.placement, mark.id, other];
    DrcViolation {
        id: stable_violation_id(code, RuleType::ClearanceCopper, None, &objects),
        code: code.into(),
        severity: DrcSeverity::Error,
        rule_type: RuleType::ClearanceCopper,
        message,
        location: None,
        objects,
        fingerprint: None,
        standards_basis: None,
        rule_revision: None,
        import_key: None,
        waived: false,
    }
}
