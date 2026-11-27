use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use super::{AssetDigest, RecordDomain, encode_metadata, invalid};
use crate::error::EngineError;

pub(crate) const PROFILE: &str = "datum-library-json-v1";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssetRevisionRef {
    pub asset_id: Uuid,
    pub revision_id: AssetDigest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum AssetKind {
    Unit,
    Symbol,
    Entity,
    Package,
    Padstack,
    Footprint,
    Part,
    PinPadMap,
    /// Existing owned detail content, not a ninth Pool kind.
    ModelAttachment,
    #[serde(untagged)]
    Artwork(crate::pool::artwork_kind::ArtworkKind),
}

impl AssetKind {
    pub(crate) fn from_pool(name: &str) -> Option<Self> {
        use crate::pool::artwork_kind::ArtworkKind;
        ArtworkKind::from_pool(name).map(Self::Artwork).or_else(|| {
            [
                Self::Unit,
                Self::Symbol,
                Self::Entity,
                Self::Package,
                Self::Padstack,
                Self::Footprint,
                Self::Part,
                Self::PinPadMap,
            ]
            .into_iter()
            .find(|kind| kind.pool_kind() == Some(name))
        })
    }

    pub(crate) fn pool_kind(self) -> Option<&'static str> {
        match self {
            Self::Unit => Some("units"),
            Self::Symbol => Some("symbols"),
            Self::Entity => Some("entities"),
            Self::Package => Some("packages"),
            Self::Padstack => Some("padstacks"),
            Self::Footprint => Some("footprints"),
            Self::Part => Some("parts"),
            Self::PinPadMap => Some("pin_pad_maps"),
            Self::Artwork(declaration) => Some(declaration.pool),
            Self::ModelAttachment => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Dependency {
    pub(crate) role: String,
    pub(crate) payload_path: Vec<String>,
    pub(crate) target: AssetRevisionRef,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AssetRevision {
    pub(crate) schema_version: u32,
    pub(crate) asset_id: Uuid,
    pub(crate) kind: AssetKind,
    pub(crate) payload_schema_version: u32,
    pub(crate) payload_ref: AssetDigest,
    pub(crate) parents: Vec<AssetRevisionRef>,
    pub(crate) dependencies: Vec<Dependency>,
    pub(crate) provenance_ref: AssetDigest,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) extensions: Option<BTreeMap<String, Value>>,
}

impl AssetRevision {
    pub(crate) const ORDINAL_KEY: &'static str = "datum.revision_ordinal";
    pub(crate) fn one_line_note(text: &str) -> bool {
        !text.contains(['\n', '\r', '\u{0085}', '\u{2028}', '\u{2029}'])
    }
    pub(crate) const NOTE_KEY: &'static str = "datum.revision_note";
    pub(crate) fn set_ordinal(
        extensions: &mut Option<BTreeMap<String, Value>>,
        (ordinal, note): (Option<u64>, Option<String>),
    ) {
        let fields = extensions.get_or_insert_with(BTreeMap::new);
        if let Some(ordinal) = ordinal {
            fields.insert(Self::ORDINAL_KEY.into(), Value::from(ordinal));
        } else {
            fields.remove(Self::ORDINAL_KEY);
        }
        if let Some(note) = note {
            fields.insert(Self::NOTE_KEY.into(), Value::String(note));
        } else {
            fields.remove(Self::NOTE_KEY);
        }
        if fields.is_empty() {
            *extensions = None;
        }
    }

    pub(crate) fn has_legacy_courtyard_encoding(&self) -> bool {
        self.kind == AssetKind::Footprint
            && self
                .extensions
                .as_ref()
                .and_then(|ext| ext.get("datum.courtyard_schema"))
                .and_then(serde_json::Value::as_u64)
                != Some(2)
    }

    pub(crate) fn reference(&self) -> Result<AssetRevisionRef, EngineError> {
        self.validate()?;
        Ok(AssetRevisionRef {
            asset_id: self.asset_id,
            revision_id: AssetDigest::record(RecordDomain::AssetRevision, &encode_metadata(self)?),
        })
    }

    pub(crate) fn validate(&self) -> Result<(), EngineError> {
        if let Some(note) = self
            .extensions
            .as_ref()
            .and_then(|fields| fields.get(Self::NOTE_KEY))
            && !note.as_str().is_some_and(Self::one_line_note)
        {
            return Err(super::invalid(
                "revision note must be a single line of text",
            ));
        }
        if self
            .extensions
            .as_ref()
            .and_then(|fields| fields.get(Self::ORDINAL_KEY))
            .is_some_and(|n| !n.as_i64().is_some_and(|n| n > 0))
        {
            return Err(super::invalid(
                "revision ordinal must be a positive integer",
            ));
        }
        if self.schema_version != 1 || self.payload_schema_version != 1 {
            return Err(invalid("unsupported asset or payload schema version"));
        }
        super::validation::extensions(self.extensions.as_ref())?;
        let mut seen = std::collections::BTreeSet::new();
        for parent in &self.parents {
            if parent.asset_id != self.asset_id || !seen.insert(parent) {
                return Err(invalid("parent must be a distinct revision of this asset"));
            }
        }
        if self.dependencies.windows(2).any(|pair| {
            (&pair[0].payload_path, &pair[0].role) >= (&pair[1].payload_path, &pair[1].role)
                || pair[0].payload_path == pair[1].payload_path
        }) || self
            .dependencies
            .iter()
            .any(|d| d.role.is_empty() || d.payload_path.is_empty())
        {
            return Err(invalid(
                "dependency slots must be nonempty, unique and sorted",
            ));
        }
        Ok(())
    }
}
