//! A named SQL selection retains an exact candidate through the existing journal.
//! Materialization/adoption remains a separate reviewed library action.
use super::super::library_store;
use super::{LibraryAcquisitionRequest, PreparedWrite, WriteProvenance};
use crate::{
    api::native_write::registry::NativeWriteContext, error::EngineError,
    library_assets::AssetRevisionRef,
};
use serde::Deserialize;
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
    library_store::require_managed_project(context)?;
    let selection: SqlSelection = serde_json::from_str(&request.symbol_name)?;
    library_store::prepare_named_acquisition(
        context,
        provenance,
        &request.source_path,
        selection.store_id,
        selection.expected_generation,
        &selection.root,
        &request.expected_source_hash,
    )
}
