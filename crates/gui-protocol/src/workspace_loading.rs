//! Complete workspace refresh projects one fresh engine-owned model. The edit
//! caller reuses that same immutable basis for selection before atomic publication.
#[path = "workspace_loading/route_review.rs"]
mod route_review;
use super::*;
pub use crate::check_runs::loading::{
    disposition_basis, refresh_disposition_report, retain_current_check_projection,
};
use eda_engine::substrate::DesignModel;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceBacking {
    pub request: LiveReviewRequest,
    pub board_path: PathBuf,
    /// Native-write verb ids the engine reports for this open Project via
    /// `native.describe` (capability discovery, W3). Empty until describe populates
    /// it; native-edit menu entries are enabled only for verbs present here, so an
    /// unknown catalog truthfully disables them.
    pub native_write_verbs: std::collections::BTreeSet<String>,
}

/// Complete an already persisted check on a fresh serialized canonical model.
/// This runs on the job worker, never dispatch. No CLI or nested resolver may
/// execute while the canonical lease is held.
pub fn load_check_completion_workspace(
    previous: ReviewWorkspaceState,
    request: &CheckProducerRequest,
    run: &CheckRunReviewState,
) -> Result<ReviewWorkspaceState> {
    anyhow::ensure!(
        request.matches_workspace(&previous) && request.admits_run(run),
        "Check completion source is unavailable or changed"
    );
    let model =
        {
            let lease =
                eda_engine::revision::ProjectWriteLease::acquire_serialized(&request.project_root)?;
            let model = ProjectResolver::new(&request.project_root).resolve_with_lease(&lease)?;
            anyhow::ensure!(
                model.project.project_id == request.project_id
                    && model.model_revision.0 == request.model_revision,
                "Project changed during Check source refresh"
            );
            let old = previous
                .library
                .basis
                .as_ref()
                .context("Previous Check source model is unavailable")?;
            // Only CheckRun evidence may differ. This proves the retained world,
            // library source identities and independent production projection still
            // describe the exact same inputs; a concurrent other mutation refuses.
            anyhow::ensure!(
                old.source_shards
                    .iter()
                    .filter(|shard| shard.kind != eda_engine::substrate::SourceShardKind::CheckRun)
                    .eq(model.source_shards.iter().filter(
                        |shard| shard.kind != eda_engine::substrate::SourceShardKind::CheckRun
                    )),
                "Project source identities changed during Check completion"
            );
            let id = run
                .check_run_id
                .as_deref()
                .context("Check result has no persisted identity")?
                .parse::<uuid::Uuid>()?;
            let persisted = model
                .check_runs
                .get(&id)
                .context("Check record disappeared during source refresh")?;
            let mut current =
                check_run_review_state_from_json(&serde_json::to_string(&serde_json::json!({
                    "contract":"check_run_record_v1", "project_id":model.project.project_id,
                    "model_revision":model.model_revision.0, "check_run":persisted,
                }))?)?;
            // The CLI enriches these related links from proposals after reading a
            // record. Preserve its already verified links while comparing every
            // persisted finding/count/status/coverage fact against the fresh model.
            current.proposal_refs = run.proposal_refs.clone();
            current.proposal_links = run.proposal_links.clone();
            for (current, verified) in current.findings.iter_mut().zip(&run.findings) {
                current.proposal_refs = verified.proposal_refs.clone();
                current.proposal_links = verified.proposal_links.clone();
            }
            anyhow::ensure!(
                current == *run,
                "Persisted Check facts changed during source refresh"
            );
            model
        }; // Release exclusion before pure view projection.
    let model = Arc::new(model);
    let mut next = previous;
    next.library = crate::library_browser::LibraryBrowser::capture(model.clone());
    let wire_route = next.schematic_authoring.wire_route;
    next.schematic_authoring = crate::schematic_authoring::SchematicAuthoring::from_model(&model)?;
    next.schematic_authoring.wire_route = wire_route;
    next.source_shards = source_shard_status::project_source_shard_status(&model);
    next.checks = run.clone();
    crate::inspector_context::finding::capture_dispositions(&mut next.checks, &model)?;
    let source = &next
        .backing
        .as_ref()
        .context("Check Project origin unavailable")?
        .request;
    next.supervision = load_gui_supervision_snapshot(
        source,
        &next.scene,
        &next.production,
        &next.source_shards,
        &next.checks,
        Some(&model),
    )?;
    anyhow::ensure!(
        request.matches_workspace(&next),
        "Check completion projection changed its source basis"
    );
    Ok(next)
}

pub fn load_board_editor_workspace_with_model(
    request: &LiveReviewRequest,
) -> Result<(ReviewWorkspaceState, Arc<DesignModel>)> {
    anyhow::ensure!(
        request.board_file.is_none(),
        "Native edit requires a native Project"
    );
    let (state, model) = load_workspace(request, has_explicit_review(request), None)?;
    Ok((state, model.context("Native Project basis unavailable")?))
}

/// Project a caller's fresh engine-resolved basis. Native edit publication still
/// qualifies revision and journal tip against the canonical writer afterward.
pub fn project_board_editor_workspace(
    request: &LiveReviewRequest,
    model: Arc<DesignModel>,
) -> Result<ReviewWorkspaceState> {
    anyhow::ensure!(
        request.board_file.is_none(),
        "Native projection requires a native Project"
    );
    Ok(load_workspace(request, has_explicit_review(request), Some(model))?.0)
}

// Native refresh preserves an explicitly opened producer, but bare editor
// requests must not initiate a route-generation query without its inputs.
fn has_explicit_review(request: &LiveReviewRequest) -> bool {
    request.artifact_path.is_some()
        || (request.net_uuid.is_some()
            && request.from_anchor_pad_uuid.is_some()
            && request.to_anchor_pad_uuid.is_some())
}

pub(super) fn load_workspace_state_impl(
    request: &LiveReviewRequest,
    include_review: bool,
) -> Result<ReviewWorkspaceState> {
    Ok(load_workspace(request, include_review, None)?.0)
}

pub(super) fn load_workspace(
    request: &LiveReviewRequest,
    include_review: bool,
    resolved: Option<Arc<DesignModel>>,
) -> Result<(ReviewWorkspaceState, Option<Arc<DesignModel>>)> {
    let initial_load = resolved.is_none();
    let workspace_started = std::time::Instant::now();
    let cli = cli_prefix()?;
    let basis_started = std::time::Instant::now();
    let model = if request.board_file.is_none() {
        Some(match resolved {
            Some(model) => model,
            None => Arc::new(ProjectResolver::new(&request.project_root).resolve()?),
        })
    } else {
        None
    };
    trace_protocol_timing(format!(
        "workspace authoritative basis {}ms",
        basis_started.elapsed().as_millis()
    ));
    let review_started = std::time::Instant::now();
    let attached = model
        .as_deref()
        .filter(|model| model.is_working_generation());
    let mut review = match (include_review && request.board_file.is_none(), attached) {
        (false, _) => empty_route_review_payload(request),
        (true, Some(model)) if request.artifact_path.is_none() => {
            route_review::from_model(request, model)?
        }
        (true, _) => load_live_route_review(&cli, request)?,
    };
    // The snapshot query already supplies each selected segment and its two
    // endpoints. An explain subprocess would read a different (saved) Board.
    let selected_path_points =
        if attached.is_none() && include_review && request.board_file.is_none() {
            load_selected_candidate_path(&cli, request, review.selected_candidate.as_deref())?
        } else {
            None
        };
    let show_review_geometry = request.artifact_path.is_none()
        || attached.is_none_or(|model| route_review::artifact_matches(&review, model));
    if !show_review_geometry {
        review.explanation.push_str(". Overlay hidden because the artifact does not identify the displayed Project revision.");
    }
    trace_protocol_timing(format!(
        "workspace review load {}ms",
        review_started.elapsed().as_millis()
    ));
    let scene_started = std::time::Instant::now();
    let (scene, board_path, unrouted_warning, edge_warnings) =
        if let Some(board_file) = &request.board_file {
            let (scene, path) = load_scene_from_kicad_import(board_file)?;
            (scene, path, None, Vec::new())
        } else {
            project_scene(
                request,
                model.as_deref().context("Native scene basis unavailable")?,
            )?
        };
    trace_protocol_timing(format!(
        "workspace scene load {}ms",
        scene_started.elapsed().as_millis()
    ));
    let mut scene = scene;
    let review_attach_started = std::time::Instant::now();
    if show_review_geometry {
        attach_review_primitives(&mut scene, &review, selected_path_points.as_deref());
    }
    trace_protocol_timing(format!(
        "workspace review attach {}ms",
        review_attach_started.elapsed().as_millis()
    ));
    let mut state = ReviewWorkspaceState::new(scene, review);
    state.board_edge_warnings = edge_warnings;
    if let Some(reason) = unrouted_warning {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_millis() as u64);
        state
            .ui
            .publish_console_feedback(ConsoleFeedbackDraft::action_refusal(
                ConsoleFeedbackSource::Workspace,
                now,
                reason,
            ));
    }
    // Locate the companion schematic from the ORIGINAL KiCad source when this
    // request was materialized into a native project (the materialized
    // `board/board.json` has no sibling `.kicad_sch`); otherwise derive it from
    // the loaded board path (the direct `--board <file>.kicad_pcb` path).
    let schematic_companion_base = request
        .kicad_board_source
        .as_deref()
        .unwrap_or(board_path.as_path());
    state.schematic_scene = if request.board_file.is_none() {
        if let Some(documents) = native_schematic_scene::project_native_schematic_documents(
            model
                .as_deref()
                .context("Native schematic basis unavailable")?,
            &request.project_root,
            &state.ui.layout,
        )? {
            let scene = state
                .ui
                .layout
                .leaves()
                .into_iter()
                .find_map(|pane| documents.scene_for_pane(pane).cloned());
            state.schematic_documents = documents;
            scene
        } else {
            load_sibling_schematic_scene(schematic_companion_base)
        }
    } else {
        load_sibling_schematic_scene(schematic_companion_base)
    };
    state.production = if model.as_deref().is_some_and(production_is_empty) {
        production_payloads_to_production_status(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        )
    } else {
        production_loading::load(&cli, request, model.as_deref())?
    };
    state.library = model
        .as_ref()
        .map(|model| crate::library_browser::LibraryBrowser::capture(model.clone()))
        .unwrap_or_default();
    state.schematic_authoring = model
        .as_deref()
        .map(crate::schematic_authoring::SchematicAuthoring::from_model)
        .transpose()?
        .unwrap_or_default();
    state.source_shards = model
        .as_deref()
        .map(source_shard_status::project_source_shard_status)
        .unwrap_or_default();
    state.checks = if model
        .as_deref()
        .is_some_and(|model| model.check_runs.is_empty())
    {
        CheckRunReviewState::default()
    } else {
        check_runs::loading::load_with_model(&cli, request, model.as_deref())?
    };
    if let Some(model) = model.as_deref() {
        crate::inspector_context::finding::capture_dispositions(&mut state.checks, model)?;
    }
    if initial_load
        && model
            .as_deref()
            .map(check_runs::loading::has_dispositions)
            .transpose()?
            .unwrap_or(false)
    {
        check_runs::loading::refresh_disposition_report(&mut state, request)?;
    }
    state.supervision = load_gui_supervision_snapshot(
        request,
        &state.scene,
        &state.production,
        &state.source_shards,
        &state.checks,
        model.as_deref(),
    )?;
    state
        .ui
        .console_journal
        .begin_session(state.supervision.journal.applied_transaction_count);
    state.backing = Some(WorkspaceBacking {
        request: request.clone(),
        board_path,
        // Populated after native.describe reports the engine's verb catalog; empty here
        // so native-edit menu entries stay truthfully disabled until discovery returns.
        native_write_verbs: Default::default(),
    });
    trace_protocol_timing(format!(
        "workspace total {}ms",
        workspace_started.elapsed().as_millis()
    ));
    Ok((state, model))
}

/// Project the board project's companion schematic into a review scene, if
/// one exists next to the loaded board file (`<stem>.kicad_sch`). This is
/// carried alongside the board `scene` so pane B can draw real schematic
/// geometry; it reuses the existing schematic projector rather than authoring
/// new geometry. Robust by design: a missing or unparsable schematic yields
/// `None` and never disturbs the board load.
fn load_sibling_schematic_scene(board_path: &Path) -> Option<BoardReviewSceneV1> {
    let sibling = board_path.with_extension("kicad_sch");
    if !sibling.is_file() {
        return None;
    }
    match schematic_scene_import::load_scene_from_kicad_schematic_import(&sibling) {
        Ok((scene, _)) => Some(scene),
        Err(error) => {
            eprintln!(
                "datum-gui warning: skipped companion schematic {}: {error:#}",
                sibling.display()
            );
            None
        }
    }
}

pub(super) fn load_gui_supervision_snapshot(
    request: &LiveReviewRequest,
    scene: &BoardReviewSceneV1,
    production: &ProductionStatus,
    source_shards: &SourceShardStatusSummary,
    checks: &CheckRunReviewState,
    model: Option<&DesignModel>,
) -> Result<GuiSupervisionSnapshot> {
    let mut snapshot = GuiSupervisionSnapshot {
        contract: GUI_SUPERVISION_SNAPSHOT_CONTRACT.to_string(),
        project_root: request.project_root.display().to_string(),
        project_uuid: scene.project_uuid.clone(),
        project_name: scene.project_name.clone(),
        model_revision: scene.source_revision.clone(),
        scene_kind: scene.kind.clone(),
        read_only: true,
        journal: GuiJournalSupervision::default(),
        source_shards: source_shards.clone(),
        scene: GuiSceneSupervision {
            component_count: scene.components.len(),
            pad_count: scene.pads.len(),
            track_count: scene.tracks.len(),
            via_count: scene.vias.len(),
            zone_count: scene.zones.len(),
            board_text_count: scene.board_texts.len(),
            board_graphic_count: scene.board_graphics.len(),
            layer_count: scene.layers.len(),
        },
        checks: GuiCheckSupervision {
            check_run_id: checks.check_run_id.clone(),
            model_revision: checks.model_revision.clone(),
            profile_id: checks.profile_id.clone(),
            status: checks.status.clone(),
            finding_count: checks.finding_count,
            proposal_ref_count: checks.proposal_refs.len(),
        },
        data: GuiDataSupervision {
            output_job_count: production.output_job_count,
            artifact_count: production.artifact_count,
            artifact_run_count: production.artifact_run_count,
            proposal_count: production.proposal_count,
            manufacturing_plan_count: production.manufacturing_plan_count,
            panel_projection_count: production.panel_projection_count,
            latest_status: production.latest_status.clone(),
        },
    };
    if let Some(model) = model {
        snapshot.project_uuid = model.project.project_id.to_string();
        snapshot.project_name = model.project.name.clone();
        snapshot.model_revision = model.model_revision.0.clone();
        snapshot.journal.applied_transaction_count = model.journal_cursor.applied_transaction_count;
        snapshot.journal.accepted_transaction_tip = model
            .journal_cursor
            .applied_transaction_count
            .checked_sub(1)
            .and_then(|index| model.journal.get(index))
            .map(|transaction| transaction.transaction_id.to_string());
        let applied = model.journal_cursor.applied_transaction_count;
        let projection_start = applied.saturating_sub(CONSOLE_JOURNAL_PROJECTION_CAPACITY);
        snapshot.journal.projection_omitted_count = projection_start;
        snapshot.journal.projection = model.journal[projection_start..applied]
            .iter()
            .enumerate()
            .map(|(offset, transaction)| ConsoleJournalProjectionRecord {
                journal_ordinal: projection_start + offset + 1,
                transaction_id: transaction.transaction_id.to_string(),
                transaction_kind: format!("{:?}", transaction.transaction_kind).to_lowercase(),
                commit_source: format!("{:?}", transaction.provenance.source).to_lowercase(),
                reason: transaction.provenance.reason.clone(),
                operation_count: transaction.operations.len(),
                created_count: transaction.diff.created.len(),
                modified_count: transaction.diff.modified.len(),
                deleted_count: transaction.diff.deleted.len(),
            })
            .collect();
    }
    Ok(snapshot)
}

type NativeScene = (
    BoardReviewSceneV1,
    PathBuf,
    Option<String>,
    Vec<eda_engine::drc::DrcViolation>,
);

fn project_scene(request: &LiveReviewRequest, model: &DesignModel) -> Result<NativeScene> {
    let root = &request.project_root;
    let board_shard = model
        .source_shards
        .iter()
        .find(|shard| shard.kind == SourceShardKind::BoardRoot)
        .context("resolved native project model is missing board root shard")?;
    let board_path = board_shard.path.clone();
    let mut board_value = model
        .materialized_source_shard_value(SourceShardKind::BoardRoot)
        .context("failed to materialize resolved board root shard")?;

    let board_uuid = board_value
        .get("uuid")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let inspect = ProjectInspectPayload {
        project_root: root.display().to_string(),
        project_name: model.project.name.clone(),
        project_uuid: model.project.project_id.to_string(),
        board_uuid: board_uuid.clone(),
        board_path: board_path.display().to_string(),
    };

    // --- Outline ---
    let outline = extract_outline(&board_value)?;

    // --- Components (packages) ---
    let components = extract_components(&board_value)?;

    let exact_projection =
        eda_engine::substrate::component_pad_source::component_pad_projection(model, &board_value)?;
    let edge_warnings = if exact_projection.pads.is_empty() || board_value["outline"].is_null() {
        Vec::new()
    } else {
        let profile = serde_json::from_value(board_value["outline"].clone())?;
        eda_engine::drc::component_edge_warnings(
            &profile,
            exact_projection.pads.values().filter_map(|pad| {
                Some((
                    pad,
                    board_value["packages"].get(pad.package.to_string())?["reference"].as_str()?,
                ))
            }),
        )
    };
    let mut native_processes =
        placed_pad_projection::native_processes(&board_value, &exact_projection)?;
    if exact_projection.query_pads.keys().any(|id| !native_processes.contains_key(id))
        && let Some(mut display) = eda_engine::substrate::component_pad_source::process::board_display::BoardDisplayOpenings::new(model, &board_value)
    {
        display.append_missing(&mut native_processes, &exact_projection);
    }
    board_value = placed_pad_projection::project(model, board_value)?;
    // --- Pads ---
    let pads = extract_pads(&board_value)?;
    let pad_expansion_setup = extract_pad_expansion_setup(&board_value)?;

    // --- Tracks ---
    let tracks = extract_tracks(&board_value)?;

    // --- Vias ---
    let vias = extract_vias(&board_value)?;

    // --- Zones ---
    let zones = extract_zones(&board_value)?;
    let (native_board_texts, native_board_text_geometries, glyph_mesh_assets) =
        extract_native_board_texts(&board_value)?;

    // --- Component graphics (silkscreen + mechanical) ---
    eda_engine::pool::instance_delta::project_text(model, &mut board_value)?;
    let (component_graphics, mut component_texts) =
        extract_component_graphics(&board_value, &components)?;
    for text in &mut component_texts {
        text.bind_native_reference(&board_value);
    }

    // Native-project path: resolve Edge.Cuts from the persisted stackup JSON
    // when present, else fall back to the KiCad 7 canonical id 44. A better
    // resolution (via typed engine Board access) would be a follow-on.
    let edge_cuts_layer_key = board_value
        .get("stackup")
        .and_then(|s| s.get("layers"))
        .and_then(|arr| arr.as_array())
        .and_then(|layers| {
            layers.iter().find_map(|l| {
                let name = l.get("name").and_then(|n| n.as_str())?;
                if name != "Edge.Cuts" {
                    return None;
                }
                let id = l.get("id").and_then(|v| v.as_i64())? as i32;
                Some(layer_id(id))
            })
        })
        .unwrap_or_else(|| layer_id(44));

    // Native-project path does not currently persist the original
    // per-contributor Edge.Cuts identities from import. Derive board-scoped
    // authored primitives from the persisted assembled outline so native
    // projects participate in the same Edge.Cuts authored-layer lane as
    // imported boards, while keeping scene.outline as the board-boundary view.
    let mut board_graphics =
        outline_board_graphics_from_outline(&outline, &inspect.board_uuid, &edge_cuts_layer_key);
    let (native_graphics, mut notices) = native_board_graphics::project(&board_value)?;
    let courtyard_states = crate::native_board_graphics::courtyards::append(
        model,
        &board_value,
        &mut board_graphics,
        &mut notices,
    )?;
    board_graphics.extend(native_graphics);
    let unrouted = eda_engine::substrate::ElectricalSelectionSnapshot::capture(model)
        .and_then(|snapshot| snapshot.unrouted_display(&model.model_revision));
    let (unrouted_primitives, unrouted_warning) = match unrouted {
        Ok(airwires) => (
            crate::kicad_scene_import::unrouted_primitives_from_airwires(&airwires),
            None,
        ),
        Err(error) => (
            Vec::new(),
            Some(format!(
                "Unrouted display unavailable; no connected-state conclusion: {error:?}"
            )),
        ),
    };
    let net_display = net_display_from_native_board_value(&board_value)?;

    let mut scene = build_board_review_scene(
        &inspect,
        outline,
        components,
        component_graphics,
        component_texts,
        pad_expansion_setup,
        pads,
        tracks,
        vias,
        zones,
        board_graphics,
        native_board_texts,
        native_board_text_geometries,
        glyph_mesh_assets,
        unrouted_primitives,
        net_display,
        edge_cuts_layer_key,
    );
    for component in &mut scene.components {
        component.courtyard_state = courtyard_states.get(&component.component_uuid).copied();
    }
    placed_pad_projection::append_exact(&mut scene, &exact_projection)?;
    placed_pad_projection::attach_native_pad_details(
        &mut scene,
        !board_value["process_source_capability"].is_null(),
        &exact_projection.routing_anchors,
        &native_processes,
    )?;
    if let Some(layers) = scene_layers_from_native_stackup_value(&board_value) {
        scene.layers = layers;
    }
    scene.source_revision = model.model_revision.0.clone();
    for zone in &mut scene.zones {
        zone.fill_projection = ZoneFillProjection::capture(model, zone.zone_uuid.parse()?);
    }
    notices.extend(unrouted_warning);
    let notice = (!notices.is_empty()).then(|| notices.join("\n"));
    Ok((scene, board_path, notice, edge_warnings))
}

// These collections are the canonical sources of the CLI projections. Empty
// means absent records at this revision, not a retained or fabricated status.
fn production_is_empty(model: &DesignModel) -> bool {
    model.output_jobs.is_empty()
        && model.output_job_runs.is_empty()
        && model.manufacturing_plans.is_empty()
        && model.panel_projections.is_empty()
        && model.artifact_metadata.is_empty()
        && model.artifact_runs.is_empty()
        && model.proposals.is_empty()
}

#[cfg(test)]
pub(super) fn load_scene_from_engine(
    request: &LiveReviewRequest,
) -> Result<(BoardReviewSceneV1, PathBuf)> {
    let root = &request.project_root;
    let model = ProjectResolver::new(root).resolve()?;
    project_scene(request, &model).map(|(scene, path, _, _)| (scene, path))
}

#[cfg(test)]
#[path = "workspace_loading_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "workspace_loading/review_refresh_tests.rs"]
mod review_refresh_tests;

#[cfg(test)]
#[path = "workspace_loading/check_readback_tests.rs"]
mod check_readback_tests;
