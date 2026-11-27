//! Engine-owned library access and existing compatibility pool commands.
use crate::*;

impl PoolCommands {
    pub(crate) fn run(self, format: &OutputFormat) -> Result<(String, i32)> {
        match self {
            Self::Migrate {
                destination,
                add_missing_from,
                refresh_source_geometry,
                preview_source_geometry,
                resume,
                bundled,
                footprints,
                native_pools,
                projects,
                actor,
                purpose,
                batch_size,
            } => {
                if let Some(source) = add_missing_from {
                    let result = super::missing_footprints::import(
                        &source,
                        &destination,
                        batch_size,
                        refresh_source_geometry,
                        preview_source_geometry,
                    )?;
                    return Ok((render_migration(format, &result), 0));
                }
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
                let output = render_migration(format, &result);
                Ok((output, 0))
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
                let mut input = std::fs::File::open(&request).with_context(|| {
                    format!("cannot open library request {}", request.display())
                })?;
                let mut request: serde_json::Value =
                    serde_json::from_reader(std::io::BufReader::new(&input))
                        .with_context(|| "invalid library request JSON")?;
                if request["action"] == "query_properties"
                    && matches!(
                        request["query"]["parameter_shape"].as_str(),
                        Some("measured" | "ranged")
                    )
                    && request["query"]["value"].is_number()
                {
                    use std::io::Seek;
                    #[derive(serde::Deserialize)]
                    struct NumericProbe {
                        value: Box<serde_json::value::RawValue>,
                    }
                    #[derive(serde::Deserialize)]
                    struct Filter {
                        query: NumericProbe,
                    }
                    input.rewind()?;
                    let filter: Filter = serde_json::from_reader(std::io::BufReader::new(input))?;
                    request["query"]["value"] =
                        serde_json::Value::String(filter.query.value.get().to_owned());
                }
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

fn render_migration(format: &OutputFormat, result: &serde_json::Value) -> String {
    let mut output = render_output(format, result);
    if matches!(format, OutputFormat::Text) && result["source_coverage"]["complete"] == false {
        let mut summary = String::from("Partial source library import");
        if let Some(counts) = result["source_coverage"]["by_kind"].as_object() {
            for (kind, count) in counts {
                summary.push_str(&format!(
                    "\n{kind}: {} of {} imported, {} refused",
                    count["imported"], count["total"], count["refused"]
                ));
            }
        }
        output = format!("{summary}\n{output}");
    }

    output
}
