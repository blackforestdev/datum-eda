//! Layer functions used to place and report footprint assembly artwork.
use super::{StackupLayer, StackupLayerType};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub enum ArtworkFunction {
    #[serde(rename = "AssemblyDrawing,Top")]
    AssemblyTop,
    #[serde(rename = "AssemblyDrawing,Bot")]
    AssemblyBottom,
    #[serde(rename = "PlacementBoundary,Top")]
    BoundaryTop,
    #[serde(rename = "PlacementBoundary,Bot")]
    BoundaryBottom,
}
impl ArtworkFunction {
    /// Read either a native role name or the name on a historical stackup.
    pub fn from_stackup_name(name: &str) -> Option<Self> {
        Self::from_label(name).or_else(|| crate::import::legacy_artwork_layer::decode(name))
    }

    pub fn is_boundary(self) -> bool {
        matches!(self, Self::BoundaryTop | Self::BoundaryBottom)
    }
    pub fn assembly(back: bool) -> Self {
        if back {
            Self::AssemblyBottom
        } else {
            Self::AssemblyTop
        }
    }
    pub fn boundary(back: bool) -> Self {
        if back {
            Self::BoundaryBottom
        } else {
            Self::BoundaryTop
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::AssemblyTop => "AssemblyDrawing,Top",
            Self::AssemblyBottom => "AssemblyDrawing,Bot",
            Self::BoundaryTop => "PlacementBoundary,Top",
            Self::BoundaryBottom => "PlacementBoundary,Bot",
        }
    }
    pub fn from_label(label: &str) -> Option<Self> {
        [
            Self::AssemblyTop,
            Self::AssemblyBottom,
            Self::BoundaryTop,
            Self::BoundaryBottom,
        ]
        .into_iter()
        .find(|v| v.label().eq_ignore_ascii_case(label))
    }
}
impl fmt::Display for ArtworkFunction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}
impl StackupLayer {
    pub fn artwork_function(&self) -> Option<ArtworkFunction> {
        match self.layer_type {
            StackupLayerType::Artwork(role) => Some(role),
            StackupLayerType::Mechanical => ArtworkFunction::from_stackup_name(&self.name),
            _ => None,
        }
    }
}
impl StackupLayerType {
    pub fn is_mechanical_label(label: &str) -> bool {
        label == "Mechanical" || ArtworkFunction::from_label(label).is_some()
    }

    pub fn is_mechanical(&self) -> bool {
        matches!(self, Self::Mechanical | Self::Artwork(_))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_function_overrides_display_name_and_survives_reopen() {
        let value = serde_json::json!({"id":52,"layer_type":"AssemblyDrawing,Bot",
            "name":"AssemblyDrawing,Top","thickness_nm":0});
        let layer: StackupLayer = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(
            layer.artwork_function(),
            Some(ArtworkFunction::AssemblyBottom)
        );
        assert_eq!(serde_json::to_value(layer).unwrap(), value);
        let old = StackupLayer::new(49, "F.Fab", StackupLayerType::Mechanical, 0);
        assert_eq!(old.artwork_function(), Some(ArtworkFunction::AssemblyTop));
    }
}
