//! Explicit process selection scoped to an identified placed pad. Source payloads remain intact.
use super::*;
use crate::pool::{PadstackLayerSpan, PadstackProcessFaces, process::ConcreteProcessBasis};
use crate::substrate::component_pad_source::FrozenPadGeometry;
use crate::substrate::library_asset_resolver::placement_text::{References, RetainedPadProcess};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PlacedSelection {
    pub(crate) basis: ConcreteProcessBasis,
    pub(crate) retained: Option<RetainedPadProcess>,
}

impl PlacedSelection {
    fn resolve(
        &self,
        footprint: &Value,
        stack: &Value,
    ) -> Result<EffectivePadstackProcess, EngineError> {
        self.basis.validate()?;
        if footprint.get("process_basis").is_some() {
            return Err(invalid(
                "a placed process selection cannot replace a footprint selector",
            ));
        }
        let mut selected = footprint.clone();
        selected["process_basis"] = serde_json::to_value(ProcessBasisSelector::Inline {
            basis: self.basis.clone(),
        })?;
        let mut viewed_stack = stack.clone();
        if let Some(source) = &self.retained {
            viewed_stack["mask_geometry"] = serde_json::to_value(source.mask_geometry)?;
        }
        resolve_padstack_process(&viewed_stack, &selected, None)
    }
}

impl FrozenProcessSnapshot {
    pub(super) fn process_span<'a>(
        &'a self,
        frozen: &'a FrozenPadGeometry,
    ) -> &'a PadstackLayerSpan {
        self.reviewed
            .as_ref()
            .and_then(|selection| selection.retained.as_ref())
            .map_or(&frozen.layer_span, |source| &source.layer_span)
    }

    pub(super) fn process_faces(&self, frozen: &FrozenPadGeometry) -> Option<PadstackProcessFaces> {
        self.reviewed
            .as_ref()
            .and_then(|selection| selection.retained.as_ref())
            .map(|source| source.process_faces)
            .or(frozen.process_faces)
    }

    pub(super) fn resolve_frozen_process(&self) -> Result<EffectivePadstackProcess, EngineError> {
        match &self.reviewed {
            Some(selection) if self.profile.is_none() => {
                selection.resolve(&self.raw_footprint, &self.raw_padstack)
            }
            Some(_) => Err(invalid(
                "placement-local process contains an unrelated profile pin",
            )),
            None => resolve_padstack_process(
                &self.raw_padstack,
                &self.raw_footprint,
                pinned(&self.profile),
            ),
        }
    }
}

pub(crate) fn capture_review(
    model: &DesignModel,
    board: &Value,
    pad: &ComponentPadSource,
    pose: &PlacedPackage,
    capability: &ProcessSourceCapability,
    basis: &ConcreteProcessBasis,
    sources: &mut References<'_>,
) -> Result<FrozenProcessSnapshot, EngineError> {
    let (binding, footprint, stack) = checked_inputs(model, board, pad, pose)?;
    if footprint.get("process_basis").is_some() {
        // Use the original selector and profile pins, including partial per-edge overrides.
        let mut adopted = board.clone();
        adopted["process_source_capability"] = serde_json::to_value(capability)?;
        return capture(model, &adopted, pad, pose)?
            .ok_or_else(|| invalid("existing process selector is unresolved"));
    }
    let frozen = &binding.frozen_geometry;
    if frozen.has_footprint_features {
        let mut adopted = board.clone();
        adopted["process_source_capability"] = serde_json::to_value(capability)?;
        let source = crate::pool::Footprint::from_persisted(footprint.clone())?;
        super::validate_stencil_placement(&source, pose, &adopted)?;
        if source
            .mounting_holes
            .iter()
            .any(|hole| hole.mask_both_faces && hole.mask_margin_nm.is_none())
        {
            return Err(invalid(
                "separate mounting-hole mask requires its footprint process selector",
            ));
        }
    }
    let retained = retained_source(model, binding, &stack, Some(sources))?;
    let selection = PlacedSelection {
        basis: basis.clone(),
        retained,
    };
    let effective = selection.resolve(&footprint, &stack)?;
    let stackup: Stackup = serde_json::from_value(board["stackup"].clone())?;
    let copper = super::super::projection::project_pad(pad, pose, &stackup)?;
    let (span, faces) = selection
        .retained
        .as_ref()
        .map_or((&frozen.layer_span, frozen.process_faces), |s| {
            (&s.layer_span, Some(s.process_faces))
        });
    let membership = capability.membership_for_span(
        &stackup,
        &copper.terminal().copper_layers,
        &effective,
        span,
        faces.map(|f| (f, pose.layer != capability.front.copper_layer)),
    )?;
    let result = FrozenProcessSnapshot {
        version: 2,
        reviewed: Some(selection),
        effective,
        membership,
        capability: capability.clone(),
        stackup_value_hash: stackup_hash(&stackup, capability)?,
        stackup,
        profile: None,
        raw_padstack: stack,
        raw_footprint: footprint,
        transform_basis: pose.clone(),
    };
    result.validate(pad)?;
    Ok(result)
}

pub(super) fn checked_inputs<'a>(
    model: &DesignModel,
    board: &Value,
    pad: &'a ComponentPadSource,
    pose: &PlacedPackage,
) -> Result<(&'a super::super::ComponentPadSourceBinding, Value, Value), EngineError> {
    let binding = pad
        .source_binding
        .as_ref()
        .ok_or_else(|| invalid("pad has no verified source binding"))?;
    pad.validate_frozen()?;
    if binding.project_id != model.project.project_id
        || binding.package_id != pose.uuid
        || binding.part.object_id != pose.part
        || binding.package.object_id != pose.package
        || board["uuid"] != serde_json::json!(binding.board_id)
        || !super::super::projection::recorded(model, pose.uuid, pad, &[])
        || model.objects.get(&pad.uuid).is_none_or(|o| {
            o.domain != "board"
                || model
                    .source_shards
                    .iter()
                    .find(|s| s.shard_id == o.source_shard_id)
                    .is_none_or(|s| s.kind != SourceShardKind::BoardRoot)
        })
    {
        return Err(invalid(
            "placed pad is missing its journaled registration or identity",
        ));
    }
    binding.validate_component_reference(
        binding
            .component_instance
            .as_ref()
            .and_then(|r| model.component_instances.get(&r.object_id)),
    )?;
    if let Some(map) = &binding.pin_pad_map {
        super::super::check_pin(model, map)?;
    }
    for pin in [
        &binding.part,
        &binding.package,
        &binding.land_pattern,
        &binding.library_pad,
        &binding.padstack,
    ] {
        super::super::check_pin(model, pin)?;
    }
    let footprint = source_value(model, &binding.land_pattern)?;
    let stack = source_value(model, &binding.padstack)?;
    Ok((binding, footprint, stack))
}
pub(super) fn retained_source(
    model: &DesignModel,
    binding: &super::super::ComponentPadSourceBinding,
    stack: &Value,
    sources: Option<&mut References<'_>>,
) -> Result<Option<RetainedPadProcess>, EngineError> {
    let frozen = &binding.frozen_geometry;
    Ok(
        if frozen.process_faces.is_none()
            && frozen.layer_span == PadstackLayerSpan::PadLayer
            && frozen.drill_nm.is_none()
        {
            Some(
                sources
                    .ok_or_else(|| invalid("historical footprint evidence unavailable"))?
                    .process_source(
                        model,
                        &binding.land_pattern,
                        &binding.library_pad,
                        &binding.padstack,
                        stack,
                    )?,
            )
        } else {
            None
        },
    )
}
