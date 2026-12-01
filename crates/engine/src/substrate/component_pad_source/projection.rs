//! Source-owned projection of frozen local geometry. Display keys are not evidence.
use super::*;
use crate::board::query_pad::{QueryPadGeometry, SourceRelativePadGeometry};
use crate::board::{PadLayerConnection, PlacedPackage, PlacedPad, Stackup, StackupLayerType};
use crate::substrate::component_instance::metadata_history::MetadataFrame;
use crate::substrate::{Operation, SourceShardKind};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
#[derive(Debug, Clone, Default)]
pub struct ComponentPadProjection {
    pub routing_anchors: BTreeMap<Uuid, Point>,
    pub process_pads: BTreeMap<Uuid, super::process::PlacedProcessGeometry>,
    pub pads: BTreeMap<Uuid, PlacedPad>,
    pub electrical_clearances: BTreeMap<Uuid, crate::pool::PadstackClearancePolicy>,
    pub intentionally_netless: BTreeSet<Uuid>,
    pub zone_connections: BTreeMap<Uuid, crate::pool::PadZoneConnection>,
    pub query_pads: BTreeMap<Uuid, QueryPadGeometry>,
    pub statuses: BTreeMap<Uuid, ComponentPadMaterializationStatus>,
    pub unavailable: BTreeMap<Uuid, String>,
    pub unadopted_packages: BTreeSet<Uuid>,
}
pub(super) fn recorded(
    model: &DesignModel,
    package: Uuid,
    pad: &ComponentPadSource,
    pending: &[Operation],
) -> bool {
    model
        .journal
        .iter()
        .flat_map(|t| t.operations.iter())
        .chain(pending)
        .any(|op| {
            let value = match op {
                Operation::Process {
                    operation:
                        crate::substrate::process_operations::ProcessOperation::SetPlacedOpenings {
                            changes,
                            ..
                        },
                } => {
                    return changes.iter().any(|change| change.records(package, pad));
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
                } if *package_id == package => materialized,
                _ => return false,
            };
            value
                .get("component_pads")
                .and_then(Value::as_array)
                .is_some_and(|pads| {
                    pads.iter().any(|v| {
                        serde_json::from_value::<ComponentPadSource>(v.clone())
                            .is_ok_and(|p| p == *pad)
                    })
                })
        })
}
/// Recorded source geometry remains inspectable after Set Part. Electrical
/// assignment is supplied only by existing explicit PM053 correspondence.
pub(crate) fn projection_with_operations(
    model: &DesignModel,
    board: &Value,
    pending: &[Operation],
) -> Result<ComponentPadProjection, EngineError> {
    project_with_part_basis(model, model, None, board, pending, None, None)
}

/// Compensation stages no pool edits. Its accepted Part basis stays immutable
/// while the existing view projects the actual pending CI/Pad/net operations.
pub(crate) fn projection_with_part_basis(
    model: &DesignModel,
    part_basis: &DesignModel,
    board: &Value,
    pending: &[Operation],
) -> Result<ComponentPadProjection, EngineError> {
    validate_library_basis(model, part_basis, pending)?;
    // The compensation gate proves there are no pool edits. Package roots
    // therefore use that same accepted journal while leaves stay on candidate.
    project_with_part_basis(
        model,
        part_basis,
        Some(part_basis),
        board,
        pending,
        None,
        None,
    )
}
/// Precommit descriptive Package edits retain their accepted root payloads.
/// The strict Part compensation basis above remains a separate unchanged gate.
pub(crate) fn projection_with_package_basis(
    model: &DesignModel,
    accepted: &DesignModel,
    board: &Value,
    pending: &[Operation],
) -> Result<ComponentPadProjection, EngineError> {
    let history = crate::substrate::component_instance::pool_history::PoolHistoryBasis {
        model: accepted,
        operations: pending,
        applied_operations: pending,
    };
    if !history.package_metadata_frame_matches(model)? {
        return Err(invalid("unqualified Package metadata source basis"));
    }
    project_with_part_basis(model, model, Some(accepted), board, pending, None, None)
}

/// The already-applied metadata frame is authenticated independently of the
/// legacy Part/Package source-basis paths. No journal record is manufactured.
pub(in crate::substrate) fn projection_with_metadata_basis(
    model: &DesignModel,
    frame: &MetadataFrame<'_>,
    board: &Value,
    pending: &[Operation],
) -> Result<ComponentPadProjection, EngineError> {
    let accepted = frame.accepted();
    let mut expected = accepted.materialized_source_shard_value(SourceShardKind::BoardRoot)?;
    for operation in pending {
        crate::substrate::board_journal_ops::apply_board_operation(&mut expected, operation)?;
    }
    if expected != *board {
        return Err(invalid(
            "prospective Board source differs from the accepted metadata frame",
        ));
    }
    project_with_part_basis(model, model, None, board, pending, Some(frame), None)
}

pub(crate) fn validate_library_basis(
    model: &DesignModel,
    part_basis: &DesignModel,
    pending: &[Operation],
) -> Result<(), EngineError> {
    let same_packages = |a: &DesignModel, b: &DesignModel| {
        a.objects
            .iter()
            .filter(|(_, o)| o.domain == "pool" && o.kind == "packages")
            .all(|(id, o)| {
                b.objects.get(id) == Some(o)
                    && a.source_shards
                        .iter()
                        .find(|s| {
                            s.shard_id == o.source_shard_id && s.kind == SourceShardKind::Pool
                        })
                        .is_some_and(|source| b.source_shards.iter().any(|other| other == source))
            })
    };
    if !same_packages(model, part_basis) || !same_packages(part_basis, model) {
        return Err(invalid(
            "prospective Part basis requires unchanged Package source owners, counters and shards",
        ));
    }
    let count = part_basis.journal.len();
    if part_basis.journal_cursor.applied_transaction_count != count
        || model.journal_cursor != part_basis.journal_cursor
        || model.project.project_id != part_basis.project.project_id
        || model.journal.len() != count + 1
        || model.journal[..count] != part_basis.journal[..]
        || pending.iter().any(|op| {
            !matches!(
                op,
                Operation::SetBoardPackagePackage { .. }
                    | Operation::SetComponentInstance { .. }
                    | Operation::SetElectricalIdentity { .. }
                    | Operation::GuardObjectRevision { .. }
            )
        })
    {
        return Err(invalid(
            "prospective Part basis requires an accepted unchanged pool and exact compensation operations",
        ));
    }
    let staged = &model.journal[count];
    if staged.before_model_revision != part_basis.model_revision
        || staged.after_model_revision != model.model_revision
        || !staged.operations.iter().eq(pending
            .iter()
            .filter(|op| !matches!(op, Operation::GuardObjectRevision { .. })))
    {
        return Err(invalid(
            "prospective Part basis differs from the applied operation evidence",
        ));
    }
    Ok(())
}

pub(super) fn project_with_part_basis(
    model: &DesignModel,
    part_basis: &DesignModel,
    package_basis: Option<&DesignModel>,
    board: &Value,
    pending: &[Operation],
    metadata: Option<&MetadataFrame<'_>>,
    frame: Option<&crate::substrate::journal_source_frame::VerifiedPendingSourceFrame>,
) -> Result<ComponentPadProjection, EngineError> {
    let board_id: Uuid = serde_json::from_value(board["uuid"].clone())?;
    let mut result = ComponentPadProjection::default();
    let mut references = BTreeMap::new();
    let Some(placements) = board.get("component_pads").and_then(Value::as_object) else {
        return Ok(result);
    };
    if placements
        .values()
        .filter_map(Value::as_array)
        .flatten()
        .all(|p| p.get("source_binding").is_none_or(Value::is_null))
    {
        result.unadopted_packages.extend(
            placements
                .iter()
                .filter(|(_, v)| v.as_array().is_some_and(|a| !a.is_empty()))
                .filter_map(|(k, _)| Uuid::parse_str(k).ok()),
        );
        return Ok(result);
    }
    let stackup: Stackup = serde_json::from_value(board["stackup"].clone())?;
    for (key, values) in placements {
        let package_id =
            Uuid::parse_str(key).map_err(|_| invalid("invalid placement source key"))?;
        let pads: Vec<ComponentPadSource> = serde_json::from_value(values.clone())?;
        // Old board-coordinate groups have no package transform. They may coexist
        // with journaled footprint placements in the same board.
        if board["packages"].get(key).is_none() && pads.iter().all(|p| p.source_binding.is_none()) {
            if !pads.is_empty() {
                result.unadopted_packages.insert(package_id);
            }
            continue;
        }
        let package: PlacedPackage = serde_json::from_value(board["packages"][key].clone())?;
        if package.uuid != package_id {
            return Err(invalid("placement key/source UUID mismatch"));
        }
        for pad in pads {
            let Some(b) = &pad.source_binding else {
                result.unadopted_packages.insert(package_id);
                continue;
            };
            let projected = (|| {
                pad.validate_frozen()?;
                if b.project_id != model.project.project_id
                    || b.board_id != board_id
                    || b.package_id != package_id
                    || !recorded(model, package_id, &pad, pending)
                {
                    return Err(invalid("missing authoritative journaled materialization"));
                }
                if model.objects.get(&pad.uuid).is_none_or(|o| {
                    o.domain != "board"
                        || model
                            .source_shards
                            .iter()
                            .find(|s| s.shard_id == o.source_shard_id)
                            .is_none_or(|s| s.kind != SourceShardKind::BoardRoot)
                }) {
                    return Err(invalid("missing placed Pad source registration"));
                }
                let status = match frame {
                    Some(frame) => {
                        super::pending::status(frame, &pad, package.part, package.package)
                    }
                    None => pad.materialization_status_with_library_basis(
                        model,
                        part_basis,
                        package_basis,
                        package.part,
                        package.package,
                    ),
                };
                result.statuses.insert(pad.uuid, status);
                project_pad(&pad, &package, &stackup)
            })();
            match projected {
                Ok(mut physical) => {
                    if let Some(snapshot) = &b.process_snapshot {
                        let process = snapshot.project(&pad, &package)?;
                        physical.terminal_mut().mask_layers =
                            process.membership.mask_layers.clone();
                        physical.terminal_mut().paste_layers =
                            process.membership.paste_layers.clone();
                        result.process_pads.insert(pad.uuid, process);
                    }
                    if result.statuses[&pad.uuid] == ComponentPadMaterializationStatus::Current {
                        physical.terminal_mut().net = authoritative_net(
                            model,
                            part_basis,
                            physical.terminal(),
                            b,
                            metadata,
                            frame,
                            &mut references,
                        );
                    }
                    result
                        .electrical_clearances
                        .insert(pad.uuid, b.frozen_geometry.clearance);
                    if pad.name.is_empty()
                        && b.pin_pad_map.is_none()
                        && b.component_instance.is_none()
                    {
                        result.intentionally_netless.insert(pad.uuid);
                    }
                    if let Some(connection) = b.frozen_geometry.zone_connection {
                        result.zone_connections.insert(pad.uuid, connection);
                    }
                    if let QueryPadGeometry::Integer(p) = &physical {
                        if let Some(anchor) = b.frozen_geometry.explicit_routing_anchor()? {
                            let front = stackup
                                .layers
                                .iter()
                                .find(|l| l.layer_type == StackupLayerType::Copper)
                                .ok_or_else(|| invalid("routing anchor lacks a copper face"))?;
                            result.routing_anchors.insert(
                                pad.uuid,
                                place_cardinal_point(anchor, &package, package.layer != front.id)?,
                            );
                        }
                        result.pads.insert(pad.uuid, p.clone());
                    }
                    if result.query_pads.insert(pad.uuid, physical).is_some() {
                        return Err(invalid("duplicate per-placement Pad ID"));
                    }
                }
                Err(error) => {
                    result.unavailable.insert(pad.uuid, error.to_string());
                }
            }
        }
    }
    Ok(result)
}
pub(super) fn project_pad(
    pad: &ComponentPadSource,
    package: &PlacedPackage,
    stackup: &Stackup,
) -> Result<QueryPadGeometry, EngineError> {
    let b = pad.source_binding.as_ref().unwrap();
    let g = &b.frozen_geometry;
    let copper: Vec<_> = stackup
        .layers
        .iter()
        .filter(|l| l.layer_type == StackupLayerType::Copper)
        .map(|l| l.id)
        .collect();
    let first = *copper
        .first()
        .ok_or_else(|| invalid("missing copper stackup"))?;
    let last = *copper.last().unwrap();
    if package.layer != first && package.layer != last {
        return Err(invalid("placement side is not a declared copper face"));
    }
    let back = package.layer != first;
    let exact = package.rotation.rem_euclid(360) == 30;
    let position = if exact {
        g.position
    } else {
        place_cardinal_point(g.position, package, back)?
    };
    let side_layer = |layer| {
        if back {
            if layer == first {
                last
            } else if layer == last {
                first
            } else {
                layer
            }
        } else {
            layer
        }
    };
    let layer = match g.layer_span {
        PadstackLayerSpan::FrontAndBack if first == last => {
            return Err(invalid("front and back lands require two copper faces"));
        }
        PadstackLayerSpan::FrontAndBack | PadstackLayerSpan::FrontSurface => side_layer(first),
        PadstackLayerSpan::BackSurface if first == last => {
            return Err(invalid(
                "rear footprint land requires a distinct rear copper face",
            ));
        }
        PadstackLayerSpan::BackSurface => side_layer(last),
        _ => side_layer(g.layer),
    };
    let (copper_layers, layer_connection) = match g.layer_span {
        PadstackLayerSpan::PadLayer
        | PadstackLayerSpan::FrontSurface
        | PadstackLayerSpan::BackSurface => (vec![layer], PadLayerConnection::Separate),
        PadstackLayerSpan::FrontAndBack => {
            let connection = match (g.bore.diameter(g.drill_nm)?, g.plated) {
                (None | Some(0), _) | (_, Some(false)) => PadLayerConnection::Separate,
                (_, Some(true)) => PadLayerConnection::PlatedExteriorFaces,
                (_, None) => PadLayerConnection::Unknown,
            };
            (vec![first, last], connection)
        }
        PadstackLayerSpan::Through => {
            let c = if g.plated == Some(true) {
                PadLayerConnection::PlatedThrough
            } else if g.plated == Some(false) {
                PadLayerConnection::Separate
            } else {
                PadLayerConnection::Unknown
            };
            (copper.clone(), c)
        }
        PadstackLayerSpan::Blind {
            start_layer,
            end_layer,
        } => {
            let start = side_layer(start_layer);
            let end = side_layer(end_layer);
            let a = copper
                .iter()
                .position(|l| *l == start)
                .ok_or_else(|| invalid("missing pinned span endpoint"))?;
            let z = copper
                .iter()
                .position(|l| *l == end)
                .ok_or_else(|| invalid("missing pinned span endpoint"))?;
            let c = if g.plated == Some(true) {
                PadLayerConnection::PlatedSpan {
                    start_layer: start,
                    end_layer: end,
                }
            } else if g.plated == Some(false) {
                PadLayerConnection::Separate
            } else {
                PadLayerConnection::Unknown
            };
            (copper[a.min(z)..=a.max(z)].to_vec(), c)
        }
    };
    let mut shape = pad
        .shape
        .clone()
        .ok_or_else(|| invalid("missing placed pad geometry"))?;
    if let PadShape::ChamferedRoundRect(chamfer) = &mut shape {
        if exact && chamfer.has_cut() {
            return Err(invalid(
                "chamfer orientation needs a representable placement transform",
            ));
        }
        if back {
            chamfer.reflect_x();
        }
    }
    let mut rotation = crate::pool::pad_orientation::board_angle(
        if exact { 0 } else { package.rotation },
        g.rotation,
        back,
    );
    if let PadShape::Polygon(land) = &mut shape {
        if exact {
            return Err(invalid(
                "noncardinal polygon placement requires exact transformed vertices",
            ));
        }
        land.boundary = land
            .oriented_boundary(Point::zero(), rotation, back)
            .map_err(|e| invalid(format!("placed polygon copper: {e:?}")))?;
        if rotation.rem_euclid(180) == 90
            && let Some(crate::pool::LandAnchor::Rect { size_nm }) = &mut land.anchor
        {
            std::mem::swap(&mut size_nm.x, &mut size_nm.y);
        }
        rotation = 0;
    }
    // The exact +30° query frame owns the placement rotation. Express the
    // intrinsic rectangle in that frame before handing it to contact and display.
    let (mut width, mut height) = (pad.width_nm, pad.height_nm);
    if exact {
        match rotation.rem_euclid(180) {
            0 => (),
            90 => std::mem::swap(&mut width, &mut height),
            _ if shape == PadShape::Circle => (),
            _ => {
                return Err(invalid(
                    "local pad angle is unavailable in the exact placement frame",
                ));
            }
        }
        rotation = 0;
    }
    let physical = PlacedPad {
        uuid: pad.uuid,
        package: package.uuid,
        name: pad.name.clone(),
        net: None,
        position,
        layer,
        copper_layers,
        layer_connection,
        shape,
        diameter: pad.diameter_nm,
        width,
        height,
        drill: pad.drill_nm.unwrap_or(0),
        rotation,
        roundrect_rratio_ppm: pad.roundrect_rratio_ppm.unwrap_or(250000),
        mask_layers: vec![],
        paste_layers: vec![],
        solder_mask_margin_nm: 0,
        solder_paste_margin_nm: 0,
        solder_paste_margin_ratio_ppm: 0,
    };
    // A polygon and its cutter have independently usable manufacturing
    // geometry. Contact predicates qualify the post-drill copper separately.
    match &physical.shape {
        PadShape::Polygon(land) => land
            .oriented_boundary(physical.position, physical.rotation, false)
            .map(|_| ()),
        PadShape::ChamferedRoundRect(c) => c.validate(
            physical.width,
            physical.height,
            physical.roundrect_rratio_ppm,
        ),
        _ => crate::board::occupied_copper::validate_pad(&physical),
    }
    .map_err(|e| invalid(format!("unavailable frozen Pad geometry: {e:?}")))?;
    if exact {
        Ok(QueryPadGeometry::SourceRelative(
            SourceRelativePadGeometry::thirty(physical, package.position, back, b.clone())
                .map_err(|e| invalid(format!("exact placement: {e:?}")))?,
        ))
    } else {
        Ok(QueryPadGeometry::Integer(physical))
    }
}
fn authoritative_net(
    model: &DesignModel,
    library_basis: &DesignModel,
    pad: &PlacedPad,
    b: &ComponentPadSourceBinding,
    metadata: Option<&MetadataFrame<'_>>,
    frame: Option<&crate::substrate::journal_source_frame::VerifiedPendingSourceFrame>,
    references: &mut BTreeMap<(Uuid, u64), Option<RevisionedRef>>,
) -> Option<Uuid> {
    let recorded = b.component_instance.as_ref()?;
    let current = model.component_instances.get(&recorded.object_id)?;
    let ci = if current.object_revision == recorded.object_revision {
        recorded.clone()
    } else {
        references
            .entry((recorded.object_id, recorded.object_revision.0))
            .or_insert_with(|| {
                match (frame, metadata) {
                    (Some(frame), _) => frame.component_reference(recorded),
                    (_, Some(frame)) => frame.reference(recorded),
                    _ => model.metadata_component_reference(recorded),
                }
                .ok()
            })
            .clone()?
    };
    let map = b.pin_pad_map.as_ref()?;
    if model
        .component_instances
        .get(&ci.object_id)
        .is_none_or(|c| {
            c.object_revision != ci.object_revision
                || c.part_ref != Some(b.part.object_id)
                || !c.placed_package_refs.contains(&pad.package)
        })
        || match frame {
            Some(frame) => {
                super::pins::check_pin_in(&super::pins::PinFrame::Pending(frame), map).is_err()
            }
            None => check_pin(library_basis, map).is_err(),
        }
    {
        return None;
    }
    let mut nets = BTreeSet::new();
    for relation in model.electrical_identities.values() {
        if let crate::substrate::ElectricalIdentity::NetRelationship {
            board_net: Some(net),
            intent: crate::substrate::NetRelationshipIntent::Implemented,
            evidence,
            ..
        } = &relation.identity
            && evidence.iter().any(|e| {
                e.board_pad.object_id == pad.uuid
                    && e.component_instance == ci
                    && e.pin_pad_map.object_id == map.object_id
                    && e.pin_pad_map.object_revision == map.object_revision
                    && e.library_pad.as_ref().is_some_and(|p| {
                        p.object_id == b.library_pad.object_id
                            && p.object_revision == b.library_pad.object_revision
                    })
            })
        {
            nets.insert(net.object_id);
        }
    }
    if nets.len() == 1 {
        nets.pop_first()
    } else {
        None
    }
}

/// Read-only, source-qualified projection. Electrical assignment is qualified
/// by the same PM053 basis used by complete Run/Net queries.
pub fn component_pad_projection(
    model: &DesignModel,
    board: &Value,
) -> Result<ComponentPadProjection, EngineError> {
    let mut projection = projection_with_operations(model, board, &[])?;
    if projection
        .query_pads
        .values()
        .any(|p| p.terminal().net.is_some())
    {
        let basis = crate::substrate::electrical_basis::ElectricalBasis::new(model, &[])?;
        for pad in projection.query_pads.values_mut() {
            pad.terminal_mut().net = basis
                .pad_terminal(model, pad.terminal().uuid)
                .and_then(|p| p.net);
        }
        for pad in projection.pads.values_mut() {
            pad.net = projection.query_pads[&pad.uuid].terminal().net;
        }
    }
    Ok(projection)
}
pub(crate) fn project_value(
    mut value: Value,
    projection: &ComponentPadProjection,
) -> Result<Value, EngineError> {
    if projection.pads.is_empty() && projection.unavailable.is_empty() {
        return Ok(value);
    }
    if value.get("pads").is_none() {
        value["pads"] = serde_json::json!({});
    }
    let map = value
        .get_mut("pads")
        .and_then(Value::as_object_mut)
        .ok_or_else(|| invalid("missing canonical Pad source map"))?;
    for id in projection.query_pads.keys() {
        if map.contains_key(&id.to_string()) {
            return Err(invalid(
                "placed Pad query geometry collides with authored source",
            ));
        }
    }
    for (id, pad) in &projection.pads {
        if map
            .insert(id.to_string(), serde_json::to_value(pad)?)
            .is_some()
        {
            return Err(invalid(
                "placed Pad projection collides with another authored source",
            ));
        }
    }
    // A failed transform remains explicit. Source identity can be inspected;
    // dependent physical membership must not advertise a partial result.
    value["component_pad_unavailable"] = serde_json::to_value(&projection.unavailable)?;
    Ok(value)
}

#[cfg(test)]
mod package_basis_tests {
    use super::*;
    use crate::api::native_write::{self as native, WriteProvenance, commit_prepared, library::*};
    use crate::substrate::{CommitSource, ProjectResolver};
    use serde_json::json;

    #[test]
    fn prospective_part_rejects_changed_package_shard_with_unchanged_owner() {
        let root =
            std::env::temp_dir().join(format!("datum_package_source_guard_{}", Uuid::new_v4()));
        native::genesis::bootstrap_native_project(
            &root,
            native::genesis::GenesisSpec {
                project_name: "Package source guard".into(),
                existing_ids: None,
            },
        )
        .unwrap();
        let mut accepted = ProjectResolver::new(&root).resolve().unwrap();
        let id = Uuid::new_v4();
        let prepared = build_pool_library_write(
            &accepted,
            WriteProvenance::new(
                "package-source-test",
                CommitSource::Test,
                "Retain exact Package source",
            ),
            Some("pool"),
            vec![PoolLibraryOperationSpec::Create {
                target: PoolLibraryObjectTarget::new("pool", "packages", id),
                object: pool_package_payload(id, "Body", json!({})),
            }],
        )
        .unwrap();
        commit_prepared(&mut accepted, &root, prepared).unwrap();
        let owner = accepted.objects[&id].source_shard_id;
        // Fault inputs only: no synthetic staged journal or successful
        // compensation is claimed. Actual positive compensation is covered by
        // the retained physical/connected-Net ordinary history regressions.
        for hash in [true, false] {
            let mut candidate = accepted.clone();
            let source = candidate
                .source_shards
                .iter_mut()
                .find(|s| s.shard_id == owner)
                .unwrap();
            if hash {
                source.content_hash = "foreign body payload".into();
            } else {
                source.path = source.path.with_file_name("foreign-package.json");
            }
            assert_eq!(candidate.objects, accepted.objects);
            assert!(
                validate_library_basis(&candidate, &accepted, &[])
                    .unwrap_err()
                    .to_string()
                    .contains("unchanged Package source owners, counters and shards")
            );
        }
        std::fs::remove_dir_all(root).unwrap();
    }
}

pub(crate) fn place_cardinal_point(
    local: Point,
    package: &PlacedPackage,
    back: bool,
) -> Result<Point, EngineError> {
    let x = if back {
        local
            .x
            .checked_neg()
            .ok_or_else(|| invalid("placement reflection range"))?
    } else {
        local.x
    };
    let y = local.y;
    let (x, y) = match package.rotation.rem_euclid(360) {
        0 => (x, y),
        90 => (
            y.checked_neg()
                .ok_or_else(|| invalid("placement rotation range"))?,
            x,
        ),
        180 => (
            x.checked_neg()
                .ok_or_else(|| invalid("placement rotation range"))?,
            y.checked_neg()
                .ok_or_else(|| invalid("placement rotation range"))?,
        ),
        270 => (
            y,
            x.checked_neg()
                .ok_or_else(|| invalid("placement rotation range"))?,
        ),
        _ => {
            return Err(invalid(
                "exact local-point transform for this rotation is unavailable; no rounded authority",
            ));
        }
    };
    Ok(Point::new(
        package
            .position
            .x
            .checked_add(x)
            .ok_or_else(|| invalid("placement position range"))?,
        package
            .position
            .y
            .checked_add(y)
            .ok_or_else(|| invalid("placement position range"))?,
    ))
}
