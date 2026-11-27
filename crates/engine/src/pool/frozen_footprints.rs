//! Read historical board placements through their typed courtyard projection.
//! Only changed legacy fields survive the initial read. The sealed source is
//! always the authority for identity and all other footprint properties.
use super::Footprint;
use crate::{
    error::EngineError,
    library_assets::CourtyardUpgrade,
    substrate::{DesignModel, SourceShardKind},
};
use serde_json::Value;
use std::{
    collections::{BTreeMap, btree_map::Entry},
    sync::Arc,
};

#[derive(Debug, Default, Clone)]
pub(crate) struct LoadedCourtyards(Option<Arc<BTreeMap<String, CourtyardUpgrade>>>);

pub struct FrozenFootprints<'a> {
    board: &'a Value,
    loaded: Option<&'a BTreeMap<String, CourtyardUpgrade>>,
    converted: BTreeMap<String, CourtyardUpgrade>,
}

impl<'a> FrozenFootprints<'a> {
    pub fn new(board: &'a Value) -> Self {
        Self {
            board,
            loaded: None,
            converted: BTreeMap::new(),
        }
    }

    pub fn for_model(model: &'a DesignModel, board: &'a Value) -> Self {
        let loaded = model
            .source_shards
            .iter()
            .find(|s| s.kind == SourceShardKind::BoardRoot)
            .and_then(|s| s.loaded_courtyards.0.as_deref());
        Self {
            loaded,
            ..Self::new(board)
        }
    }

    pub(crate) fn into_loaded(self) -> LoadedCourtyards {
        LoadedCourtyards((!self.converted.is_empty()).then(|| Arc::new(self.converted)))
    }

    pub(crate) fn board(&self) -> &'a Value {
        self.board
    }

    pub(crate) fn get(&mut self, owner: &str) -> Result<Option<Footprint>, EngineError> {
        let row = |key: &str| -> Result<Option<&Value>, EngineError> {
            match self.board.get(key) {
                Some(value) => Ok(value
                    .as_object()
                    .ok_or_else(|| EngineError::Validation(format!("invalid {key} map")))?
                    .get(owner)),
                None => Ok(None),
            }
        };
        let projection = row("component_courtyard_projections")?;
        let Some(raw) = row("component_footprint_sources")? else {
            return Ok(None);
        };
        if projection.is_some() || !super::courtyard::legacy::needs_upgrade(raw) {
            return Footprint::from_frozen_source(raw, projection).map(Some);
        }
        // Recheck the actual materialized bytes: replay or undo may have changed
        // an owner since the on-disk shard was first read.
        let digest = crate::substrate::component_pad_source::hash_value(raw)?;
        let upgrade = if let Some(found) = self.loaded.and_then(|map| map.get(&digest)) {
            found
        } else {
            match self.converted.entry(digest) {
                Entry::Occupied(entry) => entry.into_mut(),
                Entry::Vacant(entry) => {
                    entry.insert(CourtyardUpgrade::for_placement(raw)?.ok_or_else(|| {
                        EngineError::Validation("missing historical courtyard conversion".into())
                    })?)
                }
            }
        };
        Footprint::from_upgraded_source(raw, upgrade).map(Some)
    }
    pub(crate) fn required(&mut self, owner: &str) -> Result<Footprint, EngineError> {
        self.get(owner)?
            .ok_or_else(|| EngineError::Validation(format!("missing footprint source for {owner}")))
    }
}
