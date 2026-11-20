//! Public transport adapter; SQL semantics and transactions belong to the engine.
use super::*;

impl Engine {
    /// A caller-owned reader reuses successful verification only while the exact
    /// database snapshot is unchanged. Mutation and selected-content reads keep
    /// their existing authority and verification paths.
    pub fn library_store_request_in_session(
        &mut self,
        path: &std::path::Path,
        request: serde_json::Value,
        source: crate::substrate::CommitSource,
    ) -> Result<serde_json::Value, EngineError> {
        if request["action"] == "search" {
            self.library_search.request(path, request)
        } else {
            Self::library_store_request_with_source(path, request, source)
        }
    }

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
