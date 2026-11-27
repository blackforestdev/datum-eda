//! PM057 per-placement Pad materialization. Source IDs are persisted by the
//! existing package journal owner; queries never allocate or rematerialize.
use super::{DesignModel, EngineError, ModelRevision, ObjectRevision, RevisionedRef};
use crate::{
    board::PadShape,
    ir::geometry::Point,
    pool::{PadstackAperture, PadstackLayerSpan},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
pub(in crate::substrate) mod pending;
mod target;
pub(crate) use target::{
    PhysicalGeometryIntent, PhysicalPadContinuity, PhysicalPlacementIntent, PlannedPadSources,
};
mod pins;
pub mod process;
mod projection;
#[cfg(test)]
mod roundrect_tests;
mod validation;
pub(crate) use pins::hash_value;
pub(crate) use pins::incarnation as source_incarnation;
pub(crate) use pins::{capture_pad, capture_root, check_pin, continuity, source_value};
pub(crate) use projection::place_cardinal_point;
pub(in crate::substrate) use projection::projection_with_metadata_basis;
pub use projection::{ComponentPadProjection, component_pad_projection};
pub(crate) use projection::{
    project_value, projection_with_operations, projection_with_package_basis,
    projection_with_part_basis, validate_library_basis,
};
pub(crate) use validation::stored_materialization;
pub use validation::{component_materialization_preimage, validated_pour_keepouts};
pub(crate) use validation::{
    touches, touches_batch, validate_batch, validate_frozen_footprints, validate_native,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PinnedPadLibrarySource {
    pub object_id: Uuid,
    pub owner_id: Uuid,
    pub source_shard_id: Uuid,
    pub relative_path: String,
    pub object_revision: ObjectRevision,
    pub owner_value_hash: String,
    pub record_hash: String,
    pub incarnation: Option<Uuid>,
    pub journal_tip: Option<Uuid>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrozenPadGeometry {
    #[serde(default, skip_serializing_if = "crate::pool::pad_orientation::is_zero")]
    pub rotation: i32,
    #[serde(flatten)]
    pub bore: crate::pool::padstack_bore::BoreDefinition,
    pub name: String,
    pub position: Point,
    pub layer: i32,
    pub aperture: PadstackAperture,
    pub drill_nm: Option<i64>,
    pub layer_span: PadstackLayerSpan,
    pub plated: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pad_function: Option<crate::pool::PadFunction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask_geometry: Option<crate::pool::PadstackMaskGeometry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub routing_anchor_offset_nm: Option<crate::ir::geometry::Point>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process_faces: Option<crate::pool::PadstackProcessFaces>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone_connection: Option<crate::pool::PadZoneConnection>,
    #[serde(
        default,
        skip_serializing_if = "crate::pool::PadstackClearancePolicy::is_inherit"
    )]
    pub clearance: crate::pool::PadstackClearancePolicy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thermal_bridge_angle_microdegrees: Option<i32>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_footprint_features: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComponentPadSourceBinding {
    pub project_id: Uuid,
    pub board_id: Uuid,
    pub package_id: Uuid,
    pub materialized_against: ModelRevision,
    pub part: PinnedPadLibrarySource,
    pub package: PinnedPadLibrarySource,
    pub land_pattern: PinnedPadLibrarySource,
    pub library_pad: PinnedPadLibrarySource,
    pub padstack: PinnedPadLibrarySource,
    pub component_instance: Option<RevisionedRef>,
    pub pin_pad_map: Option<PinnedPadLibrarySource>,
    pub frozen_geometry: FrozenPadGeometry,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process_snapshot: Option<process::FrozenProcessSnapshot>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComponentPadSource {
    pub uuid: Uuid,
    pub name: String,
    pub position: Point,
    pub padstack: Uuid,
    pub layer: i32,
    #[serde(default)]
    pub drill_nm: Option<i64>,
    #[serde(default)]
    pub shape: Option<PadShape>,
    #[serde(default)]
    pub diameter_nm: i64,
    #[serde(default)]
    pub width_nm: i64,
    #[serde(default)]
    pub height_nm: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roundrect_rratio_ppm: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_binding: Option<ComponentPadSourceBinding>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComponentPadMaterializationStatus {
    Current,
    Stale,
    Unverified,
}
pub(crate) fn invalid(reason: impl Into<String>) -> EngineError {
    EngineError::Validation(format!("component Pad authority: {}", reason.into()))
}
impl FrozenPadGeometry {
    /// Library-local routing point for a pad whose physical land is displaced.
    pub fn explicit_routing_anchor(&self) -> Result<Option<Point>, EngineError> {
        self.routing_anchor_offset_nm
            .map(|offset| {
                if self.drill_nm.is_some() || !self.layer_span.is_surface_relative() {
                    return Err(invalid(
                        "a displaced surface routing anchor requires an undrilled exterior pad",
                    ));
                }
                let offset = crate::pool::pad_orientation::rotate_offset(offset, self.rotation)?;
                let overflow = || invalid("routing anchor coordinate overflow");
                Ok(Point::new(
                    self.position.x.checked_add(offset.x).ok_or_else(overflow)?,
                    self.position.y.checked_add(offset.y).ok_or_else(overflow)?,
                ))
            })
            .transpose()
    }
}
impl ComponentPadSource {
    pub fn validate_frozen(&self) -> Result<(), EngineError> {
        let b = self
            .source_binding
            .as_ref()
            .ok_or_else(|| invalid("explicit journaled adoption required"))?;
        let g = &b.frozen_geometry;
        g.bore.diameter(g.drill_nm)?;
        g.explicit_routing_anchor()?;
        if let Some(snapshot) = &b.process_snapshot {
            snapshot.validate(self)?;
        }
        if b.library_pad.owner_id != b.land_pattern.object_id
            || b.library_pad.relative_path != b.land_pattern.relative_path
            || b.library_pad.source_shard_id != b.land_pattern.source_shard_id
            || b.padstack.object_id != self.padstack
        {
            return Err(invalid(
                "foreign pinned land-pattern/Padstack correspondence",
            ));
        }
        let aperture = match self.shape {
            Some(PadShape::SourceRoundRect(ref corner)) => PadstackAperture::SourceRoundRect {
                width_nm: self.width_nm,
                height_nm: self.height_nm,
                corner: corner.clone(),
            },
            Some(PadShape::Polygon(ref land)) => PadstackAperture::Polygon(land.clone()),
            Some(PadShape::Circle) => PadstackAperture::Circle {
                diameter_nm: self.diameter_nm,
            },
            Some(PadShape::Rect) => PadstackAperture::Rect {
                width_nm: self.width_nm,
                height_nm: self.height_nm,
            },
            Some(PadShape::ChamferedRoundRect(ref chamfer)) => PadstackAperture::RoundRect {
                chamfer: chamfer.clone(),
                width_nm: self.width_nm,
                height_nm: self.height_nm,
                rratio_ppm: self.roundrect_rratio_ppm.ok_or_else(|| {
                    invalid("rounded frozen aperture requires explicit corner ratio")
                })?,
            },
            Some(PadShape::RoundRect) => PadstackAperture::RoundRect {
                chamfer: Default::default(),
                width_nm: self.width_nm,
                height_nm: self.height_nm,
                rratio_ppm: self.roundrect_rratio_ppm.ok_or_else(|| {
                    invalid("rounded frozen aperture requires explicit corner ratio")
                })?,
            },
            _ => return Err(invalid("unsupported frozen aperture")),
        };
        if self.uuid.is_nil()
            || self.uuid == b.library_pad.object_id
            || self.name != g.name
            || self.position != g.position
            || self.layer != g.layer
            || self.padstack != b.padstack.object_id
            || self.drill_nm != g.drill_nm
            || aperture != g.aperture
        {
            return Err(invalid("frozen materialization/source binding mismatch"));
        }
        match aperture {
            PadstackAperture::SourceRoundRect {
                width_nm,
                height_nm,
                ref corner,
            } if corner.validate(width_nm, height_nm).is_ok() => {}
            PadstackAperture::Polygon(ref land) if land.validate().is_ok() => {}
            PadstackAperture::Circle { diameter_nm } if diameter_nm > 0 => {}
            PadstackAperture::Rect {
                width_nm,
                height_nm,
            } if width_nm > 0 && height_nm > 0 => {}
            PadstackAperture::RoundRect {
                width_nm,
                height_nm,
                rratio_ppm,
                ..
            } if width_nm > 0 && height_nm > 0 && rratio_ppm <= 500_000 => {}
            _ => return Err(invalid("nonpositive frozen aperture")),
        }
        if !matches!(
            self.shape,
            Some(PadShape::RoundRect | PadShape::ChamferedRoundRect(_))
        ) && self.roundrect_rratio_ppm.is_some()
        {
            return Err(invalid(
                "corner ratio supplied for a nonrounded frozen aperture",
            ));
        }
        if self.drill_nm.is_some_and(|d| d < 0) {
            return Err(invalid("negative frozen drill"));
        }
        Ok(())
    }
    pub fn materialization_status(
        &self,
        model: &DesignModel,
        part: Uuid,
        package: Uuid,
    ) -> ComponentPadMaterializationStatus {
        self.materialization_status_with_part_basis(model, model, part, package)
    }
    fn materialization_status_with_part_basis(
        &self,
        model: &DesignModel,
        part_basis: &DesignModel,
        part: Uuid,
        package: Uuid,
    ) -> ComponentPadMaterializationStatus {
        self.materialization_status_with_library_basis(model, part_basis, None, part, package)
    }
    fn materialization_status_with_library_basis(
        &self,
        model: &DesignModel,
        part_basis: &DesignModel,
        package_basis: Option<&DesignModel>,
        part: Uuid,
        package: Uuid,
    ) -> ComponentPadMaterializationStatus {
        let Some(b) = &self.source_binding else {
            return ComponentPadMaterializationStatus::Unverified;
        };
        if self.validate_frozen().is_err()
            || b.project_id != model.project.project_id
            || part_basis.project.project_id != model.project.project_id
        {
            return ComponentPadMaterializationStatus::Unverified;
        }
        if b.part.object_id != part
            || b.package.object_id != package
            || model.objects.get(&b.part.owner_id) != part_basis.objects.get(&b.part.owner_id)
            || model
                .source_shards
                .iter()
                .find(|s| s.shard_id == b.part.source_shard_id)
                != part_basis
                    .source_shards
                    .iter()
                    .find(|s| s.shard_id == b.part.source_shard_id)
            || check_pin(part_basis, &b.part).is_err()
            || [&b.package, &b.land_pattern, &b.library_pad, &b.padstack]
                .into_iter()
                .any(|p| match package_basis {
                    Some(accepted) => {
                        pins::check_pin_with_package_basis(model, accepted, p).is_err()
                    }
                    None => check_pin(model, p).is_err(),
                })
            || b.pin_pad_map.as_ref().is_some_and(|pin| {
                model.objects.get(&pin.owner_id) != part_basis.objects.get(&pin.owner_id)
                    || model
                        .source_shards
                        .iter()
                        .find(|s| s.shard_id == pin.source_shard_id)
                        != part_basis
                            .source_shards
                            .iter()
                            .find(|s| s.shard_id == pin.source_shard_id)
                    || check_pin(part_basis, pin).is_err()
            })
            || b.process_snapshot
                .as_ref()
                .is_some_and(|s| s.check_current(model).is_err())
        {
            ComponentPadMaterializationStatus::Stale
        } else {
            ComponentPadMaterializationStatus::Current
        }
    }
}

pub(crate) mod courtyard_projection;
mod padless;
pub(crate) use courtyard_projection::{
    frozen_footprint, records_courtyard_projection, validate_courtyard_projections,
};
pub(crate) use padless::{placement_producer, validate_padless_producers};
