//! Exact imported footprint text evidence for historical board projections.
use super::{LibraryAssetLimits, read_charge, refusal, release, server_policy};
use crate::{
    error::EngineError,
    library_assets::{
        AssetKind, AssetProvenance, AssetRevision, AssetRevisionRef, OriginKind, decode_metadata,
        lock::ProjectLibraryLock,
    },
    pool::{Footprint, Primitive},
    substrate::{
        DesignModel, Operation, SourceShardKind,
        component_pad_source::{PinnedPadLibrarySource, hash_value},
    },
};
use std::{
    collections::{BTreeMap, btree_map::Entry},
    path::Path,
};
use uuid::Uuid;

#[path = "placement_process_source.rs"]
mod process;
use crate::import::kicad_footprint_library::ConvertedFootprint;
use crate::library_assets::AssetDigest;
pub(crate) use process::RetainedPadProcess;

struct Source {
    hash: String,
    native: Footprint,
    converted: ConvertedFootprint,
    digest: AssetDigest,
    raw: serde_json::Value,
}

pub(crate) struct References<'a> {
    root: &'a Path,
    limits: LibraryAssetLimits,
    used: usize,
    files: usize,
    process: BTreeMap<AssetRevisionRef, process::FootprintEvidence>,
    locks: BTreeMap<Uuid, Option<ProjectLibraryLock>>,
    footprints: BTreeMap<AssetRevisionRef, Option<(String, Vec<Primitive>)>>,
}

impl<'a> References<'a> {
    pub(crate) fn new(model: &'a DesignModel) -> Result<Self, EngineError> {
        let root = model
            .source_shards
            .iter()
            .find(|s| s.kind == SourceShardKind::ProjectManifest)
            .and_then(|s| s.path.parent())
            .ok_or_else(|| refusal("missing project manifest for footprint text"))?;
        Ok(Self {
            root,
            limits: server_policy()?,
            used: 0,
            files: 0,
            process: BTreeMap::new(),
            locks: BTreeMap::new(),
            footprints: BTreeMap::new(),
        })
    }

    pub(crate) fn texts(
        &mut self,
        model: &DesignModel,
        pin: &PinnedPadLibrarySource,
    ) -> &[Primitive] {
        let Some((id, payload)) = self.locked_source(model, pin) else {
            return &[];
        };
        if !self.footprints.contains_key(&id) {
            if self.files >= self.limits.files || self.used >= self.limits.total_bytes {
                return &[];
            }
            let source = self.load(&id, &payload).ok().flatten().map(|s| {
                (
                    s.hash,
                    bound_reference_texts(&s.native, &s.converted.footprint),
                )
            });
            self.footprints.insert(id.clone(), source);
        }
        self.footprints[&id]
            .as_ref()
            .filter(|(hash, _)| hash == &pin.owner_value_hash)
            .map_or(&[], |(_, items)| items.as_slice())
    }

    fn locked_source(
        &mut self,
        model: &DesignModel,
        pin: &PinnedPadLibrarySource,
    ) -> Option<(AssetRevisionRef, AssetDigest)> {
        if pin.object_id != pin.owner_id || pin.record_hash != pin.owner_value_hash {
            return None;
        }
        let Some(tip) = model
            .journal
            .iter()
            .position(|t| Some(t.transaction_id) == pin.journal_tip)
        else {
            return None;
        };
        let Some((transaction, op)) = model.journal[..=tip].iter().rev().find_map(|tx| {
            tx.operations.iter().find_map(|op| match op {
                Operation::LibraryAssets { operation } => Some((tx.transaction_id, operation)),
                _ => None,
            })
        }) else {
            return None;
        };
        let lock = match self.locks.entry(transaction) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => entry.insert(
                op.state()
                    .and_then(|s| s.decode(self.limits.metadata_bytes))
                    .ok()
                    .map(|(lock, _)| lock),
            ),
        };
        let Some(lock) = lock.as_ref() else {
            return None;
        };
        let Some(entry) = lock
            .assets
            .iter()
            .find(|a| a.local_object_id == pin.object_id && a.source_path == pin.relative_path)
        else {
            return None;
        };
        Some((entry.asset.clone(), entry.payload_ref.clone()))
    }

    fn read(&mut self, path: String, limit: usize) -> Result<Vec<u8>, EngineError> {
        if self.files >= self.limits.files {
            return Err(refusal("footprint text evidence exceeds file limit"));
        }
        self.files += 1;
        let remaining = self.limits.total_bytes.saturating_sub(self.used);
        let bytes = read_charge(
            self.root,
            &path,
            &BTreeMap::new(),
            limit,
            &mut self.used,
            self.limits.total_bytes,
        );
        if bytes.is_err() && remaining < limit {
            self.used = self.limits.total_bytes;
        }
        bytes
    }

    fn load(
        &mut self,
        id: &AssetRevisionRef,
        payload: &crate::library_assets::AssetDigest,
    ) -> Result<Option<Source>, EngineError> {
        let meta = self.limits.metadata_bytes;
        let revision: AssetRevision = decode_metadata(
            &self.read(release::record_path("library/", &id.revision_id), meta)?,
            meta,
        )?;
        if revision.reference()? != *id
            || revision.kind != AssetKind::Footprint
            || &revision.payload_ref != payload
        {
            return Err(refusal(
                "footprint text revision differs from its exact lock",
            ));
        }
        let provenance: AssetProvenance = decode_metadata(
            &self.read(
                release::record_path("library/", &revision.provenance_ref),
                meta,
            )?,
            meta,
        )?;
        if provenance.fingerprint()? != revision.provenance_ref {
            return Err(refusal("footprint text provenance differs from revision"));
        }
        let [source] = provenance.sources.as_slice() else {
            return Ok(None);
        };
        let (Some(locator), Some(digest)) = (&source.locator, &source.retained_blob) else {
            return Ok(None);
        };
        if provenance.origin_kind != OriginKind::Migration
            || !revision.parents.is_empty()
            || !locator.ends_with(".kicad_mod")
        {
            return Ok(None);
        }
        let native = self.read(
            release::payload_path("library/", payload),
            self.limits.blob_bytes,
        )?;
        payload.verify_blob(&native)?;
        let raw: serde_json::Value = serde_json::from_slice(&native)?;
        let hash = hash_value(&raw)?;
        let native = Footprint::from_persisted(raw.clone())?;
        let bytes = self.read(
            release::payload_path("library/", digest),
            self.limits.blob_bytes,
        )?;
        digest.verify_blob(&bytes)?;
        let Ok(text) = String::from_utf8(bytes) else {
            return Ok(None);
        };
        let Ok(converted) =
            crate::import::kicad_footprint_library::convert_retained(Path::new(locator), text)
        else {
            return Ok(None);
        };
        if native.uuid != id.asset_id
            || converted.footprint.uuid != id.asset_id
            || converted.source_hash != digest.as_str()
        {
            return Ok(None);
        }
        Ok(Some(Source {
            hash,
            native,
            converted,
            raw,
            digest: digest.clone(),
        }))
    }
}

fn bound_reference_texts(native: &Footprint, original_footprint: &Footprint) -> Vec<Primitive> {
    let mut evidence = Vec::new();
    for original in original_footprint.silkscreen_primitives() {
        let Primitive::Text {
            text,
            position,
            rotation,
            options,
        } = original
        else {
            continue;
        };
        let same = |p: &&Primitive| matches!(p, Primitive::Text{text:t,position:pos,rotation:r,..} if t==text && pos==position && r==rotation);
        let mut matching_native = native.silkscreen_primitives().filter(same);
        if text == "REF**"
            && options.placement_field
                == Some(crate::pool::footprint_annotation::PlacementTextField::Reference)
            && original_footprint
                .silkscreen_primitives()
                .filter(same)
                .count()
                == 1
            && matches!(matching_native.next(), Some(Primitive::Text {options,..}) if options.is_empty())
            && matching_native.next().is_none()
        {
            evidence.push(original.clone());
        }
    }
    evidence
}

#[cfg(test)]
#[path = "placement_text_tests.rs"]
mod tests;
