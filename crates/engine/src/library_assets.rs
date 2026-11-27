//! Portable engineering records over the existing native library graph (PM066).
//!
//! This module validates immutable interchange data. It never writes a project,
//! grants approval or replaces the canonical resolver and journal.

pub(crate) mod change_review;
mod closure;
mod courtyard_upgrade;
pub(crate) use courtyard_upgrade::CourtyardUpgrade;
mod codec;
pub(crate) mod contribution;
mod digest;
mod exact_json;
pub(crate) use exact_json::{
    compare_decimal_tokens, compare_numbers, footprint_geometry_refresh, unchanged_outside_fields,
};
pub(crate) mod lock;
pub(crate) mod manifest;
pub(crate) mod occurrence_match;
pub(crate) mod payload_edit;
mod projection;
mod provenance;
pub(crate) mod reader_view;
mod records;
pub(crate) mod review;
mod slots;
mod validation;

pub(crate) use closure::{AssetClosure, ClosureLimits, VerifiedAsset, inspect_closure};
pub(crate) use codec::{decode_metadata, encode_metadata};
pub(crate) use digest::{AssetDigest, RecordDomain};
pub(crate) use projection::{LocalCounters, VerifiedPayload, verify_native_snapshot};
pub(crate) use provenance::{Actor, AssetProvenance, Evidence, OriginKind, Rights};
pub use records::AssetRevisionRef;
pub(crate) use records::{AssetKind, AssetRevision, Dependency, PROFILE};
pub(crate) use slots::slots as payload_reference_slots;

use crate::error::EngineError;

fn invalid(message: impl Into<String>) -> EngineError {
    EngineError::Validation(format!("library asset: {}", message.into()))
}

#[cfg(test)]
mod closure_tests;
#[cfg(test)]
mod tests;
