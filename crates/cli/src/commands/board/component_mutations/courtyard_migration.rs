use super::*;
use eda_engine::api::native_write::{
    PreparedWrite, WriteProvenance, board_components::build_migrate_placed_courtyards,
    commit_prepared, library::build_migrate_pool_courtyards,
};
use eda_engine::{error::EngineError, substrate::DesignModel};

impl ProjectMigrateCourtyardsArgs {
    pub(crate) fn migrate_placed(self, format: &OutputFormat) -> Result<(String, i32)> {
        self.run(
            format,
            "placed",
            "migrate frozen placement courtyards",
            build_migrate_placed_courtyards,
        )
    }
    pub(crate) fn migrate_pool(self, format: &OutputFormat) -> Result<(String, i32)> {
        self.run(
            format,
            "pool",
            "migrate authored pool courtyards",
            build_migrate_pool_courtyards,
        )
    }
    fn run(
        self,
        format: &OutputFormat,
        source: &str,
        reason: &str,
        build: impl FnOnce(
            &DesignModel,
            WriteProvenance,
        ) -> std::result::Result<Option<(PreparedWrite, usize)>, EngineError>,
    ) -> Result<(String, i32)> {
        let path = self.path;
        let mut model = eda_engine::substrate::ProjectResolver::new(&path).resolve()?;
        let provenance = WriteProvenance::new("datum-eda-cli", crate::cli_commit_source()?, reason);
        let mut migrated = 0;
        if let Some((prepared, count)) = build(&model, provenance)? {
            commit_prepared(&mut model, &path, prepared)?;
            migrated = count;
        }
        Ok((
            match format {
                OutputFormat::Json => {
                    render_output(format, &serde_json::json!({"migrated":migrated}))
                }
                OutputFormat::Text => format!("Migrated {migrated} {source} courtyards"),
            },
            0,
        ))
    }
}
