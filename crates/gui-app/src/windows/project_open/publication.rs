use super::*;

impl Runtime {
    pub(crate) fn poll_project_open(&mut self) -> bool {
        let result = match self
            .project_open
            .pending
            .as_ref()
            .map(|receiver| receiver.try_recv())
        {
            Some(Ok(result)) => result,
            Some(Err(mpsc::TryRecvError::Disconnected)) => {
                Err("Open Project worker disconnected".into())
            }
            _ => return false,
        };
        self.project_open.pending = None;
        let dialog = &mut self.session.workspace_mut().ui.project_open;
        dialog.busy = false;
        dialog.copy_pending = false;
        let result = result.and_then(|outcome| match outcome {
            OpenOutcome::MissingRecent(reason) => {
                self.log_console_echo(ConsoleFeedbackSource::Viewport, reason.clone());
                self.fail_recent_open(reason, true);
                Ok(())
            }
            OpenOutcome::Copied(receipt) => {
                self.log_console_echo(
                    ConsoleFeedbackSource::Viewport,
                    format!("Created upgraded copy at {}", receipt.path.display()),
                );
                self.open_created_destination(receipt.path.clone(), Some(receipt));
                Ok(())
            }
            OpenOutcome::Recovery(basis, version) => {
                self.folder_browser.cancel();
                let ui = &mut self.session.workspace_mut().ui;
                ui.recent_open = None;
                ui.project_open.open = true;
                ui.project_open.directory = basis.root.display().to_string();
                ui.project_open.upgrade_choice = false;
                ui.project_open.recovery_choice = true;
                ui.project_open.refusal = version.remaining_after(&basis.model).is_none().then(||
                    "The saved Project changed after this recovery copy was captured. Open saved to continue. Datum will retain the recovery copy for separate restoration.".into()
                );
                ui.project_open.focus = ProjectOpenFocus::Open;
                self.project_open.choice = Some(basis);
                self.project_open.recovery = Some(version);
                Ok(())
            }
            OpenOutcome::Choice(basis) => {
                self.folder_browser.cancel();
                let ui = &mut self.session.workspace_mut().ui;
                ui.recent_open = None;
                let dialog = &mut ui.project_open;
                dialog.open = true;
                dialog.directory = basis.root.display().to_string();
                dialog.upgrade_choice = true;
                dialog.focus = ProjectOpenFocus::Open;
                self.project_open.choice = Some(basis);
                Ok(())
            }
            OpenOutcome::Ready(answer) => self
                .publish_project_open(*answer)
                .map_err(|e| format!("{e:#}")),
        });
        if let Err(reason) = result {
            self.refuse_project_open(reason);
        }
        if self.workspace().ui.project_open.open
            && !self.workspace().ui.project_open.offers_choice()
        {
            self.refresh_folder_browser();
        } else {
            self.folder_browser.cancel();
        }
        self.invalidate_frame();
        true
    }

    fn publish_project_open(&mut self, answer: Answer) -> Result<()> {
        let active = self.workspace().ui.project_open.open
            || matches!(
                self.workspace().ui.recent_open,
                Some(RecentOpenState::Opening { .. })
            );
        if self.workspace().project_unopened {
            anyhow::ensure!(
                active
                    && answer.ticket == self.project_open.generation
                    && answer
                        .origin
                        .matches_unopened(self.project_open.session_generation),
                "Open Project origin changed; retry Open"
            );
            anyhow::ensure!(
                !self.native_edit.pending() && !self.check_work.pending(),
                "Current Project edit became busy; retry Open"
            );
        } else {
            let root = &self
                .workspace()
                .backing
                .as_ref()
                .context("Current Project backing unavailable")?
                .request
                .project_root;
            validate_publication_origin(
                &answer.origin,
                root,
                self.project_open.session_generation,
                answer.ticket,
                self.project_open.generation,
                active,
                self.native_edit.pending() || self.check_work.pending(),
            )?;
        }
        anyhow::ensure!(
            self.origin_working_generation()? == answer.origin_working_generation,
            "Current Project was edited while opening its replacement. Retry Open to keep or discard those edits."
        );
        anyhow::ensure!(
            !self.native_edit.checkpoint_unsettled(),
            "The current Project has a pending or unconfirmed Save. Confirm its Save before switching Projects."
        );
        self.terminal_sessions.project_terminal_ready_to_publish()?;
        if self.has_session_recovery() {
            self.discard_working_recovery()?;
        }
        if let Some(backing) = &self.workspace().backing {
            let root = backing.request.project_root.clone();
            let origin_workspace = self.workspace().clone();
            self.terminal_sessions
                .remember_project_workspace(&root, &origin_workspace);
        }
        let opened_root = answer.prepared.root.clone();
        let mut workspace = answer.prepared.workspace;
        // Global preferences are application-owned; all Project consumers and
        // project preferences come from the newly prepared source.
        workspace.ui.global_preferences = self.workspace().ui.global_preferences.clone();
        workspace.ui.recent_projects = self.workspace().ui.recent_projects.clone();
        // Dock presentation belongs to the running application, not the
        // destination Project's prepared/default workspace.
        workspace.ui.active_dock_tab = self.workspace().ui.active_dock_tab;
        workspace.ui.dock_height_px = self.workspace().ui.dock_height_px;
        workspace.ui.terminal_maximized = self.workspace().ui.terminal_maximized;
        self.terminal_sessions.publish_project_terminal(
            answer.terminal,
            &mut self.session.workspace_mut().ui.terminal,
        )?;
        workspace.ui.terminal = self.workspace().ui.terminal.clone();
        self.cancel_native_selection_gesture();
        self.selection_run.invalidate_project();
        self.native_edit.reset_project();
        self.recovery_work.restored_from = answer.recovered_from;
        if let Some(design) = answer.working {
            workspace.working_dirty = design.is_dirty();
            let handle = self
                .native_edit
                .working
                .as_ref()
                .context("Recovery session unavailable")?;
            *handle
                .lock()
                .map_err(|_| anyhow::anyhow!("Recovery session poisoned"))? = Some(design);
        }
        self.schematic_navigation = Default::default();
        self.native_selection = answer.selection;
        self.selection_read_cache = Default::default();
        self.selection_gesture = None;
        self.selection_evaluation = None;
        self.selection_tick = None;
        self.selection_release_suppressed = false;
        self.pan_gesture = Default::default();
        self.divider_drag = None;
        self.dock_drag_active = false;
        self.terminal_tab_drag = None;
        self.terminal_tab_drag_release_suppressed = false;
        self.terminal_split_drag = None;
        self.terminal_text_selection_drag = None;
        self.terminal_mouse_button = None;
        // The pointer belongs to this window, not the opened Project. Keep its
        // position so a stationary click can hit the newly presented chrome;
        // CursorLeft still clears it when the pointer actually leaves.
        self.presented_hits.clear();
        self.presented_console_layout = None;
        self.menu_keys = Default::default();
        self.project_preferences =
            project_preferences_runtime::ProjectPreferencesCoordinator::new();
        self.project_preferences_raise_requested = false;
        self.terminal_production_refresh_pending = false;
        self.terminal_workspace_refresh_pending = false;
        self.terminal_production_refresh_due = None;
        self.terminal_production_refresh_attempts = 0;
        self.pending_terminal_clipboard_write = None;
        self.camera = CameraState::fit_to_bounds(&workspace.scene.bounds);
        self.pane_cameras.reset(
            workspace.ui.layout.focused,
            workspace.ui.layout.focused_content(),
            self.camera,
        );
        workspace.ui.focus = ApplicationFocus::Editor(workspace.ui.layout.focused);
        self.session = LiveDesignSession::new(workspace);
        self.terminal_launch_context = Some(answer.context);
        self.project_open.choice = None;
        self.project_open.recovery = None;
        let upgrade_warning = self
            .project_open
            .copied
            .take()
            .and_then(|receipt| receipt.warning);
        self.project_open.session_generation = self.project_open.session_generation.wrapping_add(1);
        // Release publication admission before the read-only companion starts.
        drop(answer._admission);
        self.native_edit.prepare_read(
            opened_root.clone(),
            self.workspace().scene.project_uuid.clone(),
            self.project_open.session_generation,
        );
        self.render_sources = Default::default();
        self.sync_terminal_tabs();
        self.resize_terminal_to_dock();
        let message = format!(
            "Opened Project {} at {}",
            self.workspace().scene.project_name,
            opened_root.display()
        );
        append_gui_diagnostic_line(format!(
            "{message}; project_id={}; session_generation={}; focus={:?}",
            self.workspace().scene.project_uuid,
            self.project_open.session_generation,
            self.application_focus()
        ));
        self.log_console_echo(ConsoleFeedbackSource::Viewport, message);
        if let Some(warning) = upgrade_warning {
            append_gui_diagnostic_line(warning.clone());
            self.log_console_echo(ConsoleFeedbackSource::Viewport, warning);
        }
        self.remember_opened_project();
        Ok(())
    }
}

// Publication qualification is shared by the ordinary worker answer consumer
// and focused copied-root/late-answer controls. No prepared answer can retarget
// its origin or overwrite a canonical write that became busy meanwhile.
fn validate_publication_origin(
    origin: &ProjectOpenOrigin,
    root: &std::path::Path,
    session_generation: u64,
    ticket: u64,
    current_ticket: u64,
    open: bool,
    write_pending: bool,
) -> Result<()> {
    anyhow::ensure!(
        open && ticket == current_ticket && origin.matches(root, session_generation),
        "Open Project origin changed; retry Open"
    );
    anyhow::ensure!(
        !write_pending,
        "Current Project edit became busy; retry Open"
    );
    Ok(())
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

#[cfg(test)]
#[path = "handoff_tests.rs"]
mod handoff_tests;
