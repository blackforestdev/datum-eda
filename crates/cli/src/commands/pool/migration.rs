//! Manual, resumable full-library migration through the shared engine service.
use crate::*;
use serde_json::{Value, json};

pub(super) fn preflight(
    sources: Vec<Value>,
    actor: String,
    purpose: String,
    install: bool,
) -> Result<Value> {
    let measurements = eda_engine::api::Engine::library_store_request_with_source(
        Path::new("."), // Read-only: no destination is opened.
        json!({"action":"migration_preflight","sources":sources,
            "actor":actor,"purpose":purpose}),
        cli_commit_source()?,
    )?;
    if install {
        install_host_policy(measurements)
    } else {
        Ok(measurements)
    }
}

/// Explicit local bootstrap: observed admission sizes plus finite edit headroom.
/// This configuration makes no RSS, latency or arbitrary-fanout guarantee.
fn install_host_policy(measurements: Value) -> Result<Value> {
    use eda_engine::{
        api::native_write::library_assets, substrate::library_asset_resolver::LibraryAssetLimits,
    };
    let observed = |field: &str| -> Result<usize> {
        let value = measurements[field]
            .as_u64()
            .filter(|value| *value > 0)
            .with_context(|| format!("host bootstrap needs a positive observed {field}"))?;
        usize::try_from(value).context("observed host resource size exceeds this platform")
    };
    let scale = |value: usize, multiple: usize| -> Result<usize> {
        value
            .checked_mul(multiple)
            .context("host policy size overflow")
    };
    let add = |left: usize, right: usize| -> Result<usize> {
        left.checked_add(right).context("host policy size overflow")
    };
    let metadata = observed("max_sealed_metadata_bytes")?;
    let blob = observed("max_source_bytes")?.max(observed("max_native_payload_bytes")?);
    let files = observed("max_group_inventory_files")?;
    let depth = observed("max_group_forward_depth")?;
    let total = observed("max_group_charged_bytes")?;
    let limits = LibraryAssetLimits {
        metadata_bytes: scale(metadata, 4)?,
        blob_bytes: scale(blob, 2)?,
        files: add(scale(files, 4)?, 1)?,
        depth: add(depth, 2)?,
        total_bytes: add(add(scale(total, 4)?, scale(blob, 2)?)?, scale(metadata, 4)?)?,
    };
    let path = library_assets::install_library_host_policy(limits)?;
    library_assets::initialize_library_service_from_environment()?;
    Ok(json!({
        "measurements":measurements,
        "host_policy":{
            "path":path,
            "limits":{
                "metadata_bytes":limits.metadata_bytes,"blob_bytes":limits.blob_bytes,
                "files":limits.files,"depth":limits.depth,"total_bytes":limits.total_bytes
            },
            "formula":{
                "M":"max_sealed_metadata_bytes",
                "B":"max(max_source_bytes,max_native_payload_bytes)",
                "F":"max_group_inventory_files","D":"max_group_forward_depth",
                "T":"max_group_charged_bytes",
                "metadata_bytes":"4*M","blob_bytes":"2*B","files":"4*F+1",
                "depth":"D+2","total_bytes":"4*T+2*B+4*M"
            },
            "assumptions":[
                "Two existing-sized selected closures with before and after states",
                "One existing-sized payload growth and its checked copy",
                "Additional manifest metadata and two dependency levels"
            ],
            "scope":"Finite admission configuration; oversized operations refuse without automatic limit increases. Not an RSS, latency or universal fanout guarantee."
        }
    }))
}

pub(super) fn sources(
    bundled: bool,
    footprints: Vec<PathBuf>,
    native_pools: Vec<PathBuf>,
    projects: Vec<PathBuf>,
) -> Result<Vec<Value>> {
    let mut sources = Vec::new();
    if bundled {
        sources.push(json!({"kind":"bundled_native"}));
    }
    for (kind, paths) in [
        ("installed_footprints", footprints),
        ("native_pool", native_pools),
        ("managed_project", projects),
    ] {
        for path in paths {
            let path = std::fs::canonicalize(&path)
                .with_context(|| format!("cannot locate migration source {}", path.display()))?;
            sources.push(json!({"kind":kind,"path":path}));
        }
    }
    Ok(sources)
}

pub(super) fn run(
    destination: &Path,
    resume: bool,
    sources: Vec<Value>,
    actor: Option<String>,
    purpose: Option<String>,
    batch_size: usize,
) -> Result<Value> {
    if batch_size == 0 {
        bail!("migration batch size must be positive");
    }
    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let parent =
        std::fs::canonicalize(parent).context("migration destination parent must exist")?;
    let name = destination
        .file_name()
        .and_then(|s| s.to_str())
        .context("migration destination needs a UTF-8 file name")?;
    let destination = parent.join(name);
    let stage = parent.join(format!(".{name}.datum-migration.sqlite"));
    let plan_path = parent.join(format!(".{name}.datum-migration.json"));
    let source = cli_commit_source()?;
    let call = |value: Value| -> Result<Value> {
        // A CLI migration can yield to short-lived SQLite readers. The ordinary
        // viewport remains fail-fast and each retry resumes the durable job.
        let started = std::time::Instant::now();
        loop {
            match eda_engine::api::Engine::library_store_request_with_source(
                &stage,
                value.clone(),
                source,
            ) {
                Ok(report) => return Ok(report),
                Err(e)
                    if e.is_database_busy()
                        && started.elapsed() < std::time::Duration::from_secs(5) =>
                {
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
                Err(e) => {
                    return Err(e).with_context(|| {
                        format!(
                            "{} on private checkpoint {}",
                            value["action"],
                            stage.display()
                        )
                    });
                }
            }
        }
    };
    let plan: Value = if resume {
        if !sources.is_empty() || actor.is_some() || purpose.is_some() {
            bail!(
                "resume uses the frozen sources and actor/purpose in the checkpoint; omit source and author options"
            );
        }
        serde_json::from_reader(std::fs::File::open(&plan_path).with_context(|| {
            format!(
                "cannot open migration recovery plan {}",
                plan_path.display()
            )
        })?)?
    } else {
        if stage.exists() {
            bail!(
                "private migration checkpoint exists at {}; use --resume",
                stage.display()
            );
        }
        if destination.exists() {
            bail!(
                "migration destination already exists: {}",
                destination.display()
            );
        }
        if sources.is_empty() {
            bail!("select --bundled, --footprints, --native-pool or --project explicitly");
        }
        let actor = actor.context("migration requires --actor")?;
        let purpose = purpose.context("migration requires --purpose")?;
        let plan = json!({"schema_version":1,"destination":destination,
            "store_id":uuid::Uuid::new_v4(),"collection_id":uuid::Uuid::new_v4(),
            "sources":sources,"actor":actor,"purpose":purpose});
        // Persist identity before initialization, so an interruption between
        // initialization and inventory still resumes the identical requests.
        publish_plan(&plan_path, &plan)?;
        plan
    };
    if plan["schema_version"] != 1 || plan["destination"] != json!(destination) {
        bail!("migration recovery plan does not match this destination");
    }
    let store: uuid::Uuid = serde_json::from_value(plan["store_id"].clone())?;
    call(
        json!({"action":"initialize","request_id":store,"store_id":store,
        "collection_id":plan["collection_id"],"schema_version":2}),
    )?;
    call(
        json!({"action":"migration_begin","store_id":store,"job_id":store,
        "sources":plan["sources"],"actor":plan["actor"],"purpose":plan["purpose"]}),
    )?;
    loop {
        let status = call(json!({"action":"migration_status","store_id":store,"job_id":store}))?;
        match status["phase"].as_str() {
            Some("ready" | "complete") => break,
            Some(
                "history" | "history_headers" | "history_relations" | "history_select"
                | "inventory" | "sealing",
            ) => {
                call(
                    json!({"action":"migration_step","store_id":store,"job_id":store,"max_items":batch_size}),
                ).with_context(|| format!("migration phase {}", status["phase"]))?;
            }
            _ => bail!("migration returned an unknown checkpoint phase"),
        }
    }
    call(
        json!({"action":"migration_finish","store_id":store,"job_id":store,"destination":destination}),
    )
}

fn publish_plan(path: &Path, plan: &Value) -> Result<()> {
    let parent = path
        .parent()
        .context("migration recovery plan needs a parent")?;
    let temporary = parent.join(format!(".datum-migration-plan-{}", uuid::Uuid::new_v4()));
    let result = (|| -> Result<()> {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        serde_json::to_writer_pretty(&mut file, plan)?;
        file.sync_all()?;
        std::fs::hard_link(&temporary, path)
            .context("migration recovery plan exists; use --resume")?;
        std::fs::File::open(parent)?.sync_all()?;
        Ok(())
    })();
    let _ = std::fs::remove_file(&temporary);
    result
}
