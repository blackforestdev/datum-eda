//! Explicit PM057 Pad adoption/rematerialization/replacement through the existing
//! package source owner. Supplied correspondence, never names or geometry, keeps IDs.
use super::*;
use crate::pool::{Footprint, Package, Pad, Padstack, Part};
use crate::substrate::{
    SourceShardTaxon as T,
    component_pad_source::{
        self as source, ComponentPadSource, ComponentPadSourceBinding, FrozenPadGeometry,
        PinnedPadLibrarySource,
    },
};
use std::collections::{BTreeMap, BTreeSet};
mod aperture;
mod component_binding;
mod geometry;
pub(crate) use geometry::plan_geometry;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PadLandPatternSource {
    Footprint(Uuid),
    LegacyPackage,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlacedPadCorrespondence {
    pub placed_pad_id: Uuid,
    pub target_library_pad: PinnedPadLibrarySource,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComponentPadMaterializationRequest {
    pub placement: PlacedPackage,
    pub land_pattern: PadLandPatternSource,
    pub component_instance: Option<Uuid>,
    pub pin_pad_map: Option<Uuid>,
    pub correspondences: Vec<PlacedPadCorrespondence>,
    pub adopt_existing: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComponentPadTransition {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) courtyard_projection_hash: Option<String>,
    pub target_part: PinnedPadLibrarySource,
    pub target_package: PinnedPadLibrarySource,
    pub target_land_pattern: PinnedPadLibrarySource,
    pub project_id: Uuid,
    pub board_id: Uuid,
    pub package_id: Uuid,
    pub correspondences: Vec<PlacedPadCorrespondence>,
    pub allocations: BTreeMap<Uuid, Uuid>,
    pub retirements: BTreeSet<Uuid>,
    pub legacy_references: BTreeSet<Uuid>,
    pub library_source_registrations: BTreeMap<Uuid, crate::substrate::DomainObject>,
}
fn invalid(reason: &str) -> EngineError {
    EngineError::Validation(format!("component Pad materialization: {reason}"))
}
/// Build an existing placement's explicit adoption, replacement or
/// rematerialization. The returned journal payload carries every allocation,
/// retirement and old/new binding; no source write occurs while preparing.
pub fn build_materialize_component_pad_sources(
    model: &DesignModel,
    provenance: WriteProvenance,
    request: &ComponentPadMaterializationRequest,
) -> Result<PreparedWrite, EngineError> {
    build_with_sources(model, provenance, request, None)
}

fn build_with_sources(
    model: &DesignModel,
    provenance: WriteProvenance,
    request: &ComponentPadMaterializationRequest,
    target: Option<&source::PlannedPadSources<'_>>,
) -> Result<PreparedWrite, EngineError> {
    let board = model.materialized_source_shard_value(SourceShardKind::BoardRoot)?;
    if board["schema_version"].as_u64() != Some(4) {
        return Err(invalid("separate profile-4 adoption is required"));
    }
    let key = request.placement.uuid.to_string();
    let current: PlacedPackage = serde_json::from_value(board["packages"][&key].clone())?;
    let mut expected = current.clone();
    expected.package = request.placement.package;
    if expected != request.placement {
        return Err(invalid(
            "request differs from the guarded placement/Part preimage",
        ));
    }
    let (mut pads, mut transition) = materialize(model, request, &board, None, target)?;
    let binding_updates =
        component_binding::refresh_with_sources(model, request, &board, &mut pads, target)?;
    let previous = source::stored_materialization(&board, request.placement.uuid)?;
    let mut guards: BTreeSet<_> = pads
        .iter()
        .flat_map(|p| {
            let b = p.source_binding.as_ref().unwrap();
            [
                b.part.owner_id,
                b.package.owner_id,
                b.land_pattern.owner_id,
                b.padstack.owner_id,
            ]
        })
        .chain(pads.iter().filter_map(|p| {
            p.source_binding
                .as_ref()?
                .pin_pad_map
                .as_ref()
                .map(|p| p.owner_id)
        }))
        .collect();
    guards.extend([
        transition.target_part.owner_id,
        transition.target_package.owner_id,
        transition.target_land_pattern.owner_id,
    ]);
    guards.insert(serde_json::from_value(board["uuid"].clone())?);
    guards.insert(model.project.project_id);
    guards.extend(pads.iter().filter_map(|p| {
        p.source_binding
            .as_ref()?
            .process_snapshot
            .as_ref()?
            .profile
            .as_ref()
            .map(|pin| pin.profile.uuid)
    }));
    let mut next = previous.clone();
    let land = match target {
        Some(target) => target.source_value(&transition.target_land_pattern)?,
        None => source::source_value(model, &transition.target_land_pattern)?,
    };
    transition.set_placement_feature_source(&land, &mut next)?;
    next.insert("component_pads".into(), serde_json::to_value(pads)?);
    next.insert(
        "pad_source_transition".into(),
        serde_json::to_value(transition)?,
    );
    let mut composer = BatchComposer::compose(model, provenance)
        .push_op(Operation::SetBoardPackagePackage {
            package_id: request.placement.uuid,
            package_ref_id: request.placement.package,
            previous_materialized: serde_json::Value::Object(previous),
            materialized: serde_json::Value::Object(next),
        })
        .push_ops(binding_updates)
        .primary_object(request.placement.uuid);
    if let Some(id) = request.component_instance {
        let object = model
            .objects
            .get(&id)
            .ok_or_else(|| invalid("missing ComponentInstance registration"))?;
        composer = composer.push_op(Operation::GuardObjectRevision {
            object_id: id,
            expected_object_revision: object.object_revision,
        });
    }
    for id in guards {
        let object = model
            .objects
            .get(&id)
            .ok_or_else(|| invalid("missing materialization source-owner registration"))?;
        composer = composer.push_op(Operation::GuardObjectRevision {
            object_id: id,
            expected_object_revision: object.object_revision,
        });
    }
    composer.finish()
}

/// Capture the actual target producer for an explicitly requested correspondence.
/// This query returns a pin; it never supplies a placed-Pad identity or continuity.
pub fn capture_component_library_pad(
    model: &DesignModel,
    package_id: Uuid,
    land_pattern: &PadLandPatternSource,
    pad_id: Uuid,
) -> Result<PinnedPadLibrarySource, EngineError> {
    let owner = match land_pattern {
        PadLandPatternSource::Footprint(id) => source::capture_root(model, *id, T::PoolFootprint)?,
        PadLandPatternSource::LegacyPackage => {
            source::capture_root(model, package_id, T::PoolPackage)?
        }
    };
    source::capture_pad(model, &owner, pad_id)
}
/// Prepare journal-owned Pad sources alongside an existing materialization's
/// other geometry. This is build-only; profile adoption remains separate.
pub fn prepare_component_pad_materialization(
    model: &DesignModel,
    request: &ComponentPadMaterializationRequest,
    materialized: &serde_json::Value,
) -> Result<serde_json::Value, EngineError> {
    let board = model.materialized_source_shard_value(SourceShardKind::BoardRoot)?;
    let (pads, mut transition) = materialize(model, request, &board, None, None)?;
    let mut value = materialized
        .as_object()
        .cloned()
        .ok_or_else(|| invalid("materialization must be an object"))?;
    let land = source::source_value(model, &transition.target_land_pattern)?;
    transition.set_placement_feature_source(&land, &mut value)?;
    value.insert("component_pads".into(), serde_json::to_value(pads)?);
    value.insert(
        "pad_source_transition".into(),
        serde_json::to_value(transition)?,
    );
    Ok(serde_json::Value::Object(value))
}

fn materialize(
    model: &DesignModel,
    request: &ComponentPadMaterializationRequest,
    board: &serde_json::Value,
    initial_allocations: Option<&BTreeMap<Uuid, Uuid>>,
    target: Option<&source::PlannedPadSources<'_>>,
) -> Result<(Vec<ComponentPadSource>, ComponentPadTransition), EngineError> {
    let placement = &request.placement;
    let board_id: Uuid = serde_json::from_value(board["uuid"].clone())?;
    let capture_root = |id, taxon| match target {
        Some(target) => target.capture_root(id, taxon),
        None => source::capture_root(model, id, taxon),
    };
    let read = |pin: &PinnedPadLibrarySource| match target {
        Some(target) => target.source_value(pin),
        None => source::source_value(model, pin),
    };
    let part_pin = capture_root(placement.part, T::PoolPart)?;
    let part: Part = serde_json::from_value(read(&part_pin)?)?;
    let package_pin = capture_root(placement.package, T::PoolPackage)?;
    let package: Package = serde_json::from_value(read(&package_pin)?)?;
    let (owner, mut pads): (PinnedPadLibrarySource, Vec<Pad>) = match request.land_pattern {
        PadLandPatternSource::Footprint(id) => {
            let owner = capture_root(id, T::PoolFootprint)?;
            let footprint = Footprint::from_persisted(read(&owner)?)?;
            if footprint.package != placement.package {
                return Err(invalid("selected Footprint belongs to another Package"));
            }
            source::process::validate_stencil_placement(&footprint, placement, board)?;
            (owner, footprint.pads.into_values().collect())
        }
        PadLandPatternSource::LegacyPackage => {
            (package_pin.clone(), package.pads.into_values().collect())
        }
    };
    let ci = request
        .component_instance
        .map(|id| {
            let ci = model
                .component_instances
                .get(&id)
                .filter(|ci| {
                    ci.placed_package_refs.contains(&placement.uuid)
                        && ci.part_ref == Some(placement.part)
                })
                .ok_or_else(|| invalid("foreign or stale ComponentInstance relationship"))?;
            Ok::<_, EngineError>(crate::substrate::RevisionedRef {
                object_id: id,
                object_revision: ci.object_revision,
            })
        })
        .transpose()?;
    let pin_pad_map = request
        .pin_pad_map
        .map(|id| capture_root(id, T::PoolPinPadMap))
        .transpose()?;
    if let Some(map) = &pin_pad_map {
        let map_value = read(map)?;
        let selected_footprint = match request.land_pattern {
            PadLandPatternSource::Footprint(id) => Some(id),
            PadLandPatternSource::LegacyPackage => None,
        };
        if map_value["footprint"] != serde_json::json!(selected_footprint) {
            return Err(invalid("PinPadMap belongs to another land pattern"));
        }
        if map_value["part"] != serde_json::json!(placement.part) {
            return Err(invalid("PinPadMap belongs to another Part"));
        }
        if let Some(ci) = &ci
            && !model.component_instances[&ci.object_id]
                .library_bindings
                .values()
                .any(|b| {
                    b.binding_role == crate::substrate::LibraryBindingRole::PinPadMap
                        && b.target_object_id == map.object_id
                        && b.pinned_object_revision == map.object_revision
                })
        {
            return Err(invalid(
                "ComponentInstance does not pin the selected PinPadMap",
            ));
        }
    }
    if let Some(allocations) = initial_allocations {
        if allocations.keys().copied().collect::<BTreeSet<_>>()
            != pads.iter().map(|p| p.uuid).collect()
        {
            return Err(invalid(
                "initial allocation set does not match the complete footprint",
            ));
        }
        pads.sort_by_key(|p| p.uuid);
    }
    let previous: Vec<ComponentPadSource> = serde_json::from_value(
        board["component_pads"][placement.uuid.to_string()]
            .as_array()
            .map_or_else(
                || serde_json::json!([]),
                |v| serde_json::Value::Array(v.clone()),
            ),
    )?;
    let old: BTreeMap<_, _> = previous.iter().map(|p| (p.uuid, p)).collect();
    if old.len() != previous.len() {
        return Err(invalid("duplicate old Pad references"));
    }
    let mut supplied = BTreeMap::new();
    let mut kept = BTreeSet::new();
    for pair in &request.correspondences {
        let old_pad = old
            .get(&pair.placed_pad_id)
            .ok_or_else(|| invalid("correspondence targets a foreign placed Pad"))?;
        old_pad.validate_frozen()?;
        let binding = old_pad.source_binding.as_ref().unwrap();
        if binding.package_id != placement.uuid
            || binding.project_id != model.project.project_id
            || binding.board_id != board_id
        {
            return Err(invalid("foreign old source binding"));
        }
        if let Some(target) = target {
            target.continuity(&binding.library_pad, &pair.target_library_pad)?;
        } else {
            source::continuity(model, &binding.library_pad, &pair.target_library_pad)?;
        }
        if pair.target_library_pad.owner_id != owner.object_id
            || pair.target_library_pad.relative_path != owner.relative_path
            || supplied
                .insert(pair.target_library_pad.object_id, pair.placed_pad_id)
                .is_some()
            || !kept.insert(pair.placed_pad_id)
        {
            return Err(invalid(
                "correspondence is not one-to-one in the selected land pattern",
            ));
        }
    }
    if request.adopt_existing
        && (!request.correspondences.is_empty()
            || previous.iter().any(|p| p.source_binding.is_some()))
    {
        return Err(invalid(
            "adoption requires legacy unbound geometry and fresh allocations",
        ));
    }
    let land = read(&owner)?;
    let footprint = owner.object_id != package_pin.object_id;
    let has_footprint_features =
        footprint && crate::pool::Footprint::source_has_placement_features(&land);
    let mut transition = ComponentPadTransition {
        courtyard_projection_hash: None,
        target_part: part_pin.clone(),
        target_package: package_pin.clone(),
        target_land_pattern: owner.clone(),
        project_id: model.project.project_id,
        board_id,
        package_id: placement.uuid,
        correspondences: request.correspondences.clone(),
        allocations: BTreeMap::new(),
        retirements: old
            .iter()
            .filter(|(id, p)| p.source_binding.is_some() && !kept.contains(id))
            .map(|(id, _)| *id)
            .collect(),
        library_source_registrations: BTreeMap::new(),
        legacy_references: old
            .values()
            .filter(|p| p.source_binding.is_none())
            .map(|p| p.uuid)
            .collect(),
    };
    let mut result = Vec::new();
    let mut library_ids = BTreeSet::new();
    for pad in pads {
        if !library_ids.insert(pad.uuid) {
            return Err(invalid("duplicate library Pad"));
        }
        let library_pad = match target {
            Some(target) => target.capture_pad(&owner, pad.uuid)?,
            None => source::capture_pad(model, &owner, pad.uuid)?,
        };
        if let Some(pair) = request
            .correspondences
            .iter()
            .find(|p| p.target_library_pad.object_id == pad.uuid)
            && pair.target_library_pad != library_pad
        {
            return Err(invalid(
                "correspondence target source pin differs from the actual producer",
            ));
        }
        let padstack_pin = capture_root(pad.padstack, T::PoolPadstack)?;
        let padstack: Padstack = serde_json::from_value(read(&padstack_pin)?)?;
        let aperture = padstack
            .aperture
            .clone()
            .ok_or_else(|| invalid("Padstack has no exact supported aperture"))?;
        let drill_nm = padstack.bore.diameter(padstack.drill_nm)?;
        let geometry = FrozenPadGeometry {
            rotation: pad.rotation,
            bore: padstack.bore,
            name: pad.name.clone(),
            position: pad.position,
            layer: pad.layer,
            aperture: aperture.clone(),
            drill_nm,
            layer_span: padstack.layer_span.clone(),
            plated: padstack.plated,
            pad_function: padstack.pad_function,
            mask_geometry: padstack.mask_geometry,
            routing_anchor_offset_nm: padstack.routing_anchor_offset_nm,
            process_faces: padstack.process_faces,
            zone_connection: padstack.zone_connection,
            clearance: padstack.clearance,
            thermal_bridge_angle_microdegrees: padstack
                .thermal
                .as_ref()
                .and_then(|t| t.bridge_angle_microdegrees),
            has_footprint_features,
        };
        let (shape, diameter_nm, width_nm, height_nm, roundrect_rratio_ppm) =
            aperture::dimensions(&aperture)?;
        if request.adopt_existing {
            aperture::validate_legacy(&previous, &pad, &padstack, &aperture)?;
        }
        let uuid = if let Some(id) = supplied.get(&pad.uuid) {
            *id
        } else {
            let id = match initial_allocations {
                Some(allocations) => allocations[&pad.uuid],
                None => Uuid::new_v4(),
            };
            if model.objects.contains_key(&id)
                || model.journal.iter().any(|t| t.diff.created.contains(&id))
            {
                return Err(invalid(
                    "allocation collides with current or historical identity",
                ));
            }
            transition.allocations.insert(pad.uuid, id);
            id
        };
        result.push(ComponentPadSource {
            uuid,
            name: pad.name,
            position: pad.position,
            padstack: pad.padstack,
            layer: pad.layer,
            drill_nm,
            shape: Some(shape),
            diameter_nm,
            width_nm,
            height_nm,
            roundrect_rratio_ppm,
            source_binding: Some(ComponentPadSourceBinding {
                project_id: model.project.project_id,
                board_id,
                package_id: placement.uuid,
                materialized_against: model.model_revision.clone(),
                part: part_pin.clone(),
                package: package_pin.clone(),
                land_pattern: owner.clone(),
                library_pad,
                padstack: padstack_pin,
                component_instance: ci.clone(),
                pin_pad_map: pin_pad_map.clone(),
                frozen_geometry: geometry,
                process_snapshot: None,
            }),
        });
        let last = result.last_mut().expect("newly materialized Pad");
        let snapshot = match target {
            Some(target) => source::process::capture_planned(target, board, last, placement)?,
            None => source::process::capture(model, board, last, placement)?,
        };
        last.source_binding.as_mut().unwrap().process_snapshot = snapshot;
    }
    if supplied.keys().any(|id| !library_ids.contains(id))
        || (request.adopt_existing && previous.len() != result.len())
    {
        return Err(invalid(
            "correspondence does not account for the whole materialization",
        ));
    }
    if part.uuid != placement.part {
        return Err(invalid("Part source UUID mismatch"));
    }
    for pad in &result {
        let p = &pad.source_binding.as_ref().unwrap().library_pad;
        if model
            .objects
            .get(&p.object_id)
            .is_none_or(|o| o.domain != "pool" || o.source_shard_id != p.source_shard_id)
        {
            transition.library_source_registrations.insert(
                p.object_id,
                crate::substrate::DomainObject {
                    object_id: p.object_id,
                    object_revision: p.object_revision,
                    source_shard_id: p.source_shard_id,
                    domain: "pool".into(),
                    kind: p.object_id.to_string(),
                },
            );
        }
    }
    result.sort_by_key(|p| p.uuid);
    for pad in &result {
        pad.validate_frozen()?;
    }
    Ok((result, transition))
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod exact30_tests;

/// Initial creation pins the prospective CI declared in the same canonical batch.
/// Full source/process materialization is reused; commit independently verifies
/// the exact CI preimage, first-birth package and complete allocation set.
pub(crate) fn initial_materialization(
    model: &DesignModel,
    placement: PlacedPackage,
    footprint: Uuid,
    map: Uuid,
    ci: crate::substrate::RevisionedRef,
    allocations: &BTreeMap<Uuid, Uuid>,
) -> Result<serde_json::Value, EngineError> {
    let owner = model
        .component_instances
        .get(&ci.object_id)
        .filter(|owner| {
            owner.authority == crate::substrate::ComponentInstanceAuthority::Authored
                && owner.placed_package_refs.is_empty()
                && owner.part_ref == Some(placement.part)
                && owner.object_revision.0.checked_add(1) == Some(ci.object_revision.0)
        })
        .ok_or_else(|| invalid("initial materialization requires the declared next authored CI"))?;
    let _ = owner;
    let mut payload = super::footprint_graphics::materialize(model, &placement, footprint)?;
    let request = ComponentPadMaterializationRequest {
        placement,
        land_pattern: PadLandPatternSource::Footprint(footprint),
        component_instance: None,
        pin_pad_map: Some(map),
        correspondences: vec![],
        adopt_existing: false,
    };
    let board = model.materialized_source_shard_value(SourceShardKind::BoardRoot)?;
    let (mut pads, mut transition) = materialize(model, &request, &board, Some(allocations), None)?;
    for pad in &mut pads {
        pad.source_binding
            .as_mut()
            .ok_or_else(|| invalid("missing initial Pad source"))?
            .component_instance = Some(ci.clone());
    }
    let land = source::source_value(model, &transition.target_land_pattern)?;
    transition.set_placement_feature_source(
        &land,
        payload
            .as_object_mut()
            .ok_or_else(|| invalid("invalid placement payload"))?,
    )?;
    payload["component_pads"] = serde_json::to_value(pads)?;
    payload["pad_source_transition"] = serde_json::to_value(transition)?;
    Ok(payload)
}

#[cfg(test)]
mod proposal_tests;

#[cfg(test)]
mod component_binding_tests;

impl ComponentPadTransition {
    pub(crate) fn placement_feature_source<'a>(
        &self,
        source: &'a serde_json::Value,
    ) -> Option<&'a serde_json::Value> {
        (self.target_land_pattern.object_id != self.target_package.object_id
            && crate::pool::Footprint::source_has_placement_features(source))
        .then_some(source)
    }

    fn set_placement_feature_source(
        &mut self,
        land: &serde_json::Value,
        fields: &mut serde_json::Map<String, serde_json::Value>,
    ) -> Result<(), EngineError> {
        fields.remove("component_courtyard_projections");
        self.courtyard_projection_hash = None;
        fields.remove("component_padless_footprint_pins");
        if let Some(drawings) = self.placement_feature_source(land) {
            if land["pads"].as_object().is_none_or(|pads| pads.is_empty()) {
                fields.insert(
                    "component_padless_footprint_pins".into(),
                    serde_json::json!(self.target_land_pattern),
                );
            }
            if let Some(upgrade) = crate::library_assets::CourtyardUpgrade::for_placement(drawings)?
            {
                let projection = serde_json::json!({"version":1,"source_hash":self.target_land_pattern.owner_value_hash,"upgrade":upgrade});
                self.courtyard_projection_hash = Some(source::hash_value(&projection)?);
                fields.insert("component_courtyard_projections".into(), projection);
            }
            fields.insert("component_footprint_sources".into(), drawings.clone());
        } else {
            fields.remove("component_footprint_sources");
        }
        Ok(())
    }
}
