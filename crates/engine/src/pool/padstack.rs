use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::ir::geometry::LayerId;

/// Source-authored geometry rule for mask expansion on rectangular copper lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PadstackMaskGeometry {
    OffsetRectangle,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Padstack {
    #[serde(flatten)]
    pub bore: super::padstack_bore::BoreDefinition,
    pub uuid: Uuid,
    pub name: String,
    #[serde(default)]
    pub aperture: Option<PadstackAperture>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pad_function: Option<PadFunction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask_geometry: Option<PadstackMaskGeometry>,
    /// Displacement from copper centre to routing anchor in footprint-local axes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub routing_anchor_offset_nm: Option<crate::ir::geometry::Point>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process_faces: Option<PadstackProcessFaces>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone_connection: Option<PadZoneConnection>,
    #[serde(default, skip_serializing_if = "PadstackClearancePolicy::is_inherit")]
    pub clearance: PadstackClearancePolicy,
    #[serde(default)]
    pub drill_nm: Option<i64>,
    #[serde(default)]
    pub plated: Option<bool>,
    #[serde(default)]
    pub layer_span: PadstackLayerSpan,
    #[serde(default)]
    pub mask_policy: PadstackMaskPolicy,
    #[serde(default)]
    pub paste_policy: PadstackPastePolicy,
    #[serde(default)]
    pub annular_ring_nm: Option<i64>,
    #[serde(default)]
    pub thermal: Option<PadstackThermal>,
    #[serde(default)]
    pub antipad: Option<PadstackAntipad>,
}

/// Authored spacing to copper on another net.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PadstackClearancePolicy {
    #[default]
    Inherit,
    OverrideNm(#[serde(deserialize_with = "nonnegative_clearance")] i64),
}
impl PadstackClearancePolicy {
    pub fn is_inherit(&self) -> bool {
        matches!(self, Self::Inherit)
    }
}
fn nonnegative_clearance<'de, D: serde::Deserializer<'de>>(de: D) -> Result<i64, D::Error> {
    let value = i64::deserialize(de)?;
    if value < 0 {
        return Err(serde::de::Error::custom(
            "Electrical clearance must be nonnegative",
        ));
    }
    Ok(value)
}

/// Optional restriction on which reached package face carries each enabled process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PadstackProcessFaces {
    pub mask: Option<super::FootprintFace>,
    pub paste: Option<super::FootprintFace>,
}

/// Manufacturing role explicitly assigned to a land in the library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PadFunction {
    Bga,
    Heatsink,
    ConnectorContact,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PadZoneConnection {
    Solid,
    Thermal,
    Isolated,
}

impl Padstack {
    pub fn new(uuid: Uuid, name: String) -> Self {
        Self {
            uuid,
            name,
            bore: Default::default(),
            aperture: None,
            drill_nm: None,
            plated: None,
            layer_span: PadstackLayerSpan::default(),
            mask_policy: PadstackMaskPolicy::default(),
            paste_policy: PadstackPastePolicy::default(),
            annular_ring_nm: None,
            thermal: None,
            zone_connection: None,
            clearance: Default::default(),
            pad_function: None,
            mask_geometry: None,
            routing_anchor_offset_nm: None,
            process_faces: None,
            antipad: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PadstackAperture {
    /// Filled copper in footprint-oriented coordinates relative to the electrical anchor.
    Polygon(super::PolygonLand),
    #[serde(deserialize_with = "super::source_corner::decode_aperture")]
    SourceRoundRect {
        width_nm: i64,
        height_nm: i64,
        corner: super::SourceCornerRadius,
    },
    Circle {
        diameter_nm: i64,
    },
    Rect {
        width_nm: i64,
        height_nm: i64,
    },
    RoundRect {
        width_nm: i64,
        height_nm: i64,
        rratio_ppm: u32,
        #[serde(flatten)]
        chamfer: super::PadChamfer,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PadstackLayerSpan {
    #[default]
    PadLayer,
    FrontSurface,
    BackSurface,
    FrontAndBack,
    Through,
    Blind {
        start_layer: LayerId,
        end_layer: LayerId,
    },
}

impl PadstackLayerSpan {
    pub fn requires_exterior_faces(&self) -> bool {
        self.is_surface_relative() || *self == Self::FrontAndBack
    }

    pub fn is_surface_relative(&self) -> bool {
        matches!(self, Self::FrontSurface | Self::BackSurface)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PadstackMaskPolicy {
    #[default]
    Inherit,
    Exposed,
    Tented,
    ExpansionNm(i64),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PadstackPastePolicy {
    #[default]
    Inherit,
    None,
    Aperture,
    ExpansionNm(i64),
    /// Independently authored per-edge settings. An absent component is
    /// resolved from the selected footprint process basis at placement.
    PerEdgeOverrides {
        margin_nm: Option<i64>,
        ratio_ppm: Option<i64>,
    },
}

impl PadstackPastePolicy {
    pub(crate) fn needs_basis(&self) -> bool {
        matches!(
            self,
            Self::Inherit
                | Self::PerEdgeOverrides {
                    margin_nm: None,
                    ..
                }
                | Self::PerEdgeOverrides {
                    ratio_ppm: None,
                    ..
                }
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct PadstackThermal {
    /// Explicit spoke orientation in footprint-local coordinates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bridge_angle_microdegrees: Option<i32>,
    #[serde(default)]
    pub spoke_count: Option<u8>,
    #[serde(default)]
    pub spoke_width_nm: Option<i64>,
    #[serde(default)]
    pub gap_nm: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct PadstackAntipad {
    #[serde(default)]
    pub clearance_nm: Option<i64>,
    #[serde(default)]
    pub aperture: Option<PadstackAperture>,
}
