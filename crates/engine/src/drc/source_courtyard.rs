//! Report incomplete source clearance boundaries on their actual saved placement.
use super::{DrcLocation, DrcSeverity, DrcViolation};
use crate::{
    error::EngineError,
    rules::ast::RuleType,
    substrate::{DesignModel, SourceShardKind, component_pad_source::validate_frozen_footprints},
};
use uuid::Uuid;

pub(super) fn checks(model: &DesignModel, board_id: Uuid) -> Vec<DrcViolation> {
    let result = model
        .materialized_source_shard_value(SourceShardKind::BoardRoot)
        .and_then(|board| {
            let mut findings = Vec::new();
            if board["uuid"] != serde_json::json!(board_id) {
                return Err(EngineError::Validation(
                    "board identity differs from frozen courtyard source".into(),
                ));
            }
            let mut frozen = crate::pool::FrozenFootprints::for_model(model, &board);
            validate_frozen_footprints(&mut frozen)?;
            for view in crate::pool::courtyard::placements_from(model, &mut frozen)? {
                for boundary in &view.boundaries {
                    for range in boundary
                        .outer
                        .iter()
                        .chain(boundary.holes.iter().flatten())
                        .filter_map(|stroke| stroke.range_finding(boundary.face))
                    {
                        let anchor = range.anchors[0];
                        findings.push(finding(
                            "source-artwork-range",
                            vec![view.component, range.source],
                            range.message(),
                            Some(DrcLocation {
                                x_nm: anchor.x,
                                y_nm: anchor.y,
                                layer: None,
                            }),
                        ));
                    }
                }
                if view.courtyard_state == crate::pool::courtyard::CourtyardState::Unresolved
                    || view
                        .boundaries
                        .iter()
                        .any(|b| super::courtyard_contact::certified(b).is_err())
                {
                    let part: crate::board::PlacedPackage = serde_json::from_value(
                        board["packages"][view.component.to_string()].clone(),
                    )?;
                    let mut unknown = finding(
                        "source-courtyard-unresolved",
                        vec![part.uuid],
                        format!("{}: placement clearance unknown", part.reference),
                        Some(DrcLocation {
                            x_nm: part.position.x,
                            y_nm: part.position.y,
                            layer: Some(part.layer),
                        }),
                    );
                    unknown.severity = DrcSeverity::Warning;
                    findings.push(unknown);
                }
            }
            let Some(sources) = board.get("component_footprint_sources") else {
                return Ok(findings);
            };
            let sources = sources.as_object().ok_or_else(|| {
                EngineError::Validation("invalid board footprint source map".into())
            })?;
            if sources.is_empty() {
                return Ok(findings);
            }
            let stackup: crate::board::Stackup = serde_json::from_value(board["stackup"].clone())?;
            for key in sources.keys() {
                let fp = frozen.required(key)?;
                let package: crate::board::PlacedPackage =
                    serde_json::from_value(board["packages"][key].clone())?;
                for unavailable in
                    crate::pool::placed_footprint_drawings(&fp.drawings, &package, &stackup)?
                        .unavailable
                {
                    let p = unavailable.anchors[0];
                    let mut layers = stackup
                        .layers
                        .iter()
                        .filter(|l| l.artwork_function() == Some(unavailable.role));
                    let selected = layers.next().filter(|_| layers.next().is_none());
                    let layer = selected.map(|layer| layer.id);
                    let role = crate::import::legacy_artwork_layer::diagnostic_label(
                        unavailable.role,
                        selected,
                    );
                    let mut report = finding(
                        "source-artwork-range",
                        vec![package.uuid, fp.uuid, unavailable.source],
                        format!(
                            "{}: {}",
                            package.reference,
                            unavailable.message_with_role(role)
                        ),
                        Some(DrcLocation {
                            x_nm: p.x,
                            y_nm: p.y,
                            layer,
                        }),
                    );
                    report.rule_revision = Some("source-artwork.v1".into());
                    if !unavailable.role.is_boundary() {
                        report.rule_type = RuleType::SourceArtwork;
                    }
                    findings.push(report);
                }
                for boundary in fp.open_source_courtyards() {
                    let placed = match boundary.placed(&package, &stackup) {
                        Ok(placed) => placed,
                        Err(error) => {
                            findings.push(finding(
                                "source-courtyard-unresolved",
                                vec![package.uuid, fp.uuid],
                                error.to_string(),
                                None,
                            ));
                            continue;
                        }
                    };
                    let function = crate::board::ArtworkFunction::boundary(
                        placed.face == crate::pool::FootprintFace::Back,
                    );
                    let location = Some(DrcLocation {
                        x_nm: placed.ends[0].x,
                        y_nm: placed.ends[0].y,
                        layer: stackup
                            .layers
                            .iter()
                            .find(|l| l.artwork_function() == Some(function))
                            .map(|l| l.id),
                    });
                    let objects = vec![
                        package.uuid,
                        fp.uuid,
                        boundary.end_strokes[0],
                        boundary.end_strokes[1],
                    ];
                    findings.push(finding(
                        "source-courtyard-open",
                        objects,
                        format!("{}: {}", package.reference, placed.message()),
                        location,
                    ));
                }
            }
            Ok(findings)
        });
    result.unwrap_or_else(|e| {
        vec![finding(
            "source-courtyard-unresolved",
            vec![board_id],
            e.to_string(),
            None,
        )]
    })
}
fn finding(
    code: &str,
    objects: Vec<Uuid>,
    message: String,
    location: Option<DrcLocation>,
) -> DrcViolation {
    let target = objects[0];
    DrcViolation {
        id: Uuid::new_v5(&target, format!("{code}:{objects:?}").as_bytes()),
        code: code.into(),
        rule_type: RuleType::CourtyardBoundary,
        severity: DrcSeverity::Error,
        message,
        location,
        objects,
        fingerprint: None,
        standards_basis: None,
        rule_revision: Some("source-courtyard.v1".into()),
        import_key: None,
        waived: false,
    }
}
