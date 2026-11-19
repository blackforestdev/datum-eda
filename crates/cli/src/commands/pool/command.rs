//! Engine-owned library access and existing compatibility pool commands.
use crate::*;

impl PoolCommands {
    pub(crate) fn run(self, format: &OutputFormat) -> Result<(String, i32)> {
        match self {
            Self::Migrate {
                destination,
                resume,
                bundled,
                footprints,
                native_pools,
                projects,
                actor,
                purpose,
                batch_size,
            } => {
                let sources =
                    super::migration::sources(bundled, footprints, native_pools, projects)?;
                let result = super::migration::run(
                    &destination,
                    resume,
                    sources,
                    actor,
                    purpose,
                    batch_size,
                )?;
                Ok((render_output(format, &result), 0))
            }
            Self::MigrationPreflight {
                install_host_policy,
                bundled,
                footprints,
                native_pools,
                projects,
                actor,
                purpose,
            } => {
                let sources =
                    super::migration::sources(bundled, footprints, native_pools, projects)?;
                let result =
                    super::migration::preflight(sources, actor, purpose, install_host_policy)?;
                Ok((render_output(format, &result), 0))
            }
            Self::Store {
                path,
                request,
                project,
                preview,
                apply,
            } => {
                let input = std::fs::File::open(&request).with_context(|| {
                    format!("cannot open library request {}", request.display())
                })?;
                let request = serde_json::from_reader(std::io::BufReader::new(input))
                    .with_context(|| "invalid library request JSON")?;
                let result = if let Some(project) = project {
                    super::store_project::prepare_project(&path, &project, request, preview, apply)?
                } else {
                    eda_engine::api::Engine::library_store_request_with_source(
                        &path,
                        request,
                        cli_commit_source()?,
                    )?
                };
                Ok((render_output(format, &result), 0))
            }
            Self::Search { query, libraries } => {
                let results = search_pool(&query, &libraries)?;
                Ok((render_output(format, &results), 0))
            }
            Self::License => {
                let notice = eda_engine::import::library_bundle::COPYRIGHT;
                let output = match format {
                    OutputFormat::Text => notice.to_owned(),
                    OutputFormat::Json => serde_json::to_string_pretty(&serde_json::json!({
                        "library": "KiCad symbol library", "notice": notice
                    }))?,
                };
                Ok((output, 0))
            }
        }
    }
}
