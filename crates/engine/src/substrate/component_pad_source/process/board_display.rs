//! Read-only PCB view of pad openings inherited from the board's saved process setup.
use super::*;
use crate::board::StackupLayerType;
use crate::pool::{PadstackMaskPolicy, PadstackPastePolicy, process::ConcreteProcessBasis};
use crate::substrate::library_asset_resolver::placement_text::References;
use std::collections::BTreeMap;

pub struct BoardDisplayOpenings<'a> {
    model: &'a DesignModel,
    board: &'a Value,
    stackup: Stackup,
    capability: ProcessSourceCapability,
    basis: Option<ConcreteProcessBasis>,
    references: Option<References<'a>>,
}

fn board_basis(setup: &Value) -> Option<ConcreteProcessBasis> {
    Some(ConcreteProcessBasis {
        mask: PadstackMaskPolicy::ExpansionNm(setup.get("pad_to_mask_clearance_nm")?.as_i64()?),
        paste: PadstackPastePolicy::ExpansionNm(setup.get("pad_to_paste_clearance_nm")?.as_i64()?),
        paste_ratio_ppm: setup.get("pad_to_paste_ratio_ppm")?.as_i64()?,
        declared_basis: "Board pad expansion setup".into(),
        provenance: serde_json::json!({"source":"pad_expansion_setup","setup":setup}),
    })
}

impl<'a> BoardDisplayOpenings<'a> {
    pub fn new(model: &'a DesignModel, board: &'a Value) -> Option<Self> {
        let stackup: Stackup = serde_json::from_value(board["stackup"].clone()).ok()?;
        let capability = capability_from_board(board).ok()?.or_else(|| {
            ProcessSourceCapability::from_named_layers(stackup.layers.iter().map(|l| {
                let kind = match l.layer_type {
                    StackupLayerType::Copper => "copper",
                    StackupLayerType::SolderMask => "mask",
                    StackupLayerType::Paste => "paste",
                    _ => "",
                };
                (l.id, l.name.as_str(), kind)
            }))
        });
        let capability = capability?;
        capability.validate(&stackup).ok()?;
        Some(Self {
            model,
            board,
            stackup,
            capability,
            basis: board_basis(&board["pad_expansion_setup"]),
            references: References::new(model).ok(),
        })
    }

    pub(crate) fn geometry(
        &mut self,
        pad: &ComponentPadSource,
        pose: &PlacedPackage,
    ) -> Result<PlacedProcessGeometry, EngineError> {
        if let Some(snapshot) = pad
            .source_binding
            .as_ref()
            .and_then(|b| b.process_snapshot.as_ref())
        {
            return snapshot.project(pad, pose);
        }
        let (binding, mut footprint, mut stack) =
            reviewed::checked_inputs(self.model, self.board, pad, pose)?;
        let retained =
            reviewed::retained_source(self.model, binding, &stack, self.references.as_mut())?;
        let frozen = &binding.frozen_geometry;
        let mut span = &frozen.layer_span;
        let mut faces = frozen.process_faces;
        if let Some(source) = &retained {
            stack["mask_geometry"] = serde_json::to_value(source.mask_geometry)?;
            span = &source.layer_span;
            faces = Some(source.process_faces);
        }
        if footprint.get("process_basis").is_none()
            && let Some(basis) = &self.basis
        {
            footprint["process_basis"] = serde_json::to_value(ProcessBasisSelector::Inline {
                basis: basis.clone(),
            })?;
        }
        let profile = profile_for_footprint(self.model, &footprint)?;
        let effective = resolve_padstack_process(&stack, &footprint, pinned(&profile))?;
        project_geometry(
            pad,
            pose,
            &self.stackup,
            &self.capability,
            &effective,
            span,
            faces,
        )
    }

    /// Augment only the editor's scene. Foreign or unverifiable rows do not
    /// prevent rendering other pads or invalidate an already frozen opening.
    pub fn append_missing(
        &mut self,
        processes: &mut BTreeMap<Uuid, PlacedProcessGeometry>,
        projection: &super::super::ComponentPadProjection,
    ) {
        let Some(groups) = self.board["component_pads"].as_object() else {
            return;
        };
        for (id, rows) in groups {
            let Some(pose) = self.board["packages"]
                .get(id)
                .and_then(|v| serde_json::from_value(v.clone()).ok())
            else {
                continue;
            };
            for raw in rows.as_array().into_iter().flatten() {
                let Ok(pad) = serde_json::from_value::<ComponentPadSource>(raw.clone()) else {
                    continue;
                };
                if processes.contains_key(&pad.uuid)
                    || !projection.query_pads.contains_key(&pad.uuid)
                {
                    continue;
                }
                if let Ok(geometry) = self.geometry(&pad, &pose) {
                    processes.insert(pad.uuid, geometry);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn board_display_uses_explicit_zero_and_signed_board_setup() {
        let mut setup = serde_json::json!({"pad_to_mask_clearance_nm":0,"pad_to_paste_clearance_nm":-25000,"pad_to_paste_ratio_ppm":-10000});
        let basis = board_basis(&setup).unwrap();
        assert_eq!(basis.mask, PadstackMaskPolicy::ExpansionNm(0));
        assert_eq!(basis.paste, PadstackPastePolicy::ExpansionNm(-25000));
        assert_eq!(basis.paste_ratio_ppm, -10000);
        setup
            .as_object_mut()
            .unwrap()
            .remove("pad_to_mask_clearance_nm");
        assert!(board_basis(&setup).is_none());
    }
}
