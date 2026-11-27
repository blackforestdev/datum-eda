use super::*;
impl ProjectMigratePlacedCourtyardsArgs {
    pub(crate) fn run(self, format: &OutputFormat) -> Result<(String, i32)> {
        let path = self.path;
        use eda_engine::api::native_write::{
            WriteProvenance, board_components::build_migrate_placed_courtyards, commit_prepared,
        };
        let mut model = eda_engine::substrate::ProjectResolver::new(&path).resolve()?;
        let provenance = WriteProvenance::new(
            "datum-eda-cli",
            crate::cli_commit_source()?,
            "migrate frozen placement courtyards",
        );
        let mut migrated = 0;
        if let Some((prepared, count)) = build_migrate_placed_courtyards(&model, provenance)? {
            commit_prepared(&mut model, &path, prepared)?;
            migrated = count;
        }
        Ok((
            match format {
                OutputFormat::Json => {
                    render_output(format, &serde_json::json!({"migrated":migrated}))
                }
                OutputFormat::Text => format!("Migrated {migrated} placed courtyards"),
            },
            0,
        ))
    }
}
