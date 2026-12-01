//! Resolve a recorded footprint selector and transform exact openings into board space.
use super::*;
pub(super) fn profile_for_footprint(
    model: &DesignModel,
    raw_footprint: &Value,
) -> Result<Option<FrozenProfilePin>, EngineError> {
    let selector: Option<ProcessBasisSelector> = raw_footprint
        .get("process_basis")
        .map(|v| serde_json::from_value(v.clone()))
        .transpose()?;
    Ok(
        if let Some(ProcessBasisSelector::ProjectProfile { profile_id, .. }) = selector {
            let profiles = crate::api::native_write::process::profiles(model)?
                .ok_or_else(|| invalid("selected process profile collection is absent"))?;
            let profile = profiles.get(&profile_id).cloned().ok_or_else(|| {
                invalid(format!("selected process profile {profile_id} is absent"))
            })?;
            let object = model.objects.get(&profile_id).ok_or_else(|| {
                invalid(format!(
                    "selected process profile {profile_id} lacks canonical identity"
                ))
            })?;
            let value_hash = hash(&serde_json::to_value(&profile)?)?;
            Some(FrozenProfilePin {
                project_id: model.project.project_id,
                profile,
                object_revision: object.object_revision,
                value_hash,
            })
        } else {
            None
        },
    )
}

pub(super) fn project_geometry(
    pad: &ComponentPadSource,
    placement: &PlacedPackage,
    stackup: &Stackup,
    capability: &ProcessSourceCapability,
    effective: &EffectivePadstackProcess,
    span: &crate::pool::PadstackLayerSpan,
    faces: Option<crate::pool::PadstackProcessFaces>,
) -> Result<PlacedProcessGeometry, EngineError> {
    let projected = super::super::projection::project_pad(pad, placement, stackup)?;
    let frozen = &pad
        .source_binding
        .as_ref()
        .ok_or_else(|| invalid("process geometry lacks binding"))?
        .frozen_geometry;
    Ok(PlacedProcessGeometry {
        pad_id: pad.uuid,
        source_capability: Some(capability.clone()),
        center_nm: projected.center(),
        rotation: crate::pool::pad_orientation::board_angle(
            placement.rotation,
            frozen.rotation,
            placement.layer != capability.front.copper_layer,
        ),
        reflected: placement.layer != capability.front.copper_layer,
        effective: effective.clone(),
        membership: capability.membership_for_span(
            stackup,
            &projected.terminal().copper_layers,
            effective,
            span,
            faces.map(|s| (s, placement.layer != capability.front.copper_layer)),
        )?,
    })
}
