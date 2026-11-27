//! Physical face declarations, validated against sequence rather than numeric IDs.
use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::board::{Stackup, StackupLayerType};
use crate::error::EngineError;
use crate::ir::geometry::LayerId;

use super::{EffectivePadstackProcess, EffectiveProcessAperture, error};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProcessFace {
    pub copper_layer: LayerId,
    pub mask_layer: Option<LayerId>,
    pub paste_layer: Option<LayerId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProcessSourceCapability {
    pub version: u32,
    pub front: ProcessFace,
    pub back: ProcessFace,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProcessMembership {
    pub mask_layers: Vec<LayerId>,
    pub paste_layers: Vec<LayerId>,
}

impl ProcessSourceCapability {
    pub fn validate(&self, stackup: &Stackup) -> Result<(), EngineError> {
        if self.version != 1 {
            return Err(error(
                "unsupported BoardRoot process-source capability version",
            ));
        }
        let mut ids = BTreeSet::new();
        if stackup.layers.iter().any(|layer| !ids.insert(layer.id)) {
            return Err(error("ambiguous duplicate stackup layer IDs"));
        }
        let copper: Vec<_> = stackup
            .layers
            .iter()
            .filter(|layer| layer.layer_type == StackupLayerType::Copper)
            .map(|layer| layer.id)
            .collect();
        if copper.first() != Some(&self.front.copper_layer)
            || copper.last() != Some(&self.back.copper_layer)
        {
            return Err(error(
                "front/back copper must match physical stackup exterior sequence",
            ));
        }
        let mut processes = BTreeSet::new();
        for face in [&self.front, &self.back] {
            for (id, kind) in [
                (face.mask_layer, StackupLayerType::SolderMask),
                (face.paste_layer, StackupLayerType::Paste),
            ] {
                if let Some(id) = id {
                    if !processes.insert(id) {
                        return Err(error("ambiguous process layer face association"));
                    }
                    if !stackup
                        .layers
                        .iter()
                        .any(|layer| layer.id == id && layer.layer_type == kind)
                    {
                        return Err(error(
                            "process face association has missing or incorrectly typed layer",
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    /// Copper reach is already transformed by the canonical placed-Pad projection.
    /// In particular reflection and blind endpoints are not inferred here.
    pub fn membership(
        &self,
        stackup: &Stackup,
        reached_copper: &[LayerId],
        process: &EffectivePadstackProcess,
    ) -> Result<ProcessMembership, EngineError> {
        self.membership_for_span(
            stackup,
            reached_copper,
            process,
            &crate::pool::PadstackLayerSpan::PadLayer,
            None,
        )
    }

    pub fn membership_for_span(
        &self,
        stackup: &Stackup,
        reached_copper: &[LayerId],
        process: &EffectivePadstackProcess,
        span: &crate::pool::PadstackLayerSpan,
        restriction: Option<(crate::pool::PadstackProcessFaces, bool)>,
    ) -> Result<ProcessMembership, EngineError> {
        self.validate(stackup)?;
        if reached_copper.iter().any(|id| {
            !stackup
                .layers
                .iter()
                .any(|layer| layer.id == *id && layer.layer_type == StackupLayerType::Copper)
        }) {
            return Err(error(
                "process membership references unknown reached copper",
            ));
        }
        let mut result = ProcessMembership {
            mask_layers: Vec::new(),
            paste_layers: Vec::new(),
        };
        let single = self.front.copper_layer == self.back.copper_layer;
        if single
            && matches!(
                span,
                crate::pool::PadstackLayerSpan::BackSurface
                    | crate::pool::PadstackLayerSpan::FrontAndBack
            )
        {
            return Err(error("rear surface pad has no exterior rear copper"));
        }
        let faces = [&self.front, &self.back];
        let faces = if single && span.is_surface_relative() {
            &faces[..1]
        } else {
            &faces[..]
        };
        for (i, face) in faces.iter().enumerate() {
            let on_face = |side: Option<crate::pool::FootprintFace>, flipped: bool| {
                side.is_none_or(|s| ((s == crate::pool::FootprintFace::Back) ^ flipped) == (i == 1))
            };
            if !reached_copper.contains(&face.copper_layer) {
                continue;
            }
            if process.mask != EffectiveProcessAperture::Suppressed
                && restriction.is_none_or(|(faces, flipped)| on_face(faces.mask, flipped))
            {
                result.mask_layers.push(face.mask_layer.ok_or_else(|| {
                    error("enabled mask on reached face has no declared mask layer")
                })?);
            }
            if process.paste != EffectiveProcessAperture::Suppressed
                && restriction.is_none_or(|(faces, flipped)| on_face(faces.paste, flipped))
            {
                result.paste_layers.push(face.paste_layer.ok_or_else(|| {
                    error("enabled paste on reached face has no declared paste layer")
                })?);
            }
        }
        Ok(result)
    }
}
