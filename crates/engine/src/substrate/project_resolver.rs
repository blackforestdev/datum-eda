mod journal_integrity;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use uuid::Uuid;

use crate::revision::{ProjectWriteLease, RevisionAuthorityStore, RevisionStoreState};

use super::artifact::{
    insert_manufacturing_plan_objects, insert_output_job_objects, insert_panel_projection_objects,
    read_artifact_metadata_shards, read_manufacturing_plan_shards, read_output_job_run_shards,
    read_output_job_shards, read_panel_projection_shards,
};
use super::artifact_run::read_artifact_run_shards;
use super::check_run::read_check_run_shards;
use super::component_instance::{
    collect_component_instances, read_component_instance_shards, resolve_component_instance_sources,
};
use super::component_instance_journal_ops::apply_component_instance_journal_to_sources;
use super::forward_annotation_review_journal_ops::FORWARD_ANNOTATION_REVIEW_RELATIVE_PATH;
use super::generated_evidence_journal_ops::{
    apply_artifact_metadata_journal_to_map, apply_artifact_run_journal_to_map,
    apply_check_run_journal_to_map, apply_output_job_run_journal_to_map,
};
use super::import_map::read_import_map_shards;
use super::import_map_journal_ops::apply_import_map_journal_to_map;
use super::journal::{read_journal_cursor, read_transaction_journal};
use super::production_journal_ops::apply_production_journal_to_maps;
use super::proposal::read_proposal_shards;
use super::proposal_journal_ops::apply_proposal_journal_to_map;
use super::relationship::read_relationship_shards;
use super::relationship_journal_ops::apply_relationship_journal_to_maps;
use super::replay::{replay_import_map_shards, validate_and_replay_journal};
use super::replay_proposal::replay_proposal_shards;
use super::replay_schematic::add_missing_journal_schematic_sheet_shards;
use super::run_evidence_validation::validate_run_evidence_links;
use super::source_shard::{collect_referenced_shards, load_source_shard, read_source_shard};
use super::variant::{
    propagate_variant_population_to_component_instances, read_variant_overlay_shards,
};
use super::zone_fill::read_zone_fill_shards;
use super::zone_fill_journal_ops::apply_zone_fill_journal_to_map;
use super::{
    DesignModel, EngineError, ProjectManifestSummary, ProjectResolver, ResolveDiagnostic,
    SourceShardKind, collect_uuid_objects, compute_model_revision, domain_for_shard_kind,
    read_json_value, sort_source_shards,
};

#[derive(Debug, Deserialize)]
struct NativeProjectManifestShape {
    schema_version: Option<u64>,
    uuid: Uuid,
    name: String,
    #[serde(default)]
    pools: Vec<NativePoolRefShape>,
    schematic: String,
    board: String,
    rules: String,
    #[serde(default)]
    project_display_units: Option<serde_json::Value>,
    #[serde(default)]
    project_units_seed_receipt: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct NativePoolRefShape {
    path: String,
}

impl ProjectResolver {
    pub fn new(project_root: impl Into<std::path::PathBuf>) -> Self {
        Self {
            project_root: project_root.into(),
        }
    }

    pub fn project_root(&self) -> &Path {
        &self.project_root
    }

    pub fn resolve(&self) -> Result<DesignModel, EngineError> {
        let lease = ProjectWriteLease::acquire(&self.project_root)?;
        self.resolve_with_lease(&lease)
    }

    /// Resolve a freshly published genesis destination behind a serialized
    /// (blocking) lease so two identical concurrent creators wait on the peer
    /// finalizer instead of surfacing a non-blocking writer-lease `WouldBlock`;
    /// both then read the same published Project and replay one result.
    ///
    /// Confined to the genesis finalize-resolve path: ordinary reads and
    /// canonical writers keep the non-blocking `resolve`/`acquire` contract, so
    /// PM034 never-blocks is preserved — this adds no Design-authoring gate, only
    /// a bounded wait on a peer's finalize-resolve of the same new root.
    pub fn resolve_serialized(&self) -> Result<DesignModel, EngineError> {
        let lease = ProjectWriteLease::acquire_serialized(&self.project_root)?;
        self.resolve_with_lease(&lease)
    }

    pub(crate) fn resolve_for_write_with_lease(
        &self,
        lease: &ProjectWriteLease,
    ) -> Result<DesignModel, EngineError> {
        lease.validate(&self.project_root)?;
        let journal_path = super::transaction_journal_path(&self.project_root);
        if journal_path.exists() {
            super::journal_io::recover_torn_journal_tail(&journal_path)?;
        }
        self.resolve_with_lease(lease)
    }

    pub fn resolve_with_lease(
        &self,
        lease: &ProjectWriteLease,
    ) -> Result<DesignModel, EngineError> {
        lease.validate(&self.project_root)?;
        let trace = std::env::var_os("DATUM_TRACE_TIMING").is_some();
        let mut phase = std::time::Instant::now();
        let initial: NativeProjectManifestShape =
            serde_json::from_value(read_json_value(&self.project_root.join("project.json"))?)?;
        let journal_integrity::Inspected {
            state: integrity,
            records: journal_records,
            diagnostics: journal_diagnostics,
            authenticated_projections,
        } = journal_integrity::inspect(&self.project_root, initial.uuid, lease);
        if trace {
            eprintln!(
                "[datum-resolver] integrity {}ms",
                phase.elapsed().as_millis()
            );
            phase = std::time::Instant::now();
        }
        let manifest_path = self.project_root.join("project.json");
        let manifest_value = read_json_value(&manifest_path)?;
        let manifest: NativeProjectManifestShape = serde_json::from_value(manifest_value.clone())?;

        let mut diagnostics = Vec::new();
        let mut shards = Vec::new();
        let mut objects = BTreeMap::new();
        let mut import_map = BTreeMap::new();

        let manifest_shard = read_source_shard(
            &self.project_root,
            SourceShardKind::ProjectManifest,
            "project.json",
            Some(&manifest_value),
        )?;
        collect_uuid_objects(
            &manifest_value,
            &manifest_shard,
            "project",
            &mut objects,
            &mut import_map,
        );
        shards.push(manifest_shard);
        let library_profile = super::library_asset_resolver::discover_profile(
            &self.project_root,
            &manifest_value,
            &mut shards,
        )?;
        diagnostics.extend(journal_diagnostics);
        // Integrity recovery has already restored every genuine published
        // transition. A technical journal alone cannot upgrade a raw v1 header
        // while leaving managed discovery and the model summary on v1.
        if manifest.schema_version != Some(2)
            && journal_records
                .iter()
                .flat_map(|record| &record.operations)
                .any(|op| matches!(op, super::Operation::LibraryAssets { .. }))
        {
            return Err(super::library_asset_operations::refusal(
                "unrecovered library transition: recorded managed history requires its recovered version2 project header",
            ));
        }

        let shard_specs = [
            (SourceShardKind::SchematicRoot, manifest.schematic.as_str()),
            (SourceShardKind::BoardRoot, manifest.board.as_str()),
            (SourceShardKind::RulesRoot, manifest.rules.as_str()),
        ];

        let mut has_padless_pins = false;
        let mut has_courtyard_projections = false;
        for (kind, relative_path) in shard_specs {
            match load_source_shard(&self.project_root, kind, relative_path) {
                Ok((shard, value)) => {
                    has_courtyard_projections |= shard.kind == SourceShardKind::BoardRoot
                        && value.get("component_courtyard_projections").is_some();
                    has_padless_pins |= shard.kind == SourceShardKind::BoardRoot
                        && value.get("component_padless_footprint_pins").is_some();
                    collect_uuid_objects(
                        &value,
                        &shard,
                        domain_for_shard_kind(&shard.kind),
                        &mut objects,
                        &mut import_map,
                    );
                    collect_referenced_shards(
                        &self.project_root,
                        &value,
                        &shard,
                        &mut shards,
                        &mut objects,
                        &mut import_map,
                        &mut diagnostics,
                    )?;
                    shards.push(shard);
                }
                Err(error) => {
                    if is_unsupported_schema_version_error(&error) {
                        return Err(error);
                    }
                    diagnostics.push(ResolveDiagnostic {
                        code: "missing_required_shard".to_string(),
                        message: error.to_string(),
                        path: Some(self.project_root.join(relative_path)),
                    });
                }
            }
        }

        for pool_ref in &manifest.pools {
            read_pool_ref_shards(
                &self.project_root,
                &pool_ref.path,
                &mut shards,
                &mut objects,
                &mut import_map,
                &mut diagnostics,
            )?;
        }

        if trace {
            eprintln!(
                "[datum-resolver] roots-and-pools {}ms",
                phase.elapsed().as_millis()
            );
            phase = std::time::Instant::now();
        }
        let (manufacturing_plan_shards, manufacturing_plans, manufacturing_plan_diagnostics) =
            read_manufacturing_plan_shards(&self.project_root);
        insert_manufacturing_plan_objects(
            &manufacturing_plan_shards,
            &manufacturing_plans,
            &mut objects,
        );
        shards.extend(manufacturing_plan_shards);
        diagnostics.extend(manufacturing_plan_diagnostics);
        let (panel_projection_shards, panel_projections, panel_projection_diagnostics) =
            read_panel_projection_shards(&self.project_root);
        insert_panel_projection_objects(&panel_projection_shards, &panel_projections, &mut objects);
        shards.extend(panel_projection_shards);
        diagnostics.extend(panel_projection_diagnostics);
        let (output_job_shards, output_jobs, output_job_diagnostics) =
            read_output_job_shards(&self.project_root);
        insert_output_job_objects(&output_job_shards, &output_jobs, &mut objects);
        shards.extend(output_job_shards);
        diagnostics.extend(output_job_diagnostics);
        let (output_job_run_shards, output_job_runs, output_job_run_diagnostics) =
            read_output_job_run_shards(&self.project_root);
        shards.extend(output_job_run_shards);
        diagnostics.extend(output_job_run_diagnostics);
        let (artifact_run_shards, artifact_runs, artifact_run_diagnostics) =
            read_artifact_run_shards(&self.project_root);
        shards.extend(artifact_run_shards);
        diagnostics.extend(artifact_run_diagnostics);
        let (check_run_shards, check_runs, check_run_diagnostics) =
            read_check_run_shards(&self.project_root);
        shards.extend(check_run_shards);
        diagnostics.extend(check_run_diagnostics);
        let (zone_fill_shards, persisted_zone_fills, zone_fill_diagnostics) =
            read_zone_fill_shards(&self.project_root);
        shards.extend(zone_fill_shards);
        diagnostics.extend(zone_fill_diagnostics);
        let (artifact_shards, artifact_metadata, artifact_diagnostics) =
            read_artifact_metadata_shards(&self.project_root);
        shards.extend(artifact_shards);
        diagnostics.extend(artifact_diagnostics);
        let (proposal_shards, proposals, proposal_diagnostics) =
            read_proposal_shards(&self.project_root);
        shards.extend(proposal_shards);
        diagnostics.extend(proposal_diagnostics);
        if self
            .project_root
            .join(FORWARD_ANNOTATION_REVIEW_RELATIVE_PATH)
            .exists()
        {
            match read_source_shard(
                &self.project_root,
                SourceShardKind::ForwardAnnotationReview,
                FORWARD_ANNOTATION_REVIEW_RELATIVE_PATH,
                None,
            ) {
                Ok(shard) => shards.push(shard),
                Err(error) => diagnostics.push(ResolveDiagnostic {
                    code: "invalid_forward_annotation_review".to_string(),
                    message: error.to_string(),
                    path: Some(
                        self.project_root
                            .join(FORWARD_ANNOTATION_REVIEW_RELATIVE_PATH),
                    ),
                }),
            }
        }
        let (import_map_shards, import_map_diagnostics) =
            read_import_map_shards(&self.project_root, &objects, &mut import_map);
        shards.extend(import_map_shards);
        diagnostics.extend(import_map_diagnostics);
        let (
            component_instance_shards,
            persisted_component_instances,
            component_instance_diagnostics,
        ) = read_component_instance_shards(&self.project_root, &mut objects);
        shards.extend(component_instance_shards);
        diagnostics.extend(component_instance_diagnostics);
        let (electrical_shards, mut electrical_identities) =
            super::electrical_identity_store::read(&self.project_root, &mut objects)?;
        shards.extend(electrical_shards);
        let (relationship_shards, relationships, relationship_statuses, relationship_diagnostics) =
            read_relationship_shards(&self.project_root, &mut objects);
        shards.extend(relationship_shards);
        diagnostics.extend(relationship_diagnostics);
        let (variant_shards, variants, variant_populations, variant_diagnostics) =
            read_variant_overlay_shards(&self.project_root, &mut objects);
        shards.extend(variant_shards);
        diagnostics.extend(variant_diagnostics);

        shards.sort_by(|a, b| {
            a.kind
                .cmp(&b.kind)
                .then_with(|| a.relative_path.cmp(&b.relative_path))
        });

        if trace {
            eprintln!(
                "[datum-resolver] sidecars {}ms",
                phase.elapsed().as_millis()
            );
            phase = std::time::Instant::now();
        }
        let projection_hashes =
            super::component_pad_source::courtyard_projection::covered_projection_hashes(
                &journal_records,
                &authenticated_projections,
            )?;
        let journal = validate_and_replay_journal(
            &self.project_root,
            &manifest.uuid,
            &mut shards,
            &mut objects,
            &journal_records,
            &mut diagnostics,
            &mut super::library_asset_journal_ops::history::Proof::for_replay(
                &journal_records,
                &authenticated_projections,
                &projection_hashes,
            ),
        )?;
        // Replay returned its own accepted journal. Release the parsed preimage
        // before component joins and derived validation materialize more sources.
        journal_integrity::check_projection_replay(&journal_records, &journal)?;
        drop(journal_records);
        match integrity {
            RevisionStoreState::Empty if !journal.is_empty() => {
                diagnostics.push(ResolveDiagnostic {
                    code: "revision_integrity_not_initialized".to_string(),
                    message: "technical journal predates the revision integrity store; the next accepted transaction will establish its first integrity generation".to_string(),
                    path: Some(self.project_root.join(".datum/revision/v1")),
                });
            }
            RevisionStoreState::Recovered {
                head,
                recovered_stages,
            } => diagnostics.push(ResolveDiagnostic {
                code: "revision_integrity_recovered".to_string(),
                message: format!(
                    "recovered {recovered_stages} complete staged revision generation(s); head is transaction {}",
                    head.transaction_id
                ),
                path: Some(self.project_root.join(".datum/revision/v1/head.json")),
            }),
            RevisionStoreState::ReadOnlyDiagnostic {
                last_complete: _,
                diagnostics: integrity_diagnostics,
            } => diagnostics.extend(integrity_diagnostics.into_iter().map(|diagnostic| {
                ResolveDiagnostic {
                    code: diagnostic.code,
                    message: diagnostic.message,
                    path: diagnostic.path,
                }
            })),
            RevisionStoreState::Empty | RevisionStoreState::Complete { .. } => {}
        }
        add_missing_journal_schematic_sheet_shards(&self.project_root, &mut shards, &journal)?;
        replay_import_map_shards(&self.project_root, &mut shards, &journal)?;
        replay_proposal_shards(&self.project_root, &mut shards, &journal)?;
        sort_source_shards(&mut shards);
        let mut manufacturing_plans = manufacturing_plans;
        let mut panel_projections = panel_projections;
        let mut output_jobs = output_jobs;
        apply_production_journal_to_maps(
            &journal,
            &mut manufacturing_plans,
            &mut panel_projections,
            &mut output_jobs,
        )?;
        let mut relationships = relationships;
        let mut relationship_statuses = relationship_statuses;
        let mut variants = variants;
        let mut variant_populations = variant_populations;
        apply_relationship_journal_to_maps(
            &journal,
            &objects,
            &mut relationships,
            &mut relationship_statuses,
            &mut variants,
            &mut variant_populations,
        )?;
        let (journal_cursor, cursor_diagnostics) =
            read_journal_cursor(&self.project_root, journal.len());
        diagnostics.extend(cursor_diagnostics);
        for transaction in &journal {
            for operation in &transaction.operations {
                if let Some((id, record, delete)) =
                    super::electrical_identity_store::write(operation)
                {
                    if delete {
                        electrical_identities.remove(&id);
                    } else {
                        electrical_identities.insert(id, record.clone());
                    }
                }
            }
        }
        let mut persisted_component_instances = persisted_component_instances;
        apply_component_instance_journal_to_sources(
            &journal,
            &shards,
            &mut persisted_component_instances,
        )?;
        let persisted_component_instances = resolve_component_instance_sources(
            persisted_component_instances,
            &mut objects,
            &mut diagnostics,
            &super::component_instance::pool_history::PoolHistory {
                shards: &shards,
                journal: &journal,
            },
            &mut super::library_asset_journal_ops::history::Proof::for_replay(
                &journal,
                &authenticated_projections,
                &projection_hashes,
            ),
        );
        apply_import_map_journal_to_map(&journal, &mut import_map)?;
        let mut persisted_zone_fills = persisted_zone_fills;
        apply_zone_fill_journal_to_map(&journal, &mut persisted_zone_fills)?;
        let mut output_job_runs = output_job_runs;
        apply_output_job_run_journal_to_map(&journal, &mut output_job_runs)?;
        let mut artifact_runs = artifact_runs;
        apply_artifact_run_journal_to_map(&journal, &mut artifact_runs)?;
        let mut check_runs = check_runs;
        apply_check_run_journal_to_map(&journal, &mut check_runs)?;
        let mut artifact_metadata = artifact_metadata;
        apply_artifact_metadata_journal_to_map(&journal, &mut artifact_metadata)?;
        let mut proposals = proposals;
        apply_proposal_journal_to_map(&journal, &mut proposals)?;
        if trace {
            eprintln!(
                "[datum-resolver] journal-replay {}ms",
                phase.elapsed().as_millis()
            );
            phase = std::time::Instant::now();
        }
        let component_instances = collect_component_instances(
            &shards,
            &journal,
            &objects,
            persisted_component_instances,
            &mut diagnostics,
        )?;
        propagate_variant_population_to_component_instances(
            &mut variant_populations,
            &component_instances,
            &mut diagnostics,
        );
        let computed_model_revision = compute_model_revision(&manifest.uuid, &shards, &objects);
        let model_revision = journal
            .last()
            .map(|transaction| transaction.after_model_revision.clone())
            .unwrap_or(computed_model_revision);

        let mut model = DesignModel {
            project: ProjectManifestSummary {
                project_id: manifest.uuid,
                name: manifest.name,
                schema_version: manifest.schema_version,
                project_display_units: manifest.project_display_units,
                project_units_seed_receipt: manifest.project_units_seed_receipt,
            },
            model_revision,
            source_shards: shards,
            objects,
            component_instances,
            electrical_identities,
            relationships,
            relationship_statuses,
            variants,
            variant_populations,
            import_map,
            zone_fills: BTreeMap::new(),
            manufacturing_plans,
            panel_projections,
            output_jobs,
            output_job_runs,
            artifact_runs,
            check_runs,
            artifact_metadata,
            proposals,
            journal,
            journal_cursor,
            diagnostics,
        };
        if trace {
            eprintln!(
                "[datum-resolver] component-joins {}ms",
                phase.elapsed().as_millis()
            );
            phase = std::time::Instant::now();
        }
        model.zone_fills = super::derive_model_zone_fills(&model, persisted_zone_fills)?;
        super::electrical_identity_validation::validate(&model)?;
        if let Some(snapshot) = &library_profile {
            super::library_asset_resolver::validate_profile_model(
                &self.project_root,
                lease,
                &model,
                snapshot,
            )?;
        }
        if has_courtyard_projections
            || !authenticated_projections.is_empty()
            || model
                .journal
                .iter()
                .flat_map(|tx| &tx.operations)
                .any(super::component_pad_source::records_courtyard_projection)
        {
            super::component_pad_source::validate_courtyard_projections(
                &model,
                &authenticated_projections,
            )?;
        }
        if has_padless_pins {
            super::component_pad_source::validate_padless_producers(&model)?;
        }
        validate_run_evidence_links(&mut model);
        if trace {
            eprintln!(
                "[datum-resolver] derived-validation {}ms",
                phase.elapsed().as_millis()
            );
        }
        Ok(model)
    }
}

fn is_unsupported_schema_version_error(error: &EngineError) -> bool {
    matches!(
        error,
        EngineError::Validation(message)
            if message.contains("unsupported") && message.contains("schema_version")
    )
}

fn read_pool_ref_shards(
    project_root: &Path,
    pool_path: &str,
    shards: &mut Vec<super::SourceShardRef>,
    objects: &mut BTreeMap<super::ObjectId, super::DomainObject>,
    import_map: &mut BTreeMap<super::ImportKey, super::ImportMapEntry>,
    diagnostics: &mut Vec<ResolveDiagnostic>,
) -> Result<(), EngineError> {
    let path = project_root.join(pool_path);
    if path.is_dir() {
        for subdir in [
            "units",
            "symbols",
            "entities",
            "parts",
            "packages",
            "footprints",
            "padstacks",
            "pin_pad_maps",
        ]
        .into_iter()
        .chain(crate::pool::artwork_kind::KINDS.iter().map(|k| k.pool))
        {
            read_pool_directory_shards(
                project_root,
                &path.join(subdir),
                pool_path,
                subdir,
                shards,
                objects,
                import_map,
                diagnostics,
            )?;
        }
        return Ok(());
    }
    match read_source_shard(project_root, SourceShardKind::Pool, pool_path, None) {
        Ok(shard) => {
            let value = read_json_value(&shard.path)?;
            collect_uuid_objects(&value, &shard, "pool", objects, import_map);
            shards.push(shard);
        }
        Err(error) => diagnostics.push(ResolveDiagnostic {
            code: "missing_pool_shard".to_string(),
            message: error.to_string(),
            path: Some(path),
        }),
    }
    Ok(())
}

// Substrate helper threads many record/shard fields.
#[allow(clippy::too_many_arguments)]
fn read_pool_directory_shards(
    project_root: &Path,
    directory: &Path,
    pool_path: &str,
    subdir: &str,
    shards: &mut Vec<super::SourceShardRef>,
    objects: &mut BTreeMap<super::ObjectId, super::DomainObject>,
    import_map: &mut BTreeMap<super::ImportKey, super::ImportMapEntry>,
    diagnostics: &mut Vec<ResolveDiagnostic>,
) -> Result<(), EngineError> {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return Ok(());
    };
    let mut paths = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|value| value.to_str()) == Some("json"))
        .collect::<Vec<PathBuf>>();
    paths.sort();
    for path in paths {
        let Some(filename) = path.file_name().and_then(|value| value.to_str()) else {
            continue;
        };
        let relative_path = format!("{pool_path}/{subdir}/{filename}");
        match read_source_shard(project_root, SourceShardKind::Pool, &relative_path, None) {
            Ok(shard) => {
                let value = match read_json_value(&shard.path) {
                    Ok(value) => value,
                    Err(error) => {
                        diagnostics.push(ResolveDiagnostic {
                            code: "unreadable_pool_shard".to_string(),
                            message: error.to_string(),
                            path: Some(path),
                        });
                        continue;
                    }
                };
                collect_uuid_objects(&value, &shard, "pool", objects, import_map);
                set_pool_root_object_kind(&value, subdir, objects);
                shards.push(shard);
            }
            Err(error) => diagnostics.push(ResolveDiagnostic {
                code: "missing_pool_shard".to_string(),
                message: error.to_string(),
                path: Some(path),
            }),
        }
    }
    Ok(())
}

fn set_pool_root_object_kind(
    value: &serde_json::Value,
    subdir: &str,
    objects: &mut BTreeMap<super::ObjectId, super::DomainObject>,
) {
    let Some(object_id) = value
        .get("uuid")
        .and_then(serde_json::Value::as_str)
        .and_then(|value| Uuid::parse_str(value).ok())
    else {
        return;
    };
    if let Some(object) = objects.get_mut(&object_id) {
        object.kind = subdir.to_string();
    }
}
