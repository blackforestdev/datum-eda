//! Derived geometry keyed by the digest of the immutable, pre-typed Footprint.
use super::{AssetKind, projection, reader_view};
use crate::{error::EngineError, pool};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CourtyardUpgrade {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    courtyard: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    additional_courtyards: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    courtyard_boundaries: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    drawings: Option<Value>,
}

impl CourtyardUpgrade {
    /// Match the selected SQL reader's additional allocation exactly.
    pub(crate) fn measured_bytes(
        revision: &super::AssetRevision,
        raw: &[u8],
    ) -> Result<u64, EngineError> {
        if !revision.has_legacy_courtyard_encoding() {
            return Ok(0);
        }
        let (patch, _) = Self::from_source(raw)?;
        Ok(serde_json::to_vec(&patch)?.len() as u64)
    }

    /// Validate the conversion, including both opaque-number probes, before it
    /// becomes reusable. Other source fields are never overlaid by this record.
    pub(crate) fn from_source(bytes: &[u8]) -> Result<(Self, Value), EngineError> {
        let (original, probes) = match serde_json::from_slice::<Value>(bytes) {
            Ok(value) => (value, None),
            Err(_) => (reader_view::read(bytes)?, Some(bytes)),
        };
        let mut view = original.clone();
        pool::courtyard::legacy::decode(&mut view)?;
        projection::validate_shape(AssetKind::Footprint, &view, probes, true, None)?;
        let patch = Self::difference(&original, &view);
        Ok((patch, view))
    }

    fn difference(original: &Value, view: &Value) -> Self {
        let changed = |key: &str| (original.get(key) != view.get(key)).then(|| view[key].clone());
        Self {
            courtyard: changed("courtyard"),
            additional_courtyards: changed("additional_courtyards"),
            courtyard_boundaries: changed("courtyard_boundaries"),
            drawings: changed("drawings"),
        }
    }

    pub(crate) fn for_placement(raw: &Value) -> Result<Option<Self>, EngineError> {
        if !pool::courtyard::legacy::needs_upgrade(raw) {
            return Ok(None);
        }
        let mut view = raw.clone();
        pool::courtyard::legacy::decode(&mut view)?;
        Ok(Some(Self::difference(raw, &view)))
    }

    pub(crate) fn apply(&self, target: &mut Value) {
        for (field, value) in [
            ("courtyard", &self.courtyard),
            ("additional_courtyards", &self.additional_courtyards),
            ("courtyard_boundaries", &self.courtyard_boundaries),
            ("drawings", &self.drawings),
        ] {
            if let Some(value) = value {
                target[field] = value.clone();
            }
        }
    }
}
