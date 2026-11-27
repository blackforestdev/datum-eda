use crate::ir::geometry::{LayerId, Point};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(Default)]
pub enum PadShape {
    #[default]
    Circle,
    Rect,
    Oval,
    RoundRect,
    ChamferedRoundRect(crate::pool::PadChamfer),
    Polygon(crate::pool::PolygonLand),
    SourceRoundRect(crate::pool::SourceCornerRadius),
}

#[rustfmt::skip]

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct PadExpansionSetup {
    #[serde(default)]
    pub pad_to_mask_clearance_nm: i64,
    #[serde(default)]
    pub pad_to_paste_clearance_nm: i64,
    #[serde(default)]
    pub pad_to_paste_ratio_ppm: i32,
    #[serde(default)]
    pub solder_mask_min_width_nm: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PadAperture<'a> {
    Polygon(&'a crate::pool::PolygonLand),
    Circle { diameter_nm: i64 },
    Rect { width_nm: i64, height_nm: i64 },
}

/// Explicit inherited padstack process/span fact. Aperture presence and drill
/// alone never prove a barrel; legacy unknown remains unavailable when needed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PadLayerConnection {
    #[default]
    Unknown,
    Separate,
    PlatedThrough,
    PlatedExteriorFaces,
    PlatedSpan {
        start_layer: LayerId,
        end_layer: LayerId,
    },
}
impl PadLayerConnection {
    fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlacedPad {
    pub uuid: Uuid,
    pub package: Uuid,
    #[serde(default, skip_serializing_if = "PadLayerConnection::is_unknown")]
    pub layer_connection: PadLayerConnection,
    pub name: String,
    pub net: Option<Uuid>,
    pub position: Point,
    pub layer: LayerId,
    #[serde(default)]
    pub copper_layers: Vec<LayerId>,
    #[serde(default)]
    pub shape: PadShape,
    #[serde(default)]
    pub diameter: i64,
    #[serde(default)]
    pub width: i64,
    #[serde(default)]
    pub height: i64,
    #[serde(default)]
    pub drill: i64,
    #[serde(default)]
    pub rotation: i32,
    #[serde(default = "default_roundrect_rratio_ppm")]
    pub roundrect_rratio_ppm: u32,
    #[serde(default)]
    pub mask_layers: Vec<LayerId>,
    #[serde(default)]
    pub paste_layers: Vec<LayerId>,
    #[serde(default)]
    pub solder_mask_margin_nm: i64,
    #[serde(default)]
    pub solder_paste_margin_nm: i64,
    #[serde(default)]
    pub solder_paste_margin_ratio_ppm: i32,
}

fn default_roundrect_rratio_ppm() -> u32 {
    250_000
}

impl PlacedPad {
    /// First copper dimension whose stencil opening exceeds the selected reduction rule.
    pub fn deficient_paste_dimension(&self, rule: &PadExpansionSetup) -> Option<i64> {
        if self.paste_layers.is_empty() {
            return None;
        }
        let dimensions = match self.aperture() {
            PadAperture::Polygon(_) => return None,
            PadAperture::Circle { diameter_nm } => [diameter_nm; 2],
            PadAperture::Rect {
                width_nm,
                height_nm,
            } => [width_nm, height_nm],
        };
        // PM061 defines the full dimension change as two edge margins plus a
        // fraction of that copper dimension. Keep the common ppm denominator
        // through comparison so even a sub-nanometre shortfall is observable.
        let change = |side: i64, margin: i64, ratio: i32| {
            i128::from(margin) * 2_000_000 + i128::from(side) * i128::from(ratio)
        };
        dimensions.into_iter().find(|side| {
            let required = change(
                *side,
                rule.pad_to_paste_clearance_nm,
                rule.pad_to_paste_ratio_ppm,
            );
            required < 0
                && change(
                    *side,
                    self.solder_paste_margin_nm,
                    self.solder_paste_margin_ratio_ppm,
                ) > required
        })
    }

    pub fn aperture(&self) -> PadAperture<'_> {
        match self.shape {
            PadShape::Polygon(ref land) => PadAperture::Polygon(land),
            PadShape::Circle => PadAperture::Circle {
                diameter_nm: self.diameter,
            },
            PadShape::Rect
            | PadShape::Oval
            | PadShape::ChamferedRoundRect(_)
            | PadShape::RoundRect
            | PadShape::SourceRoundRect(_) => PadAperture::Rect {
                width_nm: self.width,
                height_nm: self.height,
            },
        }
    }
}
