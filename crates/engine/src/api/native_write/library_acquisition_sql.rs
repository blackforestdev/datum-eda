//! A named SQL selection retains an exact candidate through the existing journal.
//! Materialization/adoption remains a separate reviewed library action.
use super::{LibraryAcquisitionRequest, PreparedWrite, WriteProvenance};
use crate::{
    api::native_write::registry::NativeWriteContext,
    error::EngineError,
    library_assets::AssetRevisionRef,
    substrate::{
        library_asset_operations::refusal,
        library_asset_resolver::{self, read_state, resolve_state},
    },
};
use serde::Deserialize;
use serde_json::json;
use std::collections::BTreeMap;
use uuid::Uuid;

/// The existing source locator carries this typed selection, never a display name.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SqlSelection {
    store_id: Uuid,
    expected_generation: u64,
    root: AssetRevisionRef,
}

pub(super) fn build(
    context: &NativeWriteContext<'_>,
    provenance: WriteProvenance,
    request: LibraryAcquisitionRequest,
) -> Result<PreparedWrite, EngineError> {
    if context.model.project.schema_version != Some(2) {
        return Err(refusal(
            "separately adopt the existing manifest V2 library profile first",
        ));
    }
    let selection: SqlSelection = serde_json::from_str(&request.symbol_name)?;
    let (_, source) = crate::library_store::reader::selected(
        &request.source_path,
        selection.store_id,
        selection.expected_generation,
        std::slice::from_ref(&selection.root),
    )?;
    if source.manifest.closure_digest.as_str() != request.expected_source_hash {
        return Err(refusal(
            "SQL library closure changed since preview; choose again",
        ));
    }
    let limits = library_asset_resolver::server_policy()?;
    let previous = read_state(context.project_root, limits)?;
    let project = resolve_state(context.project_root, &previous, &BTreeMap::new(), limits)?;
    super::super::library_store::prepare_acquisition(
        context,
        provenance,
        json!({
            "store_path":request.source_path,
            "store_id":selection.store_id,
            "expected_generation":selection.expected_generation,
            "expected_catalog":project.catalog().manifest_ref,
            "roots":[selection.root]
        }),
    )
}
