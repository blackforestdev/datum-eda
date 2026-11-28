//! Public transport adapter; SQL semantics and transactions belong to the engine.
use super::*;

impl Engine {
    /// Prefer the designer's workspace, then the installed library in XDG search order.
    pub fn default_library_store_path() -> std::path::PathBuf {
        let relative = Path::new("datum-eda/library/library.sqlite");
        let home = std::env::var_os("XDG_DATA_HOME")
            .map(std::path::PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|p| Path::new(&p).join(".local/share")))
            .unwrap_or_default()
            .join(relative);
        if home.exists() {
            return home;
        }
        let dirs = std::env::var_os("XDG_DATA_DIRS")
            .filter(|dirs| !dirs.is_empty())
            .unwrap_or_else(|| "/usr/local/share:/usr/share".into());
        std::env::split_paths(&dirs)
            .filter(|dir| dir.is_absolute())
            .map(|dir| dir.join(relative))
            .find(|path| crate::library_store::schema::verify_installed_v2(path).is_ok())
            .unwrap_or(home)
    }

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
