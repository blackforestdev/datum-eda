//! Public transport adapter; SQL semantics and transactions belong to the engine.
use super::*;

impl Engine {
    pub fn library_store_request(
        path: &std::path::Path,
        request: serde_json::Value,
    ) -> Result<serde_json::Value, EngineError> {
        crate::library_store::request_with_source(
            path,
            request,
            crate::substrate::CommitSource::Tool,
        )
    }

    /// The trusted surface supplies origin; a JSON request cannot claim Manual.
    pub fn library_store_request_with_source(
        path: &std::path::Path,
        request: serde_json::Value,
        source: crate::substrate::CommitSource,
    ) -> Result<serde_json::Value, EngineError> {
        crate::library_store::request_with_source(path, request, source)
    }
}
