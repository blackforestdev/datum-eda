use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::ir::geometry::{Point, Polygon};

use super::{IpcFootprintBasis, ModelRef, Pad, Primitive};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FootprintFace {
    Front,
    Back,
}

pub type StencilFace = FootprintFace;

impl FootprintFace {
    pub fn paste_layer(
        self,
        placement_layer: i32,
        capability: &super::process::ProcessSourceCapability,
    ) -> Result<i32, crate::error::EngineError> {
        self.process_layer(placement_layer, capability, true)
    }

    pub fn process_layer(
        self,
        placement_layer: i32,
        capability: &super::process::ProcessSourceCapability,
        paste: bool,
    ) -> Result<i32, crate::error::EngineError> {
        let back = placement_layer != capability.front.copper_layer;
        if back && placement_layer != capability.back.copper_layer {
            return Err(crate::error::EngineError::Validation(
                "stencil placement is outside declared exterior faces".into(),
            ));
        }
        let face = if (self == Self::Back) ^ back {
            &capability.back
        } else {
            &capability.front
        };
        (if paste {
            face.paste_layer
        } else {
            face.mask_layer
        })
        .ok_or_else(|| {
            crate::error::EngineError::Validation(format!(
                "no associated {} layer on placed face",
                if paste { "stencil" } else { "mask" }
            ))
        })
    }
}

pub type StencilWindow = ProcessOpening;

/// An independently drawn physical opening on one package face.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessOpening {
    pub uuid: Uuid,
    pub face: StencilFace,
    pub center: Point,
    pub rotation: i32,
    pub aperture: super::PadstackAperture,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct Footprint {
    pub uuid: Uuid,
    pub name: String,
    pub package: Uuid,
    #[serde(default)]
    pub pads: HashMap<Uuid, Pad>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dimensions: Vec<super::footprint_annotation::FootprintDimension>,
    #[serde(flatten)]
    pub fabrication: super::footprint_constraints::FootprintConstraints,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pour_keepouts: Vec<super::CopperPourKeepout>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mounting_holes: Vec<super::MountingHole>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stencil_windows: Vec<StencilWindow>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mask_openings: Vec<ProcessOpening>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub drawings: Vec<super::FootprintDrawing>,
    pub courtyard: Polygon,
    /// Further disconnected placement boundaries in footprint-local coordinates.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub additional_courtyards: Vec<Polygon>,
    #[serde(
        default,
        deserialize_with = "super::footprint_annotation::read_primitives"
    )]
    pub silkscreen: Vec<Primitive>,
    #[serde(
        default,
        deserialize_with = "super::footprint_annotation::read_primitives"
    )]
    pub fab: Vec<Primitive>,
    #[serde(
        default,
        deserialize_with = "super::footprint_annotation::read_primitives"
    )]
    pub assembly: Vec<Primitive>,
    #[serde(
        default,
        deserialize_with = "super::footprint_annotation::read_primitives"
    )]
    pub mechanical: Vec<Primitive>,
    #[serde(default)]
    pub models_3d: Vec<ModelRef>,
    #[serde(default)]
    pub standards_basis: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ipc_basis: Option<IpcFootprintBasis>,
    #[serde(default)]
    pub process_aperture_policy: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process_basis: Option<super::process::ProcessBasisSelector>,
    #[serde(default)]
    pub tags: HashSet<String>,
}

pub(super) fn read_saved_map<'de, D: serde::Deserializer<'de>>(
    reader: D,
) -> Result<HashMap<Uuid, Footprint>, D::Error> {
    let entries = HashMap::<Uuid, serde_json::Value>::deserialize(reader)?;
    entries
        .into_iter()
        .map(|(id, raw)| {
            Footprint::from_persisted(raw)
                .map(|fp| (id, fp))
                .map_err(serde::de::Error::custom)
        })
        .collect()
}

impl<'de> Deserialize<'de> for Footprint {
    fn deserialize<D: serde::Deserializer<'de>>(reader: D) -> Result<Self, D::Error> {
        let mut raw = serde_json::Value::deserialize(reader)?;
        super::legacy_footprint::decode_body_features(&mut raw)
            .map_err(serde::de::Error::custom)?;
        Footprint::deserialize(raw).map_err(serde::de::Error::custom)
    }
}
impl Serialize for Footprint {
    fn serialize<S: serde::Serializer>(&self, writer: S) -> Result<S::Ok, S::Error> {
        Footprint::serialize(self, writer)
    }
}

impl Footprint {
    /// Read an authenticated historical pool or placement snapshot. Current
    /// footprints enter the typed schema directly. Only the old wire format
    /// needs to translate retired drawing roles before native geometry is used.
    pub fn from_persisted(mut raw: serde_json::Value) -> Result<Self, crate::error::EngineError> {
        super::legacy_footprint::decode_body_features(&mut raw)?;
        match Self::deserialize(&raw) {
            Ok(footprint) => Ok(footprint),
            Err(_) => {
                super::courtyard::legacy::decode(&mut raw)?;
                Ok(Self::deserialize(raw)?)
            }
        }
    }

    /// Read an exact frozen owner with its resolver-authenticated placement projection.
    /// Historic placements can predate the projection.
    pub fn from_frozen_source(
        raw: &serde_json::Value,
        projection: Option<&serde_json::Value>,
    ) -> Result<Self, crate::error::EngineError> {
        let Some(projection) = projection else {
            return Self::from_persisted(raw.clone());
        };
        let upgrade: crate::library_assets::CourtyardUpgrade =
            serde_json::from_value(projection["upgrade"].clone())?;
        Self::from_upgraded_source(raw, &upgrade)
    }

    pub(crate) fn from_upgraded_source(
        raw: &serde_json::Value,
        upgrade: &crate::library_assets::CourtyardUpgrade,
    ) -> Result<Self, crate::error::EngineError> {
        let mut typed = raw.clone();
        upgrade.apply(&mut typed);
        Ok(serde_json::from_value(typed)?)
    }

    pub fn open_source_courtyards(&self) -> impl Iterator<Item = super::OpenCourtyard> + '_ {
        self.fabrication
            .courtyard
            .courtyard_boundaries
            .iter()
            .filter(|_| {
                self.fabrication.courtyard.courtyard_state
                    != Some(super::courtyard::CourtyardState::Waived)
            })
            .filter_map(|boundary| super::open_source_courtyard(&boundary.outer, boundary.face))
    }

    pub fn silkscreen_primitives(&self) -> impl Iterator<Item = &Primitive> {
        use super::FootprintDrawingLayer::{BackSilkscreen, FrontSilkscreen};
        let layered_text = self
            .fab
            .iter()
            .chain(&self.assembly)
            .chain(&self.mechanical)
            .filter(|primitive| {
                if let Primitive::Text { options, .. } = primitive {
                    return matches!(options.layer, Some(FrontSilkscreen | BackSilkscreen));
                }
                false
            });
        self.silkscreen.iter().chain(layered_text)
    }

    /// Body contours use documentation surfaces and cannot produce deposits.
    pub fn fabrication_drawings(&self) -> std::borrow::Cow<'_, [super::FootprintDrawing]> {
        if self.fabrication.body_features.is_empty() {
            return std::borrow::Cow::Borrowed(&self.drawings);
        }
        let mut drawings = self.drawings.clone();
        drawings.extend(self.fabrication.body_features.iter().map(|f| f.drawing()));
        std::borrow::Cow::Owned(drawings)
    }

    pub fn has_placement_features(&self) -> bool {
        !self.mounting_holes.is_empty()
            || !self.drawings.is_empty()
            || !self.dimensions.is_empty()
            || self.fabrication.has_placement_geometry()
            || !self.pour_keepouts.is_empty()
    }

    pub fn source_has_placement_features(raw: &serde_json::Value) -> bool {
        raw.get("courtyard_state").is_some()
            || raw.get("process_definition").is_some_and(|v| {
                v.get("adhesive_deposits")
                    .is_some_and(|rows| rows.as_array().is_none_or(|rows| !rows.is_empty()))
            })
            || raw
                .get("board_edge_reference")
                .is_some_and(|v| !v.is_null())
            || [
                "courtyard_boundaries",
                "net_tie_pad_groups",
                "copper_shapes",
                "keepouts",
                "body_features",
                "drawings",
                "mounting_holes",
                "pour_keepouts",
                "dimensions",
            ]
            .iter()
            .any(|key| {
                raw.get(key)
                    .is_some_and(|v| v.as_array().is_none_or(|items| !items.is_empty()))
            })
    }
}
