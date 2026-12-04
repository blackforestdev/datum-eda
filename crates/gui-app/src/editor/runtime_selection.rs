//! Native selection entry and revision integration; editors configure one owner.
use super::*;
use datum_gui_protocol::{
    SelectionSubject, SelectionTarget,
    selection_artifacts::{
        WorkspaceSelectionAuthority, build_workspace_selection_view, is_artifact,
    },
    selection_resolution::{NativeSelectionResolution, SelectionAuthority},
};
use datum_gui_viewport::selection_acquisition::{
    AcquisitionEntry, AcquisitionMode, acquire_authored,
};
use eda_engine::substrate::{DesignModel, ProjectReadCache};
use std::collections::BTreeSet;
use std::sync::Arc;
#[path = "runtime_selection/global.rs"]
pub(super) mod global;
#[path = "runtime_selection/publication.rs"]
mod publication;

// The session owns its required model. Optional reuse holds only a Weak model
// reference and the engine's existing bounded, byte-compared input evidence.
pub(super) struct SelectionReadCache {
    cache: ProjectReadCache,
    owner: datum_gui_render::cpu_alloc::Scope,
}
impl Default for SelectionReadCache {
    fn default() -> Self {
        Self {
            cache: ProjectReadCache::nonretaining(),
            owner: datum_gui_render::cpu_alloc::Scope::new("selection-resolver"),
        }
    }
}
impl SelectionReadCache {
    pub(super) fn resolve(&mut self, root: &std::path::Path) -> anyhow::Result<Arc<DesignModel>> {
        Ok(self.owner.with(|| self.cache.resolve(root))?)
    }
    pub(super) fn resolve_with_engine_reader(
        &mut self,
        root: &std::path::Path,
        read: impl FnOnce() -> Result<DesignModel>,
    ) -> Result<Arc<DesignModel>> {
        Ok(self.owner.with(|| {
            self.cache.resolve_with_engine_reader(root, || {
                read().map_err(|error| {
                    eda_engine::error::EngineError::Operation(format!("{error:#}"))
                })
            })
        })?)
    }
}

pub(super) struct NativeSelectionSession {
    pub model: Arc<DesignModel>,
    pub authority: Arc<NativeSelectionResolution>,
    last_click: Option<(
        datum_gui_protocol::AuthoredSelectionIdentity,
        (f32, f32),
        std::time::Instant,
        u8,
    )>,
    lineage: Option<Arc<NativeSelectionResolution>>,
    pub(super) binding_bases:
        std::collections::BTreeMap<String, std::sync::Arc<runtime_selection_hit::BindingBasis>>,
    pub(super) region_bases: std::collections::BTreeMap<
        String,
        std::sync::Arc<selection_region_evaluation::RegionBasis>,
    >,
}
impl NativeSelectionSession {
    pub(super) fn prepared(
        model: Arc<DesignModel>,
        authority: Arc<NativeSelectionResolution>,
        lineage: Option<Arc<NativeSelectionResolution>>,
    ) -> Self {
        Self {
            model,
            authority,
            lineage,
            last_click: None,
            region_bases: Default::default(),
            binding_bases: Default::default(),
        }
    }
    pub(super) fn lifetime_basis(&self) -> Arc<NativeSelectionResolution> {
        self.lineage
            .clone()
            .unwrap_or_else(|| self.authority.clone())
    }
    pub(super) fn reset_click_depth(&mut self) {
        self.last_click = None;
    }
    /// Proposal metadata is outside the source-model revision. Refresh its
    /// canonical lifetime while retaining the unchanged native geometry basis.
    fn refresh_same_revision(&mut self, model: Arc<DesignModel>) -> Option<Arc<DesignModel>> {
        if self.model.project.project_id != model.project.project_id
            || self.model.model_revision != model.model_revision
        {
            return Some(model);
        }
        self.model = model;
        None
    }
}
impl Runtime {
    pub(super) fn ensure_selection_authority(&mut self) -> anyhow::Result<bool> {
        // The worker owns the next qualified selection basis. A concurrent cold
        // resolver here can contend with its post-write refresh and recovery.
        anyhow::ensure!(
            self.native_edit.working.is_some() || !self.native_edit.pending(),
            "Wait for the pending Project action before changing selection"
        );
        let Some(backing) = &self.workspace().backing else {
            return Ok(false);
        };
        if backing.request.board_file.is_some() {
            return Ok(false);
        }
        let project_root = backing.request.project_root.clone();
        crate::append_gui_verbose_diagnostic_line(|| "selection resolve begin");
        let model = if self.native_edit.working.is_some() {
            self.workspace()
                .library
                .basis
                .clone()
                .context("Displayed Project model unavailable")?
        } else {
            self.selection_read_cache.resolve(&project_root)?
        };
        crate::append_gui_verbose_diagnostic_line(|| "selection resolve end");
        let model = if let Some(session) = &mut self.native_selection {
            match session.refresh_same_revision(model) {
                Some(model) => model,
                None => {
                    self.reconcile_native_artifact_selection();
                    return Ok(true);
                }
            }
        } else {
            model
        };
        let authority = NativeSelectionResolution::capture_shared(model.clone())
            .map_err(|e| anyhow::anyhow!("Selection source unavailable: {e:?}"))?;
        let reconcile = if let (Some(previous), SelectionTarget::Native(view)) =
            (&self.native_selection, &self.workspace().selection)
        {
            Some(
                if is_artifact(&view.subject) {
                    datum_gui_viewport::selection_lifetime::reconcile_selection(
                        &view.subject,
                        view.project,
                        &WorkspaceSelectionAuthority {
                            native: &authority,
                            model: &model,
                            workspace: self.workspace(),
                        },
                    )
                } else {
                    datum_gui_viewport::selection_lifetime::reconcile_native_selection(
                        &view.subject,
                        view.project,
                        previous.lineage.as_ref().unwrap_or(&previous.authority),
                        &authority,
                    )
                }
                .map_err(|e| anyhow::anyhow!("Selection revision unavailable: {e:?}")),
            )
        } else {
            None
        };
        let reconcile = match reconcile.transpose() {
            Ok(value) => value,
            Err(error) => {
                if let SelectionTarget::Native(view) = &mut self.session.workspace_mut().selection
                    && is_artifact(&view.subject)
                {
                    view.stale = true;
                }
                return Err(error);
            }
        };
        // Capture/refuse atomically before replacing the previous complete basis.
        if let Some(reconcile) = reconcile {
            if matches!(
                reconcile.state,
                datum_gui_viewport::selection_lifetime::SelectionReconciliationState::Suspended { .. }
            ) {
                self.selection_notice(reconcile.state.explanation().unwrap());
                if let SelectionTarget::Native(view) = &mut self.session.workspace_mut().selection {
                    view.stale = true;
                    view.board_keys.clear();
                    view.schematic_keys.clear();
                }
                let previous = self.native_selection.take().unwrap();
                self.native_selection = Some(NativeSelectionSession {
                    model,
                    authority: Arc::new(authority),
                    last_click: None,
                    region_bases: Default::default(),
                    binding_bases: Default::default(),
                    lineage: Some(previous.lineage.unwrap_or(previous.authority)),
                });
                self.refresh_selection_accessibility();
                return Ok(true);
            }
            let mut artifact_dissolved = reconcile.dissolved
                && matches!(&self.workspace().selection, SelectionTarget::Native(prior) if is_artifact(&prior.subject));
            let state = self.workspace();
            let mut view =
                build_workspace_selection_view(&model, &authority, reconcile.subject, state)
                    .map_err(|e| anyhow::anyhow!("Selection projection unavailable: {e:?}"))?;
            if let SelectionTarget::Native(previous) = &state.selection {
                if datum_gui_protocol::selection_artifacts::artifact_producer_changed(
                    previous, &view,
                ) {
                    view = build_workspace_selection_view(
                        &model,
                        &authority,
                        SelectionSubject::None,
                        state,
                    )
                    .map_err(|e| anyhow::anyhow!("Selection projection unavailable: {e:?}"))?;
                    artifact_dissolved = true;
                }
                view.scope = previous
                    .scope
                    .filter(|class| view.members.iter().any(|id| id.class == *class));
            }
            self.session.workspace_mut().selection =
                native_edit_selection::target_after_reconciliation(
                    view,
                    reconcile.dropped,
                    reconcile.state.explanation(),
                );
            if artifact_dissolved {
                self.log_console_echo(
                    ConsoleFeedbackSource::Selection,
                    "Producing artifact invalidated its selected identity; selection cleared",
                );
            }
        }
        self.native_selection = Some(NativeSelectionSession {
            model,
            authority: Arc::new(authority),
            last_click: None,
            region_bases: Default::default(),
            binding_bases: Default::default(),
            lineage: None,
        });
        self.refresh_selection_accessibility();
        Ok(true)
    }
    pub(super) fn selection_notice(&mut self, message: String) {
        if let SelectionTarget::Native(view) = &mut self.session.workspace_mut().selection {
            view.notice = Some(message.clone());
        }
        self.refresh_selection_accessibility();
        self.log_console_refusal(ConsoleFeedbackSource::Selection, message);
    }
    pub(super) fn acquire_native_key(
        &mut self,
        key: &str,
        surface: SceneSurface,
        point: Option<PointNm>,
    ) -> Option<bool> {
        let basis = match self.native_binding_basis(
            surface,
            (surface == SceneSurface::Schematic).then_some(self.workspace().ui.layout.focused),
        ) {
            Ok(Some(basis)) => basis,
            Ok(None) => return None,
            Err(error) => {
                self.selection_notice(error.to_string());
                return Some(true);
            }
        };
        self.acquire_native_key_from_basis(key, point, &basis)
    }
    /// Hit qualification and acquisition within one synchronous action use the
    /// same freshly resolved source. Direct-key entry resolves before calling.
    pub(super) fn acquire_native_key_from_basis(
        &mut self,
        key: &str,
        point: Option<PointNm>,
        basis: &runtime_selection_hit::BindingBasis,
    ) -> Option<bool> {
        if self.modifiers.shift_key() && self.modifiers.control_key() {
            return Some(true);
        }
        let Some(binding) = basis.bindings.get(key) else {
            self.selection_notice(
                "This source has no authoritative workspace selection identity".into(),
            );
            return Some(true);
        };
        if !binding.eligible(&self.workspace().ui.filters) {
            return Some(true);
        }
        let id = binding.acquired.clone();
        let mode = if self.modifiers.control_key() {
            AcquisitionMode::Remove
        } else if self.modifiers.shift_key() {
            AcquisitionMode::Add
        } else {
            AcquisitionMode::Replace
        };
        let candidate = None;
        if mode == AcquisitionMode::Replace {
            let screen = self.last_cursor_pos.unwrap_or((0.0, 0.0));
            let native = self.native_selection.as_mut().unwrap();
            let now = std::time::Instant::now();
            let depth = native
                .last_click
                .as_ref()
                .filter(|(previous, old_screen, at, _)| {
                    previous == &id
                        && (screen.0 - old_screen.0).hypot(screen.1 - old_screen.1) < 4.0
                        && now.duration_since(*at) < std::time::Duration::from_millis(500)
                })
                .map(|(_, _, _, d)| (*d + 1).min(3))
                .unwrap_or(1);
            native.last_click = Some((id.clone(), screen, now, depth));
            if depth == 2 && id.class == datum_gui_protocol::AuthoredSelectionClass::SheetInstance {
                native.last_click = None;
                return Some(self.descend_schematic_instance(&id));
            }
            if depth == 2 && id.class == datum_gui_protocol::AuthoredSelectionClass::Symbol {
                native.last_click = None;
                self.publish_native_acquisition(
                    [id].into_iter().collect(),
                    mode,
                    AcquisitionEntry::Individual,
                    None,
                );
                return Some(self.begin_component_properties());
            }
            if depth >= 2 && id.can_originate_run() {
                let request = crate::runtime_selection_run::Request {
                    model: native.model.clone(),
                    origin: id.clone(),
                    point: point.map(|p| eda_engine::ir::geometry::Point::new(p.x, p.y)),
                    depth,
                    inputs: Arc::new(crate::runtime_selection_run::ProjectionInputs::capture(
                        self.workspace(),
                    )),
                };
                if let Err(error) = self.selection_run.schedule(request) {
                    self.selection_notice(error);
                }
                return Some(true);
            }
        } else {
            self.native_selection.as_mut().unwrap().last_click = None;
        }
        Some(self.publish_native_acquisition(
            [id].into_iter().collect(),
            mode,
            AcquisitionEntry::Individual,
            candidate,
        ))
    }
    pub(super) fn publish_native_acquisition(
        &mut self,
        candidates: BTreeSet<datum_gui_protocol::AuthoredSelectionIdentity>,
        mode: AcquisitionMode,
        entry: AcquisitionEntry,
        semantic: Option<SelectionSubject>,
    ) -> bool {
        self.publish_native_acquisition_prepared(candidates, mode, entry, semantic, None)
    }
    pub(super) fn native_select_all(&mut self) -> bool {
        self.native_select_all_on(
            self.workspace().ui.layout.focused_content()
                == datum_gui_protocol::PaneContent::Schematic,
        )
    }
    pub(super) fn native_select_all_on(&mut self, schematic: bool) -> bool {
        self.cancel_native_selection_gesture();
        match self.ensure_selection_authority() {
            Ok(true) => {}
            Ok(false) => return false,
            Err(e) => {
                self.selection_notice(e.to_string());
                return true;
            }
        }
        let state = self.workspace();
        let authority = &self.native_selection.as_ref().unwrap().authority;
        let focused_scene = schematic
            .then(|| datum_gui_protocol::camera_scene_for_pane(state, state.ui.layout.focused))
            .flatten();
        if schematic && focused_scene.is_none() {
            self.selection_notice("Focused document source unavailable".into());
            return true;
        }
        if schematic
            && focused_scene.is_none_or(|scene| {
                scene.project_uuid != authority.project().to_string()
                    || scene.source_revision != authority.revision().0
                    || scene.schematic_document.as_ref().is_none_or(|document| {
                        document.project != authority.project()
                            || authority
                                .snapshot()
                                .schematic_source()
                                .is_none_or(|source| source.uuid != document.schematic)
                    })
            })
        {
            self.selection_notice(
                "Focused document is foreign, stale or unavailable; selection preserved".into(),
            );
            return true;
        }
        let root_sheet = focused_scene.and_then(|scene| scene.board_uuid.parse().ok());
        let path = focused_scene
            .and_then(|scene| scene.schematic_document.as_ref())
            .map_or(&[][..], |key| key.instance_path.as_slice());
        let candidates =
            match global::candidates_for_occurrence(authority, schematic, root_sheet, path) {
                Ok(candidates) => candidates,
                Err(error) => {
                    self.selection_notice(format!("Global selection source unavailable: {error}"));
                    return true;
                }
            };
        self.native_selection.as_mut().unwrap().last_click = None;
        self.publish_native_acquisition(
            candidates,
            AcquisitionMode::Replace,
            AcquisitionEntry::Global,
            None,
        )
    }
    pub(super) fn set_selection_scope(
        &mut self,
        scope: Option<datum_gui_protocol::AuthoredSelectionClass>,
    ) -> bool {
        let SelectionTarget::Native(view) = &mut self.session.workspace_mut().selection else {
            return false;
        };
        if scope.is_some_and(|class| !view.members.iter().any(|id| id.class == class)) {
            return false;
        }
        view.scope = scope;
        self.refresh_selection_accessibility();
        self.session
            .workspace_mut()
            .ui
            .selection_inspector
            .reset_scroll();
        self.invalidate_frame();
        true
    }
}

impl Runtime {
    pub(super) fn apply_session_result(
        &mut self,
        result: datum_gui_protocol::SessionCommandResult,
    ) -> bool {
        if !result.handled {
            return false;
        }
        let selection_changed = result
            .events
            .iter()
            .any(|event| matches!(event, SessionEvent::SelectionChanged(_)));
        for event in result.events {
            match event {
                // Shared source dependency validation owns retained reuse/history.
                SessionEvent::SceneChanged | SessionEvent::SelectionChanged(_) => {
                    self.invalidate_frame()
                }
                SessionEvent::FrameChanged => self.invalidate_frame(),
                SessionEvent::ToolChanged(_) => self.invalidate_frame(),
            }
        }
        if selection_changed {
            self.refresh_selection_accessibility();
        }
        true
    }

    pub(super) fn dispatch_session_command(&mut self, command: SessionCommand) -> bool {
        if matches!(command, SessionCommand::CancelAuthoringGesture) && self.cancel_native_move() {
            return true;
        }

        if let Some(handled) = self.dispatch_native_artifact_command(&command) {
            return handled;
        }
        let refresh = matches!(
            command,
            SessionCommand::ToggleLayerVisibility(_) | SessionCommand::ToggleShowAuthored
        );
        let result = self.session.apply(command);
        if refresh {
            self.refresh_native_selection_projection();
        }
        self.apply_session_result(result)
    }
}

impl Runtime {
    pub(super) fn refresh_native_selection_projection(&mut self) {
        let (Some(native), SelectionTarget::Native(previous)) =
            (&self.native_selection, &self.workspace().selection)
        else {
            return;
        };
        if previous.stale {
            return;
        }
        let state = self.workspace();
        match build_workspace_selection_view(
            &native.model,
            &native.authority,
            previous.subject.clone(),
            state,
        ) {
            Ok(mut view) => {
                view.scope = previous.scope;
                view.notice = previous.notice.clone();
                view.dropped = previous.dropped.clone();
                self.session.workspace_mut().selection = SelectionTarget::Native(Box::new(view));
            }
            Err(error) => {
                self.selection_notice(format!("Selection projection unavailable: {error:?}"))
            }
        }
        self.refresh_selection_accessibility();
    }
}

#[cfg(test)]
#[path = "runtime_selection_metadata_tests.rs"]
mod metadata_tests;
