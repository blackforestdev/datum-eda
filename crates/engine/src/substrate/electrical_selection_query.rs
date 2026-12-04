//! Immutable public selection queries. Members come from canonical engine owners,
//! never pane visibility, display names, hit primitives or a context envelope.
#[path = "electrical_selection_query/authored_sources.rs"]
mod authored_sources;
#[path = "electrical_selection_query/bus_run.rs"]
mod bus_run;
#[path = "electrical_selection_query/component_relations.rs"]
mod component_relations;
#[path = "electrical_selection_query/origin_binding.rs"]
mod origin_binding;
#[path = "electrical_selection_query/related_parents.rs"]
mod related_parents;
#[path = "electrical_selection_query/source_frame.rs"]
mod source_frame;
use super::*;
use crate::substrate::{
    DesignModel, ElectricalIdentity, ElectricalOccurrence, ModelRevision, NetCorrespondenceStatus,
    SourceShardKind,
};
pub use authored_sources::{AuthoredSelectionSource, SelectionSourceDomain};
pub use bus_run::{BusRunMembership, CrossBusContact};
pub use component_relations::{
    ComponentCounterpartStatus, ComponentSelectionBinding, ComponentSelectionContext,
    ComponentSelectionRelation,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ElectricalQueryFailure {
    Physical(crate::connectivity::PhysicalQueryFailure),
    StaleRevision,
    AbsentIdentity {
        id: Uuid,
    },
    UnavailableBasis {
        sources: Vec<Uuid>,
        reason: String,
    },
    UnavailableBinding {
        id: Uuid,
        status: NetCorrespondenceStatus,
    },
    InvalidOccurrence {
        origin: ElectricalOccurrence,
    },
    UnavailableGeometry {
        origin: ElectricalOccurrence,
        reason: String,
    },
    UnavailableAssignment {
        origin: ElectricalOccurrence,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectionSourceBasis {
    pub shard_id: Uuid,
    pub content_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElectricalMembership {
    pub project_id: Uuid,
    pub revision: ModelRevision,
    pub source_basis: Vec<SelectionSourceBasis>,
    pub subject_id: Uuid,
    pub owned: BTreeSet<ElectricalOccurrence>,
    pub related: BTreeSet<ElectricalOccurrence>,
    pub related_subjects: BTreeSet<Uuid>,
}

/// A captured immutable model and source values: subsequent disk writes cannot
/// mix geometry/bindings in an existing query result. Capture itself writes nothing.
pub struct ElectricalSelectionSnapshot {
    model: Arc<DesignModel>,
    basis: super::super::electrical_basis::ElectricalBasis<'static>,
    logical: BTreeMap<Uuid, BTreeSet<ElectricalOccurrence>>,
    physical: Vec<BTreeSet<ElectricalOccurrence>>,
    schematic: Option<crate::schematic::Schematic>,
    representations: BTreeSet<ElectricalOccurrence>,
    values: BTreeMap<Uuid, serde_json::Value>,
    source_basis: Vec<SelectionSourceBasis>,
    pending_frame: Option<Arc<crate::substrate::journal_source_frame::VerifiedPendingSourceFrame>>,
}

impl ElectricalSelectionSnapshot {
    pub fn capture(model: &DesignModel) -> Result<Self, ElectricalQueryFailure> {
        Self::capture_shared(Arc::new(model.clone()))
    }

    /// Share immutable model authority while freshly validating and capturing
    /// every source. This never reuses source values from an earlier capture.
    pub fn capture_shared(model: Arc<DesignModel>) -> Result<Self, ElectricalQueryFailure> {
        Self::capture_with(model, |model, shard| {
            super::super::journal::capture_shard_value(model, shard)
        })
    }

    pub(in crate::substrate) fn capture_working(
        root: &std::path::Path,
        model: Arc<DesignModel>,
        limits: crate::substrate::library_asset_resolver::LibraryAssetLimits,
    ) -> Result<Self, ElectricalQueryFailure> {
        let mut remaining = limits.total_bytes;
        let mut count = 0;
        let sources = Self::capture_with(model, |model, shard| {
            count += 1;
            if count > limits.files {
                return Err(EngineError::Validation(
                    "Working source inventory exceeds library policy".into(),
                ));
            }
            let (value, size) = model.capture_source_shard_value_bounded(
                root,
                shard.shard_id,
                remaining.min(limits.metadata_bytes.max(limits.blob_bytes)),
            )?;
            remaining -= size;
            Ok(value)
        })?;
        source_frame::validate_basis(&sources)?;
        Ok(sources)
    }

    fn capture_with(
        model: Arc<DesignModel>,
        mut read: impl FnMut(
            &DesignModel,
            &crate::substrate::SourceShardRef,
        ) -> Result<serde_json::Value, EngineError>,
    ) -> Result<Self, ElectricalQueryFailure> {
        let mut values = BTreeMap::new();
        let mut source_basis = vec![];
        for shard in &model.source_shards {
            if !source_frame::needed(&shard.kind) {
                continue;
            }
            let value =
                read(&model, shard).map_err(|e| ElectricalQueryFailure::UnavailableBasis {
                    sources: vec![shard.shard_id],
                    reason: e.to_string(),
                })?;
            values.insert(shard.shard_id, value);
            source_basis.push(SelectionSourceBasis {
                shard_id: shard.shard_id,
                content_hash: shard.content_hash.clone(),
            });
        }
        source_frame::evaluate(model, values, source_basis, None)
    }

    pub(in crate::substrate) fn capture_pending(
        frame: Arc<crate::substrate::journal_source_frame::VerifiedPendingSourceFrame>,
    ) -> Result<Self, ElectricalQueryFailure> {
        source_frame::pending(frame)
    }
    pub(in crate::substrate) fn validate_pending_electrical(
        &self,
    ) -> Result<(), ElectricalQueryFailure> {
        source_frame::validate(self)
    }

    pub(in crate::substrate) fn required_pending_sources(model: &DesignModel) -> BTreeSet<Uuid> {
        model
            .source_shards
            .iter()
            .filter(|s| source_frame::needed(&s.kind) || s.kind == SourceShardKind::ProjectManifest)
            .map(|s| s.shard_id)
            .collect()
    }
    pub(in crate::substrate) fn pinned_library_definition(
        &self,
        expected: &ModelRevision,
        id: Uuid,
        kind: &str,
        revision: crate::substrate::ObjectRevision,
    ) -> Result<serde_json::Value, ElectricalQueryFailure> {
        self.require_revision(expected)?;
        source_frame::pinned(self, id, kind, revision)
    }

    /// Borrow the already captured source projection at this exact revision.
    /// BoardRoot includes the engine-qualified placed-Pad projection. Consumers
    /// must not reread disk or apply that projection a second time.
    pub fn source_shard_value(
        &self,
        expected: &ModelRevision,
        shard: Uuid,
    ) -> Result<&serde_json::Value, ElectricalQueryFailure> {
        self.require_revision(expected)?;
        self.values
            .get(&shard)
            .or_else(|| self.basis.shard_value(shard))
            .ok_or_else(|| ElectricalQueryFailure::UnavailableBasis {
                sources: vec![shard],
                reason: "source is absent from captured selection basis".into(),
            })
    }

    /// Existing legacy airwire display estimate, not nominal connectivity or DRC
    /// authority. Reads the captured qualified Pad/Net projection.
    pub fn unrouted_display(
        &self,
        expected: &ModelRevision,
    ) -> Result<Vec<crate::board::Airwire>, ElectricalQueryFailure> {
        self.require_revision(expected)?;
        let source = self.board_source()?;
        let shard = self.model.objects[&source.uuid].source_shard_id;
        let mut value = self.source_shard_value(expected, shard)?.clone();
        // Native rules live in a separate shard and do not participate in the
        // legacy display calculation. This transient Board never enters commit.
        value["rules"] = serde_json::json!([]);
        let mut board: crate::board::Board = serde_json::from_value(value).map_err(|error| {
            ElectricalQueryFailure::UnavailableBasis {
                sources: vec![shard],
                reason: error.to_string(),
            }
        })?;
        let zones = board.zones.values().cloned().collect::<Vec<_>>();
        let (projected, blocked) =
            crate::substrate::zone_fill_copper_projection_zones(&zones, &self.model.zone_fills);
        if !blocked.is_empty() {
            return Err(ElectricalQueryFailure::UnavailableBasis {
                sources: vec![shard],
                reason: format!(
                    "Zone copper is unavailable for the unrouted estimate: {blocked:?}"
                ),
            });
        }
        board.zones = projected
            .into_iter()
            .map(|zone| (zone.uuid, zone))
            .collect();
        Ok(board.unrouted())
    }

    pub fn board_run(
        &self,
        expected: &ModelRevision,
        origin: &ElectricalOccurrence,
        hit: Option<crate::ir::geometry::Point>,
    ) -> Result<crate::connectivity::BoardRunMembership, ElectricalQueryFailure> {
        self.require_revision(expected)?;
        self.basis.occurrence(&self.model, origin).map_err(|_| {
            ElectricalQueryFailure::InvalidOccurrence {
                origin: origin.clone(),
            }
        })?;
        let source = self.board_source()?;
        crate::connectivity::board_run(&source, &self.model, origin, hit, &self.source_basis)
            .map_err(ElectricalQueryFailure::Physical)
    }

    pub fn zone_region_successor(
        &self,
        expected: &ModelRevision,
        previous: &Self,
        qualifier: &crate::connectivity::ZoneRegionQualifier,
    ) -> Result<crate::connectivity::ZoneRegionSuccessor, ElectricalQueryFailure> {
        self.require_revision(expected)?;
        crate::connectivity::board_physical_successor(
            &previous.board_source()?,
            &previous.model,
            &previous.source_basis,
            &self.board_source()?,
            &self.model,
            &self.source_basis,
            qualifier,
        )
        .map_err(ElectricalQueryFailure::Physical)
    }

    pub(crate) fn board_source(
        &self,
    ) -> Result<crate::connectivity::BoardCopperSource, ElectricalQueryFailure> {
        let roots: Vec<_> = self
            .model
            .source_shards
            .iter()
            .filter(|s| s.kind == SourceShardKind::BoardRoot)
            .collect();
        if roots.len() != 1 {
            return Err(ElectricalQueryFailure::UnavailableBasis {
                sources: roots.iter().map(|r| r.shard_id).collect(),
                reason: "board root is not unique".into(),
            });
        }
        let value = self.source_shard_value(self.revision(), roots[0].shard_id)?;
        if let Some(missing) = value
            .get("component_pad_unavailable")
            .and_then(serde_json::Value::as_object)
            .filter(|m| !m.is_empty())
        {
            return Err(ElectricalQueryFailure::UnavailableBasis {
                sources: vec![roots[0].shard_id],
                reason: format!(
                    "complete physical source has unavailable placed Pad geometry: {missing:?}"
                ),
            });
        }
        let mut source: crate::connectivity::BoardCopperSource =
            serde_json::from_value(value.clone()).map_err(|e| {
                ElectricalQueryFailure::UnavailableBasis {
                    sources: vec![roots[0].shard_id],
                    reason: e.to_string(),
                }
            })?;
        source.footprint_copper = crate::connectivity::FootprintConductors::capture(&value)
            .map_err(|e| ElectricalQueryFailure::UnavailableBasis {
                sources: vec![roots[0].shard_id],
                reason: e.to_string(),
            })?;
        source.query_pads = self
            .basis
            .query_pads(roots[0].shard_id)
            .cloned()
            .unwrap_or_default();
        if !self.model.objects.get(&source.uuid).is_some_and(|o| {
            o.domain == "board" && o.kind == "$" && o.source_shard_id == roots[0].shard_id
        }) {
            return Err(ElectricalQueryFailure::UnavailableBasis {
                sources: vec![roots[0].shard_id],
                reason: "board root identity does not match the captured model".into(),
            });
        }
        Ok(source)
    }

    pub(crate) fn board_net_components(
        &self,
        source: &crate::connectivity::BoardCopperSource,
        net: Uuid,
    ) -> Result<crate::connectivity::BoardNetComponents, ElectricalQueryFailure> {
        crate::connectivity::board_net_components(source, &self.model, net)
            .map_err(ElectricalQueryFailure::Physical)
    }

    pub(crate) fn current_zone_fill(&self, id: Uuid) -> Option<&crate::substrate::ZoneFill> {
        self.model.current_zone_fill(id)
    }

    pub fn revision(&self) -> &ModelRevision {
        &self.model.model_revision
    }

    pub fn net_ids(&self) -> BTreeSet<Uuid> {
        self.model
            .electrical_identities
            .values()
            .filter_map(|r| {
                matches!(r.identity, ElectricalIdentity::Net { retired: false, .. }).then_some(r.id)
            })
            .collect()
    }

    pub fn bus_ids(&self) -> BTreeSet<Uuid> {
        self.model
            .electrical_identities
            .values()
            .filter_map(|r| {
                matches!(r.identity, ElectricalIdentity::Bus { retired: false, .. }).then_some(r.id)
            })
            .collect()
    }

    fn require_revision(&self, expected: &ModelRevision) -> Result<(), ElectricalQueryFailure> {
        if expected != self.revision() {
            Err(ElectricalQueryFailure::StaleRevision)
        } else {
            Ok(())
        }
    }

    fn result(&self, id: Uuid, owned: BTreeSet<ElectricalOccurrence>) -> ElectricalMembership {
        ElectricalMembership {
            project_id: self.model.project.project_id,
            revision: self.revision().clone(),
            source_basis: self.source_basis.clone(),
            subject_id: id,
            owned,
            related: BTreeSet::new(),
            related_subjects: BTreeSet::new(),
        }
    }

    pub fn global_net(
        &self,
        expected: &ModelRevision,
        id: Uuid,
    ) -> Result<ElectricalMembership, ElectricalQueryFailure> {
        self.require_revision(expected)?;
        let record = self
            .model
            .electrical_identities
            .get(&id)
            .filter(|r| matches!(r.identity, ElectricalIdentity::Net { retired: false, .. }))
            .ok_or(ElectricalQueryFailure::AbsentIdentity { id })?;
        let status = super::super::electrical_identity_validation::correspondence_with_basis(
            &self.model,
            id,
            Some(&self.basis),
            Some(&self.logical),
        );
        if status != NetCorrespondenceStatus::Complete {
            return Err(ElectricalQueryFailure::UnavailableBinding { id, status });
        }
        let mut members = self.logical.get(&id).cloned().unwrap_or_default();
        let mut found_board = false;
        let mut schematic_only = false;
        for relation in self.model.electrical_identities.values() {
            if let ElectricalIdentity::NetRelationship {
                logical_net,
                board_net,
                intent,
                ..
            } = &relation.identity
            {
                if *logical_net != id {
                    continue;
                }
                schematic_only |= *intent == super::super::NetRelationshipIntent::SchematicOnly;
                if let Some(board) = board_net {
                    found_board = true;
                    members.extend(self.board_net_members(board.object_id)?);
                }
            }
        }
        if let ElectricalIdentity::Net { anchor, .. } = &record.identity {
            self.basis.occurrence(&self.model, anchor).map_err(|_| {
                ElectricalQueryFailure::InvalidOccurrence {
                    origin: anchor.clone(),
                }
            })?;
            if !super::super::electrical_transaction::schematic_class(&anchor.class) && !found_board
            {
                return Err(ElectricalQueryFailure::UnavailableBinding {
                    id,
                    status: NetCorrespondenceStatus::Unverified,
                });
            }
        }
        if !found_board && !schematic_only {
            return Err(ElectricalQueryFailure::UnavailableBinding {
                id,
                status: NetCorrespondenceStatus::Unverified,
            });
        }
        Ok(self.result(id, members))
    }

    fn board_net_members(
        &self,
        net: Uuid,
    ) -> Result<BTreeSet<ElectricalOccurrence>, ElectricalQueryFailure> {
        let mut members = BTreeSet::new();
        let boards: Vec<_> = self
            .model
            .source_shards
            .iter()
            .filter(|s| s.kind == SourceShardKind::BoardRoot)
            .collect();
        if boards.len() != 1 {
            return Err(ElectricalQueryFailure::UnavailableBasis {
                sources: boards.iter().map(|s| s.shard_id).collect(),
                reason: "board root is not unique".into(),
            });
        }
        let value = self.source_shard_value(self.revision(), boards[0].shard_id)?;
        if value
            .get("nets")
            .and_then(|v| v.get(net.to_string()))
            .is_none()
        {
            return Err(ElectricalQueryFailure::UnavailableBinding {
                id: net,
                status: NetCorrespondenceStatus::Unverified,
            });
        }
        for class in ["tracks", "vias", "pads", "zones"] {
            let objects = value
                .get(class)
                .and_then(serde_json::Value::as_object)
                .ok_or_else(|| ElectricalQueryFailure::UnavailableBasis {
                    sources: vec![boards[0].shard_id],
                    reason: format!("missing {class} source map"),
                })?;
            for (key, object) in objects {
                if object.get("net").and_then(serde_json::Value::as_str)
                    != Some(net.to_string().as_str())
                {
                    continue;
                }
                let source_id =
                    Uuid::parse_str(key).map_err(|_| ElectricalQueryFailure::UnavailableBasis {
                        sources: vec![boards[0].shard_id],
                        reason: "malformed source UUID".into(),
                    })?;
                let origin = ElectricalOccurrence {
                    class: class.into(),
                    source_id,
                    instance_path: vec![],
                };
                self.basis.occurrence(&self.model, &origin).map_err(|_| {
                    ElectricalQueryFailure::InvalidOccurrence {
                        origin: origin.clone(),
                    }
                })?;
                members.insert(origin);
            }
        }
        for pad in self
            .basis
            .query_pads(boards[0].shard_id)
            .into_iter()
            .flat_map(|m| m.values())
        {
            if pad.terminal().net == Some(net) {
                let origin = ElectricalOccurrence {
                    class: "pads".into(),
                    source_id: pad.terminal().uuid,
                    instance_path: vec![],
                };
                self.basis.occurrence(&self.model, &origin).map_err(|_| {
                    ElectricalQueryFailure::InvalidOccurrence {
                        origin: origin.clone(),
                    }
                })?;
                members.insert(origin);
            }
        }
        Ok(members)
    }

    /// Local physical membership is deliberately independent of name/interface
    /// unions. The returned identity is the existing logical Net, never a graph ID.
    pub fn schematic_run(
        &self,
        expected: &ModelRevision,
        origin: &ElectricalOccurrence,
    ) -> Result<ElectricalMembership, ElectricalQueryFailure> {
        self.require_revision(expected)?;
        self.basis.occurrence(&self.model, origin).map_err(|_| {
            ElectricalQueryFailure::InvalidOccurrence {
                origin: origin.clone(),
            }
        })?;
        let physical = self
            .physical
            .iter()
            .find(|g| g.contains(origin))
            .ok_or_else(|| ElectricalQueryFailure::UnavailableAssignment {
                origin: origin.clone(),
            })?;
        let owners: Vec<_> = self
            .logical
            .iter()
            .filter(|(_, g)| g.contains(origin))
            .collect();
        if owners.len() != 1 {
            return Err(ElectricalQueryFailure::UnavailableAssignment {
                origin: origin.clone(),
            });
        }
        let (id, net) = owners[0];
        if !physical.is_subset(net) {
            return Err(ElectricalQueryFailure::UnavailableAssignment {
                origin: origin.clone(),
            });
        }
        Ok(self.result(*id, physical.clone()))
    }

    pub fn bus(
        &self,
        expected: &ModelRevision,
        id: Uuid,
    ) -> Result<ElectricalMembership, ElectricalQueryFailure> {
        self.require_revision(expected)?;
        let record = self
            .model
            .electrical_identities
            .get(&id)
            .ok_or(ElectricalQueryFailure::AbsentIdentity { id })?;
        let ElectricalIdentity::Bus {
            scalar_nets,
            retired: false,
            ..
        } = &record.identity
        else {
            return Err(ElectricalQueryFailure::AbsentIdentity { id });
        };
        let owned = self.bus_representations(id)?;
        let mut result = self.result(id, owned);
        for net in scalar_nets {
            let members = self.logical.get(net).ok_or({
                ElectricalQueryFailure::UnavailableBinding {
                    id: *net,
                    status: NetCorrespondenceStatus::Unverified,
                }
            })?;
            result.related.extend(members.clone());
            result.related_subjects.insert(*net);
        }
        for relation in self.model.electrical_identities.values() {
            if let ElectricalIdentity::BusInterface {
                left_bus,
                right_bus,
                ..
            } = &relation.identity
            {
                if *left_bus == id && *right_bus != id {
                    result.related_subjects.insert(*right_bus);
                    result.related.extend(self.bus_representations(*right_bus)?);
                }
                if *right_bus == id && *left_bus != id {
                    result.related_subjects.insert(*left_bus);
                    result.related.extend(self.bus_representations(*left_bus)?);
                }
            }
        }
        Ok(result)
    }
    fn bus_representations(
        &self,
        id: Uuid,
    ) -> Result<BTreeSet<ElectricalOccurrence>, ElectricalQueryFailure> {
        let Some(ElectricalIdentity::Bus {
            representations,
            retired: false,
            ..
        }) = self
            .model
            .electrical_identities
            .get(&id)
            .map(|r| &r.identity)
        else {
            return Err(ElectricalQueryFailure::AbsentIdentity { id });
        };
        for origin in representations {
            if !self.representations.contains(origin)
                || self.basis.occurrence(&self.model, origin).is_err()
            {
                return Err(ElectricalQueryFailure::InvalidOccurrence {
                    origin: origin.clone(),
                });
            }
        }
        self.bus_owned_entries(id, representations.clone())
    }
}
