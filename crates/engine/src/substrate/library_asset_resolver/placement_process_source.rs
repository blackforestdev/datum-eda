//! Authenticate a historical land's missing process faces from its locked import.
use super::{References, Source, refusal};
use crate::{
    error::EngineError,
    library_assets::AssetDigest,
    pool::{Padstack, PadstackLayerSpan, PadstackMaskGeometry, PadstackProcessFaces},
    substrate::{
        DesignModel,
        component_pad_source::{PinnedPadLibrarySource, hash_value},
    },
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, btree_map::Entry};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RetainedPadProcess {
    pub source_digest: AssetDigest,
    pub process_faces: PadstackProcessFaces,
    pub layer_span: PadstackLayerSpan,
    pub mask_geometry: Option<PadstackMaskGeometry>,
}

struct Land {
    raw_hash: String,
    stack_id: Uuid,
    original_stack: Uuid,
}
pub(super) struct FootprintEvidence {
    hash: String,
    digest: AssetDigest,
    lands: BTreeMap<Uuid, Land>,
    stacks: BTreeMap<Uuid, Padstack>,
}
impl FootprintEvidence {
    fn from_source(source: Source) -> Result<Self, EngineError> {
        let stacks = source
            .converted
            .unique_padstack_definitions()?
            .into_iter()
            .map(|s| (s.uuid, s.clone()))
            .collect();
        let mut lands = BTreeMap::new();
        for (id, pad) in &source.native.pads {
            let Some(original) = source.converted.footprint.pads.get(id) else {
                continue;
            };
            // Content-addressed conversion can give the stack a new UUID. The
            // placed land itself must still agree in identity, geometry and pose.
            let mut rebound = original.clone();
            rebound.padstack = pad.padstack;
            if rebound != *pad {
                continue;
            }
            if let Some(raw) = source.raw["pads"].get(id.to_string()) {
                lands.insert(
                    *id,
                    Land {
                        raw_hash: hash_value(raw)?,
                        stack_id: pad.padstack,
                        original_stack: original.padstack,
                    },
                );
            }
        }
        Ok(Self {
            hash: source.hash,
            digest: source.digest,
            lands,
            stacks,
        })
    }
}

impl References<'_> {
    pub(crate) fn process_source(
        &mut self,
        model: &DesignModel,
        footprint: &PinnedPadLibrarySource,
        land: &PinnedPadLibrarySource,
        stack: &PinnedPadLibrarySource,
        raw_stack: &Value,
    ) -> Result<RetainedPadProcess, EngineError> {
        let missing = || {
            refusal(format!(
                "Pad {} has no matching retained source evidence for its process faces",
                land.object_id
            ))
        };
        if land.owner_id != footprint.object_id
            || land.owner_value_hash != footprint.owner_value_hash
            || land.relative_path != footprint.relative_path
            || stack.owner_id != stack.object_id
            || stack.owner_value_hash != stack.record_hash
            || stack.record_hash != hash_value(raw_stack)?
        {
            return Err(missing());
        }
        let (id, payload) = self.locked_source(model, footprint).ok_or_else(missing)?;
        if !self.process.contains_key(&id) {
            let evidence =
                FootprintEvidence::from_source(self.load(&id, &payload)?.ok_or_else(missing)?)?;
            if let Entry::Vacant(e) = self.process.entry(id.clone()) {
                e.insert(evidence);
            }
        }
        let evidence = &self.process[&id];
        let source = evidence.lands.get(&land.object_id).ok_or_else(missing)?;
        if evidence.hash != footprint.owner_value_hash
            || source.raw_hash != land.record_hash
            || source.stack_id != stack.object_id
        {
            return Err(missing());
        }
        let original = evidence
            .stacks
            .get(&source.original_stack)
            .ok_or_else(missing)?;
        let existing: Padstack = serde_json::from_value(raw_stack.clone())?;
        if existing.uuid != stack.object_id
            || existing.layer_span != PadstackLayerSpan::PadLayer
            || existing.process_faces.is_some()
        {
            return Err(missing());
        }
        let mut recovered = existing.clone();
        recovered.name = original.name.clone();
        recovered.uuid = original.uuid;
        recovered.layer_span = original.layer_span.clone();
        recovered.process_faces = original.process_faces;
        if recovered.mask_geometry.is_none() {
            recovered.mask_geometry = original.mask_geometry;
        }
        if recovered != *original {
            return Err(missing());
        }
        Ok(RetainedPadProcess {
            source_digest: evidence.digest.clone(),
            layer_span: original.layer_span.clone(),
            mask_geometry: original.mask_geometry,
            process_faces: original.process_faces.ok_or_else(missing)?,
        })
    }
}
