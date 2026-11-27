//! Native non-component definitions. Neither kind has electrical terminals or a package.
use crate::{error::EngineError, ir::geometry::Point};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetSurface {
    Silkscreen,
    Copper,
    Mask,
    Paste,
    Documentation,
}
impl TargetSurface {
    pub(crate) fn accepts(self, layer: &crate::board::StackupLayerType) -> bool {
        use crate::board::StackupLayerType;
        match self {
            Self::Silkscreen => *layer == StackupLayerType::Silkscreen,
            Self::Copper => *layer == StackupLayerType::Copper,
            Self::Paste => *layer == StackupLayerType::Paste,
            Self::Mask => *layer == StackupLayerType::SolderMask,
            Self::Documentation => layer.is_mechanical(),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PlacementContext {
    Board,
    Sheet,
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct ArtworkRights {
    pub holder: String,
    #[serde(default)]
    pub license: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub restrictions: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Mark {
    Line {
        uuid: Uuid,
        from: Point,
        to: Point,
        width_nm: i64,
    },
    Rectangle {
        uuid: Uuid,
        min: Point,
        max: Point,
        width_nm: i64,
        #[serde(default)]
        filled: bool,
    },
    Circle {
        uuid: Uuid,
        center: Point,
        radius_nm: i64,
        width_nm: i64,
        #[serde(default)]
        filled: bool,
    },
    Polyline {
        uuid: Uuid,
        points: Vec<Point>,
        width_nm: i64,
    },
    Text {
        uuid: Uuid,
        position: Point,
        height_nm: i64,
        text: String,
    },
}
impl Mark {
    pub fn uuid(&self) -> Uuid {
        match self {
            Self::Line { uuid, .. }
            | Self::Rectangle { uuid, .. }
            | Self::Circle { uuid, .. }
            | Self::Polyline { uuid, .. }
            | Self::Text { uuid, .. } => *uuid,
        }
    }
    fn valid(&self) -> bool {
        match self {
            Self::Line {
                from, to, width_nm, ..
            } => from != to && *width_nm > 0,
            Self::Rectangle {
                min,
                max,
                width_nm,
                filled,
                ..
            } => min.x < max.x && min.y < max.y && (*width_nm > 0 || (*filled && *width_nm == 0)),
            Self::Circle {
                radius_nm,
                width_nm,
                filled,
                ..
            } => *radius_nm > 0 && (*width_nm > 0 || (*filled && *width_nm == 0)),
            Self::Polyline {
                points, width_nm, ..
            } => points.len() >= 2 && points.windows(2).all(|v| v[0] != v[1]) && *width_nm > 0,
            Self::Text {
                text, height_nm, ..
            } => !text.is_empty() && *height_nm > 0,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct LibraryArtwork {
    pub uuid: Uuid,
    pub name: String,
    pub placement_context: PlacementContext,
    pub target_surface: TargetSurface,
    pub rights: ArtworkRights,
    pub geometry: Vec<Mark>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub parameters: BTreeMap<String, String>,
}
impl LibraryArtwork {
    pub(crate) fn validate(
        raw: &serde_json::Value,
        context: PlacementContext,
    ) -> Result<(), EngineError> {
        let art: Self = serde_json::from_value(raw.clone())?;
        if art.placement_context != context
            || (context == PlacementContext::Sheet
                && art.target_surface != TargetSurface::Documentation)
        {
            return Err(EngineError::Validation(
                "Library artwork target differs from its placement context".into(),
            ));
        }
        if [
            "pads",
            "pins",
            "gates",
            "unit",
            "entity",
            "terminal",
            "terminals",
            "electrical_model",
            "simulation",
            "behavioural_models",
            "package",
            "pin_pad_map",
            "pad_map",
            "default_footprint",
            "mpn",
            "manufacturer",
        ]
        .iter()
        .any(|k| raw.get(k).is_some())
        {
            return Err(EngineError::Validation(
                "A graphic or sheet frame cannot declare electrical or purchasing fields".into(),
            ));
        }
        let mut ids = BTreeSet::new();
        ids.insert(art.uuid);
        if art.uuid.is_nil()
            || art.name.trim().is_empty()
            || art.rights.holder.trim().is_empty()
            || art.geometry.is_empty()
            || art
                .geometry
                .iter()
                .any(|m| m.uuid().is_nil() || !m.valid() || !ids.insert(m.uuid()))
        {
            return Err(EngineError::Validation(
                "Artwork requires a name, rights holder and valid uniquely identified marks".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtworkOrigin {
    pub asset: crate::library_assets::AssetRevisionRef,
    pub placement: Uuid,
    pub mark: Uuid,
    pub target_surface: TargetSurface,
    pub at: Point,
    pub parameters: BTreeMap<String, String>,
}

impl ArtworkOrigin {
    pub fn object_id(&self) -> Uuid {
        Uuid::new_v5(&self.placement, self.mark.as_bytes())
    }
}
