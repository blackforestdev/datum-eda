//! Exact portable payload checks; local revision guards remain engine-owned.
use serde_json::Value;
use std::sync::Arc;

use super::{
    AssetKind, AssetRevision, CourtyardUpgrade,
    exact_json::{self, ExactValue},
    invalid,
};
use crate::{error::EngineError, pool};

/// Capture refuses a lossy parsed view before classifying any root counters.
pub(crate) fn verify_native_snapshot(raw: &[u8], local: &Value) -> Result<(), EngineError> {
    if exact_json::parse(raw)?.value != exact_json::parse(&serde_json::to_vec(local)?)?.value {
        return Err(invalid(
            "native source snapshot loses exact authored values",
        ));
    }
    Ok(())
}

/// Only the owning native schema may classify these names as local bookkeeping.
/// There is deliberately no arbitrary key-prefix or unknown-field exclusion.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct LocalCounters {
    pub(crate) object_revision: bool,
    pub(crate) model_revision: bool,
}

pub(crate) struct VerifiedPayload {
    // Arc so the LibraryGraph (closure.rs) can share the pool geometry with a
    // refcount bump instead of a deep per-asset clone — the whole-closure clone
    // was the dominant bulk-coalesce peak term. Single materialization; value()
    // still hands out &Value, so no consumer API changes.
    value: Arc<Value>,
    footprint_view: Option<Arc<Value>>,
    raw: Box<[u8]>,
}

#[cfg(test)]
thread_local! {
    static DECODED_ASSETS: std::cell::RefCell<Option<std::collections::BTreeSet<uuid::Uuid>>> =
        const { std::cell::RefCell::new(None) };
}

impl VerifiedPayload {
    #[cfg(test)]
    pub(crate) fn observe_decodes<T>(
        operation: impl FnOnce() -> T,
    ) -> (T, std::collections::BTreeSet<uuid::Uuid>) {
        DECODED_ASSETS.with(|assets| {
            assert!(assets.replace(Some(Default::default())).is_none());
            let result = operation();
            (result, assets.take().unwrap())
        })
    }
    pub(crate) fn value(&self) -> &Value {
        self.value.as_ref()
    }

    /// Typed geometry for engineering queries. The captured projection and
    /// comparisons of immutable source bytes continue to use the original.
    pub(crate) fn engineering_view(&self) -> &Value {
        self.footprint_view
            .as_deref()
            .unwrap_or_else(|| self.value.as_ref())
    }

    /// Shared handle to the engineering view for the graph builder — a cheap
    /// Arc clone, not a deep Value copy.
    pub(crate) fn engineering_view_arc(&self) -> Arc<Value> {
        self.footprint_view
            .clone()
            .unwrap_or_else(|| Arc::clone(&self.value))
    }

    /// Original acquired bytes, retained only after the existing transport
    /// bound, fingerprint, exact syntax, identity and native shape checks.
    pub(crate) fn raw_bytes(&self) -> &[u8] {
        &self.raw
    }

    /// Exact comparison for an internal owning-schema view. Exclusions are
    /// static root-field classifications supplied by that owner, never wire
    /// input. All nested and unknown values remain in the engineering view.
    pub(crate) fn matches_with_descriptive_fields(
        &self,
        native: &Value,
        counters: LocalCounters,
        descriptive: &'static [&'static str],
    ) -> Result<bool, EngineError> {
        // Reparse the exact projection from the authoritative stored bytes on
        // demand rather than holding an ExactValue resident for every closure
        // asset (the base-closure memory floor). Parsing the original bytes is
        // byte-faithful — content addressing/field presence are unaffected.
        let mut acquired = exact_json::parse(&self.raw)?.value;
        let mut current = exact_json::parse(&serde_json::to_vec(native)?)?.value;
        for value in [&mut acquired, &mut current] {
            let ExactValue::Object(fields) = value else {
                return Err(invalid("physical engineering projection must be an object"));
            };
            for (key, classified) in counter_fields(counters) {
                if classified {
                    fields.remove(key);
                }
            }
            for key in descriptive {
                fields.remove(*key);
            }
        }
        Ok(acquired == current)
    }

    #[cfg(test)]
    pub(crate) fn read(
        revision: &AssetRevision,
        bytes: &[u8],
        byte_limit: usize,
        counters: LocalCounters,
    ) -> Result<Self, EngineError> {
        Self::read_projected(revision, bytes, byte_limit, counters, None)
    }

    pub(crate) fn read_projected(
        revision: &AssetRevision,
        bytes: &[u8],
        byte_limit: usize,
        counters: LocalCounters,
        upgrade: Option<&CourtyardUpgrade>,
    ) -> Result<Self, EngineError> {
        revision.validate()?;
        if bytes.len() > byte_limit {
            return Err(invalid("payload exceeds the declared transport byte limit"));
        }
        revision.payload_ref.verify_blob(bytes)?;
        #[cfg(test)]
        DECODED_ASSETS.with_borrow_mut(|assets| {
            if let Some(assets) = assets {
                assets.insert(revision.asset_id);
            }
        });
        let exact = exact_json::parse(bytes)?.value;
        let (value, needs_raw_validation) = match serde_json::from_slice::<Value>(bytes) {
            Ok(value) => (value, false),
            Err(_) => (super::reader_view::read(bytes)?, true),
        };
        if value.get("schema_version").and_then(Value::as_u64) != Some(1)
            || value
                .get("uuid")
                .and_then(Value::as_str)
                .and_then(|id| id.parse().ok())
                != Some(revision.asset_id)
        {
            return Err(invalid("payload schema/identity differs from the revision"));
        }
        for (key, classified) in counter_fields(counters) {
            if classified && value.get(key).is_some() {
                return Err(invalid(format!(
                    "portable payload contains local counter {key}"
                )));
            }
        }
        if revision.kind == AssetKind::Part
            && let ExactValue::Object(fields) = &exact
            && let Some(parameters) = fields.get("parametric")
            && *parameters != exact_json::parse(&serde_json::to_vec(&value["parametric"])?)?.value
        {
            return Err(invalid("Part parameter exceeds native numeric precision"));
        }
        let historical = revision.has_legacy_courtyard_encoding();
        let footprint_view = if revision.kind == AssetKind::Footprint {
            let mut upgraded = value.clone();
            if let Some(upgrade) = upgrade {
                upgrade.apply(&mut upgraded);
            } else if historical {
                pool::courtyard::legacy::decode(&mut upgraded)?;
            }
            pool::legacy_footprint::decode_body_features(&mut upgraded)?;
            (upgraded != value).then_some(upgraded)
        } else {
            None
        };
        validate_shape(
            revision.kind,
            footprint_view.as_ref().unwrap_or(&value),
            needs_raw_validation.then_some(bytes),
            historical,
            upgrade,
        )?;
        Ok(Self {
            value: Arc::new(value),
            footprint_view: footprint_view.map(Arc::new),
            raw: bytes.into(),
        })
    }

    /// Never hash materialized/normalized bytes as the original acquired blob.
    pub(crate) fn verify_materialization(
        &self,
        local: &Value,
        counters: LocalCounters,
    ) -> Result<(), EngineError> {
        let mut exact = exact_json::parse(&serde_json::to_vec(local)?)?.value;
        let ExactValue::Object(fields) = &mut exact else {
            return Err(invalid("materialized library object must be an object"));
        };
        for (key, classified) in counter_fields(counters) {
            if classified {
                fields.remove(key);
            }
        }
        if exact != exact_json::parse(&self.raw)?.value {
            return Err(invalid(
                "materialization differs from the acquired engineering projection",
            ));
        }
        Ok(())
    }
}

fn counter_fields(policy: LocalCounters) -> [(&'static str, bool); 2] {
    [
        ("object_revision", policy.object_revision),
        ("model_revision", policy.model_revision),
    ]
}

pub(super) fn validate_shape(
    kind: AssetKind,
    value: &Value,
    bytes: Option<&[u8]>,
    historical: bool,
    upgrade: Option<&CourtyardUpgrade>,
) -> Result<(), EngineError> {
    let probes = bytes
        .map(|raw| -> Result<_, EngineError> {
            let numeric = exact_json::shape_probe(raw, false)?;
            let textual = exact_json::shape_probe(raw, true)?;
            // Transport checks use some keys outside the serde schema. An opaque
            // number in a nonempty model declaration cannot hide that declaration.
            crate::substrate::library_asset_resolver::release::validate_model_fields(
                kind,
                &serde_json::from_slice(&numeric)?,
            )?;
            let normalize = |probe: Vec<u8>| -> Result<Vec<u8>, EngineError> {
                if !historical {
                    return Ok(probe);
                }
                let mut raw: Value = serde_json::from_slice(&probe)?;
                if let Some(upgrade) = upgrade {
                    upgrade.apply(&mut raw);
                } else {
                    pool::courtyard::legacy::decode(&mut raw)?;
                }
                Ok(serde_json::to_vec(&raw)?)
            };
            Ok((normalize(numeric)?, normalize(textual)?))
        })
        .transpose()?;
    macro_rules! admit {
        ($ty:ty $(, $validate:ident)?) => {{
            let native = serde_json::from_value::<$ty>(value.clone())?;
            $(native.$validate()?;)?
            if let Some((numeric, textual)) = &probes {
                // Internally tagged enums can buffer even ignored fields as
                // f64. Establish that the native representation truly ignores
                // each opaque value. Neither probe supplies engineering data.
                if serde_json::from_slice::<$ty>(numeric)? != native
                    || serde_json::from_slice::<$ty>(textual)? != native
                {
                    return Err(invalid("out-of-range number in native engineering field"));
                }
            }
            Ok(())
        }};
    }
    // Shape admission only; keep raw/exact content instead of reserializing these
    // structs, which intentionally do not own every preserved extension field.
    match kind {
        AssetKind::Unit => admit!(pool::Unit),
        AssetKind::Symbol => admit!(pool::Symbol),
        AssetKind::Entity => admit!(pool::Entity),
        AssetKind::Package => admit!(pool::Package, validate_stackup_requirement),
        AssetKind::Padstack => admit!(pool::Padstack, validate_geometry),
        AssetKind::Footprint => admit!(pool::Footprint, validate_annotations),
        AssetKind::Part => admit!(pool::Part),
        AssetKind::PinPadMap => admit!(pool::PinPadMap),
        AssetKind::Artwork(declaration) => {
            pool::library_artwork::LibraryArtwork::validate(value, declaration.context)
        }
        AssetKind::ModelAttachment => admit!(pool::ModelAttachment),
    }
}
