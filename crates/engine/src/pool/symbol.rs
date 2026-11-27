use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::ir::geometry::Point;

use super::SymbolDrawing;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Symbol {
    pub uuid: Uuid,
    pub name: String,
    pub unit: Uuid,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "positive_grid_pitch"
    )]
    pub grid_pitch_nm: Option<i64>,
    #[serde(default)]
    pub fields: Vec<LibrarySymbolField>,
    #[serde(default)]
    pub default_refdes_prefix: Option<String>,
    #[serde(default)]
    pub style_profile_assertions: Vec<String>,
    #[serde(default)]
    pub standards_basis: Option<String>,
    #[serde(default)]
    pub check_state: Option<LibraryCheckState>,
    #[serde(default)]
    pub provenance: Option<LibraryObjectProvenance>,
    #[serde(default)]
    pub drawings: Vec<SymbolDrawing>,
    #[serde(default)]
    pub pin_anchors: Vec<SymbolPinAnchor>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibrarySymbolField {
    pub key: String,
    pub value: String,
    #[serde(default)]
    pub position: Option<Point>,
    #[serde(default)]
    pub visible: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryCheckState {
    pub status: LibraryCheckStatus,
    #[serde(default)]
    pub checked_at: Option<String>,
    #[serde(default)]
    pub checked_by: Option<String>,
    #[serde(default)]
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LibraryCheckStatus {
    #[default]
    Unchecked,
    Passed,
    Failed,
    NeedsReview,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct LibraryObjectProvenance {
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub source_hash: Option<String>,
    #[serde(default)]
    pub reviewed_by: Option<String>,
    #[serde(default)]
    pub reviewed_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SymbolPinAnchor {
    pub pin: Uuid,
    pub position: Point,
    #[serde(default)]
    pub style: SymbolPinStyle,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct SymbolPinStyle {
    #[serde(default)]
    pub orientation: SymbolPinOrientation,
    #[serde(default)]
    pub length_nm: Option<i64>,
    #[serde(default)]
    pub decoration: SymbolPinDecoration,
}

impl<'de> Deserialize<'de> for SymbolPinAnchor {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct SymbolPinAnchorPayload {
            pin: Uuid,
            position: Point,
            #[serde(default)]
            style: Option<SymbolPinStyle>,
            #[serde(default)]
            orientation: Option<SymbolPinOrientation>,
            #[serde(default)]
            length_nm: Option<i64>,
            #[serde(default)]
            decoration: Option<SymbolPinDecoration>,
        }

        let payload = SymbolPinAnchorPayload::deserialize(deserializer)?;
        let base_style = payload.style.unwrap_or_default();
        Ok(Self {
            pin: payload.pin,
            position: payload.position,
            style: SymbolPinStyle {
                orientation: payload.orientation.unwrap_or(base_style.orientation),
                length_nm: payload.length_nm.or(base_style.length_nm),
                decoration: payload.decoration.unwrap_or(base_style.decoration),
            },
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SymbolPinOrientation {
    Left,
    #[default]
    Right,
    Up,
    Down,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SymbolPinDecoration {
    #[default]
    None,
    Inverted,
    Clock,
    InvertedClock,
    ActiveLow,
    EdgeTriggered,
    Differential,
}

fn positive_grid_pitch<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<i64>, D::Error> {
    let pitch = Option::<i64>::deserialize(d)?;
    if pitch.is_some_and(|value| value <= 0) {
        Err(serde::de::Error::custom(
            "Symbol grid pitch must be a positive integer in nm",
        ))
    } else {
        Ok(pitch)
    }
}
