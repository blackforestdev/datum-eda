use anyhow::Result;
use datum_gui_protocol::{
    LiveDesignSession, load_board_editor_workspace_state, load_live_workspace_state,
    refresh_check_run_review_state, refresh_production_status, refresh_source_shard_status,
};
use std::time::{Duration, Instant};
use winit::event_loop::ActiveEventLoop;

use super::{App, Runtime};

const TERMINAL_PRODUCTION_REFRESH_DELAY: Duration = Duration::from_millis(500);
const TERMINAL_PRODUCTION_REFRESH_RETRY_LIMIT: u8 = 8;

pub(super) enum ProductionStatusRefresh {
    Changed,
    Unchanged,
}

pub(super) fn refresh_after_terminal_output(
    session: &mut LiveDesignSession,
    production_pending: &mut bool,
    workspace_pending: &mut bool,
    include_review: bool,
) -> Result<ProductionStatusRefresh> {
    if !*production_pending && !*workspace_pending {
        return Ok(ProductionStatusRefresh::Unchanged);
    }
    let Some(backing) = session.workspace().backing.clone() else {
        *production_pending = false;
        *workspace_pending = false;
        return Ok(ProductionStatusRefresh::Unchanged);
    };
    if *workspace_pending {
        return refresh_workspace_after_terminal_output(
            session,
            production_pending,
            workspace_pending,
            include_review,
            &backing.request,
        );
    }
    let next_production = refresh_production_status(&backing.request)?;
    let next_checks = refresh_check_run_review_state(&backing.request)?;
    let next_source_shards = refresh_source_shard_status(&backing.request)?;
    let before = session.workspace();
    if next_production == before.production
        && next_checks == before.checks
        && next_source_shards == before.source_shards
    {
        return Ok(ProductionStatusRefresh::Unchanged);
    }
    let workspace = session.workspace_mut();
    workspace.production = next_production;
    workspace.checks = next_checks;
    workspace.source_shards = next_source_shards;
    *production_pending = false;
    Ok(ProductionStatusRefresh::Changed)
}

fn refresh_workspace_after_terminal_output(
    session: &mut LiveDesignSession,
    production_pending: &mut bool,
    workspace_pending: &mut bool,
    include_review: bool,
    request: &datum_gui_protocol::LiveReviewRequest,
) -> Result<ProductionStatusRefresh> {
    let mut next = if include_review {
        load_live_workspace_state(request)?
    } else {
        load_board_editor_workspace_state(request)?
    };
    let before = session.workspace();
    next.ui.layout = before.ui.layout.clone();
    if let Some(model) = next.library.basis.as_ref() {
        next.schematic_documents.restore_views(
            &before.schematic_documents.navigation(),
            &next.ui.layout,
            &request.project_root,
            model,
        )?;
    }
    if next.board_edge_warnings == before.board_edge_warnings
        && next.scene == before.scene
        && next.schematic_scene == before.schematic_scene
        && next.review == before.review
        && next.production == before.production
        && next.checks == before.checks
        && next.source_shards == before.source_shards
        && next.supervision == before.supervision
    {
        return Ok(ProductionStatusRefresh::Unchanged);
    }
    let workspace = session.workspace_mut();
    workspace.board_edge_warnings = next.board_edge_warnings;
    workspace.scene = next.scene;
    workspace.schematic_scene = next.schematic_scene;
    workspace.schematic_documents = next.schematic_documents;
    workspace.schematic_authoring = next.schematic_authoring;
    let mut library = next.library;
    library.kind = workspace.library.kind;
    library.resolution = workspace.library.resolution.clone();
    library.configuration = workspace.library.configuration.clone();
    library.search = workspace.library.search.clone();
    library.result_offset = workspace.library.result_offset;
    workspace.library = library;
    workspace.review = next.review;
    workspace.production = next.production;
    workspace.source_shards = next.source_shards;
    workspace.checks = next.checks;
    workspace.ui.console_journal.reconcile(
        &next.supervision.journal.projection,
        next.supervision.journal.applied_transaction_count,
    );
    workspace.supervision = next.supervision;
    workspace.active_review_target_id = next.active_review_target_id;
    // Preserve the engine's native-write verb catalog (a build constant) across this
    // resolver-built refresh so truthful native-edit menu enablement is not reset to empty.
    if let Some(rebuilt) = next.backing.as_mut()
        && rebuilt.native_write_verbs.is_empty()
        && let Some(current) = workspace.backing.as_ref()
    {
        rebuilt.native_write_verbs = current.native_write_verbs.clone();
    }
    workspace.backing = next.backing;
    *production_pending = false;
    *workspace_pending = false;
    Ok(ProductionStatusRefresh::Changed)
}

#[path = "../terminal/terminal_output_damage.rs"]
mod terminal_output_damage;

#[path = "production_status_refresh/recent_open_feedback.rs"]
mod recent_open_feedback;

impl App {
    pub(super) fn poll_background_work(&mut self, event_loop: &ActiveEventLoop) {
        let mut changed = false;
        let mut project_open_changed = false;
        let mut browser_changed = false;
        let device_due = self.service_device_recovery();
        if let Some(runtime) = &mut self.runtime {
            let output_changed = runtime.poll_terminal_output();
            // Controlled close drains every owned terminal before exiting. Do
            // not interleave each remaining batch with another surface acquire;
            // the initial closing frame and a blocked-shutdown error still draw.
            changed |= output_changed
                && (runtime.application_shutdown_started.is_none()
                    || runtime.application_shutdown_blocked);
            changed |= runtime.poll_scheduled_production_refresh();
            changed |= runtime.poll_console_lifetime();
            changed |= runtime.poll_native_selection_tick();
            changed |= runtime.poll_native_run();
            changed |= runtime.poll_native_catalog();
            changed |= runtime.poll_native_edit();
            self.frames
                .wake_at(runtime.poll_working_recovery(Instant::now()));
            changed |= runtime.poll_library_acquisition();
            changed |= runtime.poll_library_database();
            changed |= runtime.poll_check_job();
            runtime.continue_working_close();
            browser_changed = runtime.poll_folder_browser();
            project_open_changed = runtime.poll_project_open();
            changed |= project_open_changed;
            let (feedback_changed, next_tick) =
                runtime.advance_recent_open_feedback(Instant::now());
            changed |= feedback_changed;
            self.frames.wake_at(next_tick);
            self.frames.wake_at(runtime.selection_tick);
            if runtime.application_terminal_shutdown_complete() {
                event_loop.exit();
                return;
            }
            changed |= runtime.poll_application_terminal_shutdown();
            self.frames.wake_at(runtime.next_production_refresh_due());
            self.frames.wake_at(runtime.next_console_refresh_due());
            self.frames
                .wake_at(runtime.next_application_terminal_shutdown_due());
        }
        if project_open_changed {
            if let Err(error) = self.sync_owned_product_windows(event_loop) {
                super::fatal_gui_error(event_loop, "synchronize Open Project window", error);
            }
            self.request_dialog_key_redraw(
                crate::global_preferences_window::DialogInputOutcome::Workspace,
                crate::native_frame_adapters::OwnedHost::Form,
            );
        } else if browser_changed {
            self.request_dialog_key_redraw(
                browser_completion_outcome(changed),
                crate::native_frame_adapters::OwnedHost::Form,
            );
        } else if changed {
            self.request_workspace_redraw();
        }
        let queue_due = self.service_native_queue_progress();
        self.frames.wake_at(queue_due);
        if let Some(runtime) = &mut self.runtime {
            match runtime
                .native_content
                .service(&runtime.device, runtime.device_health.failed())
            {
                Ok(due) => self.frames.wake_at(due),
                Err(error) => {
                    super::fatal_gui_error(event_loop, "native content observation", error)
                }
            }
        }
        let surface_due = self.service_surface_retries();
        self.frames.wake_at(surface_due);
        match self.service_gpu_measurements() {
            Ok(due) => self.frames.wake_at(due),
            Err(err) => {
                self.preserve_measurement_failure();
                super::fatal_gui_error(event_loop, "GPU measurement incomplete", err)
            }
        }
        self.frames.wake_at(device_due);
    }
}

impl Runtime {
    fn console_is_inspected(&self) -> bool {
        let console = &self.workspace().ui.console;
        if console.visible_latest().is_none() && !console.history_expanded() {
            return false;
        }
        let Some((x, y)) = self.last_cursor_pos else {
            return false;
        };
        self.presented_console_layout.is_some_and(|layout| {
            layout.strip.contains(x, y)
                || layout
                    .history_panel
                    .is_some_and(|history| history.contains(x, y))
        })
    }

    pub(super) fn poll_console_lifetime(&mut self) -> bool {
        let inspected = self.console_is_inspected();
        let changed = self
            .session
            .workspace_mut()
            .ui
            .console
            .advance_visibility(crate::console_feedback::occurred_unix_ms(), inspected);
        if changed {
            self.invalidate_frame();
        }
        changed
    }

    pub(super) fn next_console_refresh_due(&self) -> Option<Instant> {
        self.workspace()
            .ui
            .console
            .remaining_auto_hide_ms()
            .map(|remaining| Instant::now() + Duration::from_millis(remaining.max(1)))
    }

    pub(super) fn mark_terminal_workspace_refresh_pending(&mut self) {
        if self.workspace().project_unopened
            || self
                .terminal_sessions
                .active_origin_context()
                .is_some_and(|origin| origin.project_root.is_none())
        {
            return;
        }
        if self
            .terminal_sessions
            .active_origin_context()
            .is_some_and(|origin| {
                !self
                    .terminal_launch_context
                    .as_ref()
                    .is_some_and(|current| origin.project_root == current.project_root)
            })
        {
            return;
        }
        self.schedule_workspace_refresh();
    }

    pub(super) fn schedule_workspace_refresh(&mut self) {
        self.terminal_workspace_refresh_pending = true;
        self.terminal_production_refresh_attempts = 0;
        self.terminal_production_refresh_due =
            Some(Instant::now() + TERMINAL_PRODUCTION_REFRESH_DELAY);
    }

    pub(super) fn next_production_refresh_due(&self) -> Option<Instant> {
        if self.terminal_production_refresh_pending || self.terminal_workspace_refresh_pending {
            self.terminal_production_refresh_due
        } else {
            None
        }
    }

    pub(super) fn poll_scheduled_production_refresh(&mut self) -> bool {
        let Some(due) = self.next_production_refresh_due() else {
            return false;
        };
        if Instant::now() < due {
            return false;
        }
        if self.native_edit.working.is_some() && !self.workspace().project_unopened {
            // Detached terminal commands operate on saved files. Only the
            // working engine can publish the model displayed by attached panes.
            self.terminal_production_refresh_pending = false;
            self.terminal_workspace_refresh_pending = false;
            self.terminal_production_refresh_due = None;
            self.terminal_production_refresh_attempts = 0;
            return false;
        }
        self.terminal_production_refresh_attempts =
            self.terminal_production_refresh_attempts.saturating_add(1);
        match refresh_after_terminal_output(
            &mut self.session,
            &mut self.terminal_production_refresh_pending,
            &mut self.terminal_workspace_refresh_pending,
            self.workspace_include_review,
        ) {
            Ok(ProductionStatusRefresh::Changed) => {
                if let Err(error) = self.ensure_selection_authority() {
                    self.selection_notice(error.to_string());
                }
                self.terminal_production_refresh_due = None;
                self.terminal_production_refresh_attempts = 0;
                self.invalidate_scene();
                true
            }
            Ok(ProductionStatusRefresh::Unchanged) => {
                if self.terminal_production_refresh_attempts
                    >= TERMINAL_PRODUCTION_REFRESH_RETRY_LIMIT
                {
                    self.terminal_production_refresh_pending = false;
                    self.terminal_workspace_refresh_pending = false;
                    self.terminal_production_refresh_due = None;
                    self.terminal_production_refresh_attempts = 0;
                } else {
                    self.terminal_production_refresh_due =
                        Some(Instant::now() + TERMINAL_PRODUCTION_REFRESH_DELAY);
                }
                false
            }
            Err(err) => {
                self.terminal_production_refresh_pending = false;
                self.terminal_workspace_refresh_pending = false;
                self.terminal_production_refresh_due = None;
                self.terminal_production_refresh_attempts = 0;
                self.session.workspace_mut().production.latest_status =
                    Some(format!("production status refresh failed: {err}"));
                self.invalidate_frame();
                true
            }
        }
    }

    pub(super) fn poll_terminal_output(&mut self) -> bool {
        self.terminal_sessions.prune_project_origins();
        if !self
            .terminal_sessions
            .begin_output_poll(self.application_shutdown_started.is_some())
        {
            return false;
        }
        let strip = terminal_output_damage::ClosedStrip::capture(
            self.workspace().ui.active_dock_tab.is_some(),
            &self.workspace().ui.terminal,
        );
        let spawn_notices = self
            .terminal_sessions
            .complete_pending_spawns(&mut self.session.workspace_mut().ui.terminal);
        let spawned = !spawn_notices.is_empty();
        if spawned && let Some(started) = self.application_shutdown_started {
            self.terminal_sessions.terminate_all_by(
                started + Duration::from_millis(crate::terminal_transport::GLOBAL_SHUTDOWN_MS),
            );
        }
        let report = self
            .terminal_sessions
            .drain_all(&mut self.session.workspace_mut().ui.terminal);
        let restarted = if let Some(context) = &self.terminal_launch_context {
            self.terminal_sessions
                .complete_pending_restarts(&mut self.session.workspace_mut().ui.terminal, context)
                .unwrap_or_else(|error| {
                    self.log_terminal_event(format!("terminal restart completion failed: {error}"));
                    false
                })
        } else {
            false
        };
        if report.events == 0
            && !restarted
            && !spawned
            && !report.tabs_changed
            && !report.active_projection_changed
            && report.notices.is_empty()
        {
            return false;
        }
        if restarted {
            self.log_terminal_event("terminal session restarted after verified teardown");
        }
        for request in report.clipboard_requests {
            self.handle_terminal_clipboard_write_request(request);
        }
        for notification in report.notifications {
            self.handle_terminal_notification(notification);
        }
        for notice in spawn_notices {
            self.log_terminal_event(notice);
        }
        if (self.terminal_production_refresh_pending || self.terminal_workspace_refresh_pending)
            && self.terminal_production_refresh_due.is_none()
        {
            self.terminal_production_refresh_due =
                Some(Instant::now() + TERMINAL_PRODUCTION_REFRESH_DELAY);
        }
        for notice in report.notices {
            self.log_terminal_event(notice);
        }
        if report.tabs_changed || spawned {
            self.sync_terminal_tabs();
        }
        if spawned {
            self.resize_terminal_to_dock();
            self.invalidate_frame();
        }
        if report.active_projection_changed && self.workspace().ui.terminal.search.active {
            self.maintain_terminal_search_after_output();
        }
        self.refresh_terminal_activity_summary();
        if report.active_projection_changed {
            self.invalidate_frame();
        }
        self.refresh_terminal_accessibility();
        strip.is_none_or(|before| {
            !before.unchanged(
                self.workspace().ui.active_dock_tab.is_some(),
                &self.workspace().ui.terminal,
            )
        })
    }
}

// A scan wake may also drain the terminal's final output batch. Workspace means
// both Main and this dialog; Dialog alone must be reserved for scan-only work.
fn browser_completion_outcome(
    workspace_changed: bool,
) -> crate::global_preferences_window::DialogInputOutcome {
    use crate::global_preferences_window::DialogInputOutcome;
    if workspace_changed {
        DialogInputOutcome::Workspace
    } else {
        DialogInputOutcome::Dialog
    }
}

#[cfg(test)]
mod browser_damage_tests {
    use super::*;
    #[test]
    fn folder_browser_completion_retains_simultaneous_terminal_damage() {
        use crate::global_preferences_window::DialogInputOutcome;
        assert_eq!(
            browser_completion_outcome(true),
            DialogInputOutcome::Workspace
        );
        assert_eq!(
            browser_completion_outcome(false),
            DialogInputOutcome::Dialog
        );
    }
}
