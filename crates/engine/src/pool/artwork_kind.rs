//! Native artwork kinds share an envelope, geometry validator and placement rules.
use super::library_artwork::PlacementContext;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Column {
    pub name: &'static str,
    pub choices: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArtworkKind {
    pub wire: &'static str,
    pub pool: &'static str,
    pub label: &'static str,
    pub context: PlacementContext,
    pub(crate) columns: &'static [Column],
}

const SURFACES: &[Column] = &[
    Column {
        name: "target_surface",
        choices: &["silkscreen", "copper", "mask", "paste", "documentation"],
    },
    Column {
        name: "placement_context",
        choices: &["board", "sheet"],
    },
];

pub const KINDS: &[ArtworkKind] = &[
    ArtworkKind {
        wire: "graphic",
        pool: "graphics",
        label: "Graphic",
        context: PlacementContext::Board,
        columns: SURFACES,
    },
    ArtworkKind {
        wire: "sheet_frame",
        pool: "sheet_frames",
        label: "Sheet frame",
        context: PlacementContext::Sheet,
        columns: SURFACES,
    },
];

impl ArtworkKind {
    pub fn from_wire(name: &str) -> Option<Self> {
        KINDS.iter().copied().find(|k| k.wire == name)
    }
    pub fn from_pool(name: &str) -> Option<Self> {
        KINDS.iter().copied().find(|k| k.pool == name)
    }
}

impl Serialize for ArtworkKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.wire)
    }
}

impl<'de> Deserialize<'de> for ArtworkKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        Self::from_wire(&name)
            .ok_or_else(|| serde::de::Error::custom("Unregistered native artwork kind"))
    }
}
