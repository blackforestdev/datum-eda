use crate::{
    terminal_activity_snapshot::TerminalActivitySummaryCache,
    terminal_context::{
        TerminalContext, read_session_created_unix_ms, unix_time_ms, write_terminal_context_files,
    },
    terminal_core_adapter::TerminalCoreSessionAdapter,
    terminal_process::spawn_terminal_process,
    terminal_session_context::{TerminalSessionContextSummary, dock_tab_name, workspace_tool_name},
    terminal_session_events::record_terminal_lifecycle_event,
    terminal_transport::{MAX_LIVE_SESSIONS, TerminalTransportSession, TerminalWakeGate},
};
use anyhow::Result;
use datum_gui_protocol::{
    CheckRunReviewState, DatumCursorContext, DatumProjectionContext, DatumSceneBoundsContext,
    DatumSelectionContext, DatumToolSessionLifecycle, ProductionStatus, ReviewWorkspaceState,
    TerminalLaneState,
};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc::Receiver};
use winit::event_loop::EventLoopProxy;

pub(super) use crate::terminal_transport::TerminalTransportEvent as TerminalEvent;
pub(super) use lifecycle_context::{mark_terminal_session_exit, mark_terminal_session_lifecycle};

pub(super) struct TerminalSession {
    transport: TerminalTransportSession,
    pub(super) context_path: PathBuf,
    pub(super) latest_context_path: PathBuf,
    pub(super) session_path: PathBuf,
    pub(super) session_id: String,
    pub(super) context_id: String,
    pub(super) terminal_profile: crate::terminal_profile::TerminalLaunchProfile,
    pub(super) launch_directory: PathBuf,
    pub(super) unbound_runtime:
        Option<std::sync::Arc<crate::terminal_process::unbound::UnboundRuntime>>,
    pub(super) active_execution_id: Arc<Mutex<Option<String>>>,
    /// Byte offset of the next unscanned event-log line for the
    /// command-finished check (terminal performance slice): the log is
    /// append-only, so each region is scanned at most once instead of
    /// re-reading the whole file per drained output chunk.
    pub(super) finished_scan_offset: std::cell::Cell<u64>,
}

pub(super) struct TerminalSessionRegistry {
    sessions: Vec<TerminalSessionSlot>,
    terminal_tabs: Vec<datum_gui_protocol::TerminalTabLayout>,
    pending_spawns: Vec<PendingTerminalSpawn>,
    active_pending_id: Option<String>,
    active_index: usize,
    next_session_ordinal: usize,
    terminal_wake: TerminalWakeGate,
    next_drain_index: usize,
    next_apply_index: usize,
    projection_managed: bool,
    project_open_reservations: Arc<std::sync::atomic::AtomicUsize>,
    origin_contexts: std::collections::HashMap<String, TerminalLaunchContext>,
    origin_workspaces: std::collections::HashMap<PathBuf, Arc<ReviewWorkspaceState>>,
    rejected_project_terminals: Arc<Mutex<Vec<project_open::RejectedProjectTerminal>>>,
    next_rejected_drain_index: usize,
}

struct PendingTerminalSpawn {
    pending_id: String,
    label: String,
    result: Receiver<std::result::Result<TerminalSession, String>>,
    canceled: bool,
    placement: PendingTerminalPlacement,
}

#[derive(Clone)]
enum PendingTerminalPlacement {
    NewTab,
    Split {
        source_session_id: String,
        direction: datum_gui_protocol::TerminalSplitDirection,
    },
}

impl PendingTerminalPlacement {
    fn is_new_tab(&self) -> bool {
        matches!(self, Self::NewTab)
    }
}

struct TerminalSessionSlot {
    session: TerminalSession,
    core: TerminalCoreSessionAdapter,
    /// Dequeued bytes awaiting a budgeted core application; never bypassed by exit.
    pending_drain_output: Vec<u8>,
    label: String,
    label_is_explicit: bool,
    status: String,
    attached: bool,
    previous_session_id: Option<String>,
    restart_count: usize,
    columns: u16,
    rows: u16,
    /// Incremental activity summary/event-count over this session's event log
    /// (terminal performance slice): O(new bytes) per refresh instead of a
    /// full-log reload. Self-resets when the slot's log path changes (restart).
    activity: TerminalActivitySummaryCache,
    parked_lane: TerminalLaneState,
    disconnected_reported: bool,
    termination_failure_reported: bool,
    close_confirmation_armed: bool,
    pending_restart: bool,
    remove_when_closed: bool,
    hidden_after_close: bool,
    exact_exit_status: Option<String>,
    unread_output: bool,
    seen_bell_count: usize,
}

#[derive(Debug, Clone)]
pub(super) struct TerminalLaunchContext {
    /// Absence is an unbound session; cwd never substitutes for Project identity.
    pub(super) project_root: Option<PathBuf>,
    /// Directory inherited by the launched shell. This is intentionally
    /// separate from `project_root`, which remains Datum's stable project and
    /// context identity when a new tab follows the active shell's OSC 7 CWD.
    pub(super) launch_working_directory: PathBuf,
    pub(super) terminal_profile: crate::terminal_profile::TerminalLaunchProfile,
    pub(super) project_id: Option<String>,
    pub(super) project_name: Option<String>,
    pub(super) board_id: Option<String>,
    pub(super) board_name: Option<String>,
    pub(super) scene_id: Option<String>,
    pub(super) source_revision: Option<String>,
    pub(super) working_dirty: bool,
    pub(super) accepted_transaction_tip: Option<String>,
    pub(super) production_status: ProductionStatus,
    pub(super) source_shard_status: datum_gui_protocol::SourceShardStatusSummary,
    pub(super) check_status: CheckRunReviewState,
    pub(super) selection_context: DatumSelectionContext,
    pub(super) cursor_context: DatumCursorContext,
    pub(super) projection_context: DatumProjectionContext,
    pub(super) terminal_sessions: TerminalSessionContextSummary,
}

impl TerminalSessionRegistry {
    #[cfg_attr(not(test), allow(dead_code))]
    pub(super) fn spawn(context: &TerminalLaunchContext) -> Result<Self> {
        Self::spawn_with_proxy(context, None)
    }

    pub(super) fn spawn_with_proxy(
        context: &TerminalLaunchContext,
        terminal_event_proxy: Option<EventLoopProxy<()>>,
    ) -> Result<Self> {
        let prepared_context = context.for_spawn()?;
        let context = &prepared_context;
        let terminal_wake = TerminalWakeGate::new(terminal_event_proxy);
        let session = spawn_terminal_session_with_wake(context, terminal_wake.clone())?;
        let core = TerminalCoreSessionAdapter::new_with_profile(
            session.session_id.clone(),
            session.context_id.clone(),
            80,
            24,
            &session.terminal_profile,
        )?;
        let first_session_id = session.session_id().to_string();
        let status = session.running_status();
        Ok(Self {
            sessions: vec![TerminalSessionSlot {
                session,
                core,
                label: "shell 1".to_string(),
                label_is_explicit: false,
                status,
                attached: true,
                previous_session_id: None,
                restart_count: 0,
                columns: 80,
                rows: 24,
                activity: TerminalActivitySummaryCache::default(),
                pending_drain_output: Vec::new(),
                parked_lane: TerminalLaneState::default(),
                disconnected_reported: false,
                termination_failure_reported: false,
                close_confirmation_armed: false,
                pending_restart: false,
                remove_when_closed: false,
                hidden_after_close: false,
                exact_exit_status: None,
                unread_output: false,
                seen_bell_count: 0,
            }],
            terminal_tabs: vec![datum_gui_protocol::TerminalTabLayout::single(
                first_session_id.clone(),
            )],
            pending_spawns: Vec::new(),
            active_pending_id: None,
            active_index: 0,
            next_session_ordinal: 2,
            terminal_wake,
            next_drain_index: 0,
            next_apply_index: 0,
            projection_managed: false,
            project_open_reservations: Arc::default(),
            origin_contexts: std::collections::HashMap::from([(
                first_session_id.clone(),
                context.clone(),
            )]),
            origin_workspaces: Default::default(),
            rejected_project_terminals: Arc::default(),
            next_rejected_drain_index: 0,
        })
    }

    #[allow(dead_code)]
    pub(super) fn activate(&mut self, session_id: &str) -> Result<()> {
        let index = self
            .sessions
            .iter()
            .position(|slot| slot.session.session_id() == session_id)
            .ok_or_else(|| anyhow::anyhow!("terminal session not found: {session_id}"))?;
        if index == self.active_index {
            return Ok(());
        }
        self.active_index = index;
        Ok(())
    }

    pub(super) fn activate_with_lane(
        &mut self,
        session_id: &str,
        lane: &mut TerminalLaneState,
    ) -> Result<()> {
        if self
            .pending_spawns
            .iter()
            .any(|pending| pending.pending_id == session_id)
        {
            if self.active_pending_id.is_none() {
                self.sessions[self.active_index].seen_bell_count = lane.bell_count;
                self.sessions[self.active_index].unread_output = false;
                lane.swap_session_projection(&mut self.sessions[self.active_index].parked_lane);
            }
            self.active_pending_id = Some(session_id.to_string());
            lane.status = "starting terminal session".to_string();
            self.projection_managed = true;
            return Ok(());
        }
        let previous = self.active_index;
        let target = self
            .sessions
            .iter()
            .position(|slot| slot.session.session_id() == session_id)
            .ok_or_else(|| anyhow::anyhow!("terminal session not found: {session_id}"))?;
        self.focus_terminal_session_in_tab(session_id);
        self.activate(session_id)?;
        if self.active_pending_id.take().is_some() {
            lane.swap_session_projection(&mut self.sessions[target].parked_lane);
        } else if target != previous {
            self.sessions[previous].seen_bell_count = lane.bell_count;
            self.sessions[previous].unread_output = false;
            lane.swap_session_projection(&mut self.sessions[previous].parked_lane);
            lane.swap_session_projection(&mut self.sessions[target].parked_lane);
        }
        self.sessions[target].seen_bell_count = lane.bell_count;
        self.sessions[target].unread_output = false;
        self.projection_managed = true;
        Ok(())
    }

    #[allow(dead_code)]
    pub(super) fn rename(&mut self, session_id: &str, label: impl Into<String>) -> Result<()> {
        let slot = self
            .sessions
            .iter_mut()
            .find(|slot| slot.session.session_id() == session_id)
            .ok_or_else(|| anyhow::anyhow!("terminal session not found: {session_id}"))?;
        let label = label.into();
        let trimmed = label.trim();
        if trimmed.is_empty() {
            anyhow::bail!("terminal session label must not be empty");
        }
        slot.label = trimmed.to_string();
        slot.label_is_explicit = true;
        Ok(())
    }

    pub(super) fn active(&self) -> &TerminalSession {
        &self.sessions[self.active_index].session
    }

    pub(super) fn active_attached(&self) -> bool {
        self.active_pending_id.is_none()
            && self
                .sessions
                .get(self.active_index)
                .is_some_and(|slot| slot.attached)
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub(super) fn active_core_mut(&mut self) -> &mut TerminalCoreSessionAdapter {
        &mut self.sessions[self.active_index].core
    }

    pub(super) fn restart_active(
        &mut self,
        state: &mut TerminalLaneState,
        context: &TerminalLaunchContext,
    ) -> Result<()> {
        if self.active_pending_id.is_some() {
            anyhow::bail!("terminal session is still starting");
        }
        let phase = self.sessions[self.active_index]
            .session
            .shutdown_snapshot()
            .map(|snapshot| snapshot.phase);
        if phase != Some(crate::terminal_transport::ShutdownPhase::Closed)
            || !self.sessions[self.active_index]
                .session
                .presentation_complete()
        {
            let slot = &mut self.sessions[self.active_index];
            slot.pending_restart = true;
            return terminate_terminal_session(&slot.session, state);
        }
        let previous_id = self.sessions[self.active_index]
            .session
            .session_id()
            .to_string();
        let restart_origin = self.restart_origin(&previous_id, context);
        Self::replace_slot_session(
            &mut self.sessions[self.active_index],
            state,
            &restart_origin,
            self.terminal_wake.clone(),
        )?;
        let replacement_id = self.sessions[self.active_index]
            .session
            .session_id()
            .to_string();
        self.transfer_restart_origin(&previous_id, &replacement_id, restart_origin);
        self.replace_terminal_session_identity(&previous_id, &replacement_id);
        Ok(())
    }

    fn replace_slot_session(
        slot: &mut TerminalSessionSlot,
        state: &mut TerminalLaneState,
        context: &TerminalLaunchContext,
        terminal_wake: TerminalWakeGate,
    ) -> Result<()> {
        let previous_session_id = slot.session.session_id().to_string();
        let restart_context = context_for_terminal_restart(&slot.session, context);
        restart_terminal_session(&mut slot.session, state, &restart_context, terminal_wake)?;
        slot.core = TerminalCoreSessionAdapter::new_with_profile(
            slot.session.session_id.clone(),
            slot.session.context_id.clone(),
            slot.columns,
            slot.rows,
            &slot.session.terminal_profile,
        )?;
        slot.status = state.status.clone();
        slot.attached = true;
        slot.previous_session_id = Some(previous_session_id);
        slot.restart_count += 1;
        slot.pending_restart = false;
        slot.remove_when_closed = false;
        slot.hidden_after_close = false;
        slot.exact_exit_status = None;
        slot.unread_output = false;
        slot.seen_bell_count = state.bell_count;
        slot.session.resize(slot.columns, slot.rows)?;
        Ok(())
    }

    pub(super) fn complete_pending_restarts(
        &mut self,
        state: &mut TerminalLaneState,
        context: &TerminalLaunchContext,
    ) -> Result<bool> {
        let mut changed = false;
        for index in 0..self.sessions.len() {
            let ready = self.sessions[index].pending_restart
                && self.sessions[index]
                    .session
                    .shutdown_snapshot()
                    .is_some_and(|snapshot| {
                        snapshot.phase == crate::terminal_transport::ShutdownPhase::Closed
                    })
                && self.sessions[index].session.presentation_complete();
            if !ready {
                continue;
            }
            let previous_id = self.sessions[index].session.session_id().to_string();
            let restart_origin = self.restart_origin(&previous_id, context);
            if index == self.active_index {
                Self::replace_slot_session(
                    &mut self.sessions[index],
                    state,
                    &restart_origin,
                    self.terminal_wake.clone(),
                )?;
            } else {
                let mut lane = std::mem::take(&mut self.sessions[index].parked_lane);
                Self::replace_slot_session(
                    &mut self.sessions[index],
                    &mut lane,
                    &restart_origin,
                    self.terminal_wake.clone(),
                )?;
                self.sessions[index].parked_lane = lane;
            }
            let replacement_id = self.sessions[index].session.session_id().to_string();
            self.transfer_restart_origin(&previous_id, &replacement_id, restart_origin);
            self.replace_terminal_session_identity(&previous_id, &replacement_id);
            changed = true;
        }
        if changed {
            self.sync_lane_tabs(state);
        }
        Ok(changed)
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub(super) fn active_event_log_path(&self) -> PathBuf {
        self.active().event_log_path()
    }

    pub(super) fn request_output_poll(&self) {
        self.terminal_wake.request();
    }

    pub(super) fn begin_output_poll(&self, shutting_down: bool) -> bool {
        let deferred_work = shutting_down
            || !self
                .rejected_project_terminals
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .is_empty()
            || !self.pending_spawns.is_empty()
            || self.sessions.iter().any(|slot| {
                slot.pending_restart
                    || slot.remove_when_closed
                    || !slot.pending_drain_output.is_empty()
            });
        self.terminal_wake.begin_poll(deferred_work)
    }

    /// Refresh the active session's incremental activity summary and return
    /// the formatted window — the production summary read
    /// (`Runtime::refresh_terminal_activity_summary`), O(new log bytes) per
    /// call (terminal performance slice).
    pub(super) fn active_activity_summary_lines(
        &mut self,
        max_spans: usize,
    ) -> Result<Vec<String>> {
        if self.sessions.is_empty() {
            return Ok(vec![]);
        }
        if self.active_pending_id.is_some() {
            return Ok(vec!["starting terminal session".to_string()]);
        }
        let slot = &mut self.sessions[self.active_index];
        let event_log_path = slot.session.event_log_path();
        slot.activity.refresh(&event_log_path);
        slot.activity.summary_lines(max_spans)
    }

    #[allow(dead_code)]
    pub(super) fn len(&self) -> usize {
        self.sessions.len()
    }
}

pub(super) fn context_for_terminal_restart(
    session: &TerminalSession,
    context: &TerminalLaunchContext,
) -> TerminalLaunchContext {
    let mut restart_context = context.clone();
    restart_context.terminal_profile = session.terminal_profile.clone();
    restart_context
}

fn ensure_session_capacity(live_sessions: usize) -> Result<()> {
    if live_sessions >= MAX_LIVE_SESSIONS {
        anyhow::bail!("terminal session limit reached ({MAX_LIVE_SESSIONS})");
    }
    Ok(())
}

#[path = "terminal_session/host_protection.rs"]
mod host_protection;
#[path = "terminal_session/project_open.rs"]
mod project_open;
pub(super) use project_open::PreparedProjectTerminal;

#[path = "terminal_session_drain.rs"]
mod drain;
pub(crate) use drain::{TerminalClipboardWriteRequest, TerminalNotificationRequest};
#[path = "terminal_session_interaction.rs"]
mod interaction;
#[path = "terminal_session_lifecycle.rs"]
mod lifecycle;
#[path = "terminal_session_render.rs"]
mod render;
#[path = "terminal_session_spawn.rs"]
mod spawn;

pub(super) fn terminal_launch_context_from_state(
    project_root: &Path,
    state: &ReviewWorkspaceState,
) -> TerminalLaunchContext {
    TerminalLaunchContext {
        project_root: Some(project_root.to_path_buf()),
        launch_working_directory: project_root.to_path_buf(),
        terminal_profile: crate::terminal_profile::TerminalLaunchProfile::default(),
        project_id: Some(state.scene.project_uuid.clone()),
        project_name: Some(state.scene.project_name.clone()),
        board_id: Some(state.scene.board_uuid.clone()),
        board_name: Some(state.scene.board_name.clone()),
        scene_id: Some(state.scene.scene_id.clone()),
        source_revision: Some(state.scene.source_revision.clone()),
        working_dirty: state.working_dirty,
        accepted_transaction_tip: state.supervision.journal.accepted_transaction_tip.clone(),
        production_status: state.production.clone(),
        source_shard_status: state.source_shards.clone(),
        check_status: state.checks.clone(),
        selection_context: DatumSelectionContext::from_workspace(state),
        cursor_context: DatumCursorContext {
            screen_px: None,
            hovered_object_id: state
                .ui
                .hovered_object
                .as_ref()
                .map(|hover| hover.object_id.clone()),
            active_dock_tab: state
                .ui
                .active_dock_tab
                .map(dock_tab_name)
                .map(str::to_string),
            active_tool: workspace_tool_name(state.tool).to_string(),
        },
        projection_context: DatumProjectionContext {
            scene_id: state.scene.scene_id.clone(),
            board_id: Some(state.scene.board_uuid.clone()),
            board_name: Some(state.scene.board_name.clone()),
            scene_bounds_nm: Some(DatumSceneBoundsContext::from_bounds(&state.scene.bounds)),
            active_projection_id: None,
        },
        terminal_sessions: TerminalSessionContextSummary::from_lane_state(&state.ui.terminal),
    }
}

pub(super) fn terminal_launch_context_from_state_with_cursor(
    project_root: &Path,
    state: &ReviewWorkspaceState,
    cursor: Option<(f32, f32)>,
) -> TerminalLaunchContext {
    let mut context = terminal_launch_context_from_state(project_root, state);
    context.cursor_context.screen_px = cursor.map(|(x, y)| [x.round() as i32, y.round() as i32]);
    context
}

#[cfg_attr(not(test), allow(dead_code))]
pub(super) fn spawn_terminal_session(context: &TerminalLaunchContext) -> Result<TerminalSession> {
    spawn_terminal_session_with_proxy(context, None)
}

fn spawn_terminal_session_with_proxy(
    context: &TerminalLaunchContext,
    terminal_event_proxy: Option<EventLoopProxy<()>>,
) -> Result<TerminalSession> {
    spawn_terminal_session_with_wake(context, TerminalWakeGate::new(terminal_event_proxy))
}

fn spawn_terminal_session_with_wake(
    context: &TerminalLaunchContext,
    terminal_wake: TerminalWakeGate,
) -> Result<TerminalSession> {
    spawn_terminal_process(context, terminal_wake)
}

pub(super) fn refresh_terminal_session_context(
    session: &TerminalSession,
    context: &TerminalLaunchContext,
) -> Result<()> {
    let terminal_context = TerminalContext {
        unbound_runtime: session.unbound_runtime.clone(),
        context_path: session.context_path.clone(),
        latest_context_path: session.latest_context_path.clone(),
        session_path: session.session_path.clone(),
        context_id: session.context_id.clone(),
        session_id: session.session_id.clone(),
        project_id: context.project_id.clone(),
        model_revision: context.source_revision.clone(),
        created_unix_ms: read_session_created_unix_ms(&session.session_path)
            .unwrap_or_else(|| unix_time_ms().unwrap_or(0)),
        process_group_id: Some(session.process_group_id()),
    };
    if context.project_root.is_none() {
        return crate::terminal_process::unbound::refresh(&terminal_context, context);
    }
    write_terminal_context_files(&terminal_context, context)
}

pub(super) fn refresh_terminal_session_context_from_state(
    session: &TerminalSession,
    base_context: &TerminalLaunchContext,
    state: &ReviewWorkspaceState,
    cursor: Option<(f32, f32)>,
) -> Result<TerminalLaunchContext> {
    let mut context = terminal_launch_context_from_state_with_cursor(
        base_context
            .project_root
            .as_deref()
            .ok_or_else(|| anyhow::anyhow!("No Project bound to this terminal"))?,
        state,
        cursor,
    );
    context.terminal_profile = base_context.terminal_profile.clone();
    refresh_terminal_session_context(session, &context)?;
    Ok(context)
}

pub(super) fn terminate_terminal_session(
    session: &TerminalSession,
    state: &mut TerminalLaneState,
) -> Result<()> {
    mark_terminal_session_lifecycle(session, DatumToolSessionLifecycle::Terminating, None)?;
    record_terminal_lifecycle_event(session, DatumToolSessionLifecycle::Terminating, None)?;
    session.terminate()?;
    state.status = "terminating".to_string();
    Ok(())
}

pub(super) fn restart_terminal_session(
    session: &mut TerminalSession,
    state: &mut TerminalLaneState,
    context: &TerminalLaunchContext,
    terminal_wake: TerminalWakeGate,
) -> Result<()> {
    let replacement = spawn_terminal_session_with_wake(context, terminal_wake)?;
    mark_terminal_session_lifecycle(session, DatumToolSessionLifecycle::Restarted, None)?;
    record_terminal_lifecycle_event(session, DatumToolSessionLifecycle::Restarted, None)?;
    *session = replacement;
    state.status = session.running_status();
    // A replaced shell has not yet reported its own current directory.
    state.current_working_directory = None;
    state.session_context = None;
    // T0-C01 / decision 027 FT-001: restart is a lifecycle event. It must not
    // write a notice row into the terminal grid — the grid holds only PTY
    // output. Session status is visible through chrome (`state.status`); the
    // narration goes to the console sink at the Runtime call site.
    state.scroll_offset = 0;
    Ok(())
}

#[cfg(test)]
impl TerminalSessionRegistry {
    /// Empty registry retained for unavailable-session lifecycle regressions.
    pub(super) fn empty(proxy: Option<EventLoopProxy<()>>) -> Self {
        Self {
            sessions: vec![],
            terminal_tabs: vec![],
            pending_spawns: vec![],
            active_pending_id: None,
            active_index: 0,
            next_session_ordinal: 1,
            terminal_wake: TerminalWakeGate::new(proxy),
            next_drain_index: 0,
            next_apply_index: 0,
            projection_managed: false,
            project_open_reservations: Arc::default(),
            origin_contexts: Default::default(),
            origin_workspaces: Default::default(),
            rejected_project_terminals: Arc::default(),
            next_rejected_drain_index: 0,
        }
    }

    fn test_session_text(&self, index: usize) -> String {
        self.sessions[index].core.test_plain_text()
    }

    pub(crate) fn test_active_text(&self) -> String {
        self.test_session_text(self.active_index)
    }
}

#[path = "terminal_session_handle.rs"]
mod handle;
#[path = "terminal_session_lifecycle_context.rs"]
mod lifecycle_context;
#[path = "terminal_session_reorder.rs"]
mod reorder;
#[path = "terminal_split_state.rs"]
mod split_state;

#[cfg(test)]
#[path = "terminal_job_control_tests.rs"]
mod terminal_job_control_tests;
#[cfg(test)]
#[path = "terminal_regression_boundary_tests.rs"]
mod terminal_regression_boundary_tests;
#[cfg(test)]
#[path = "terminal_session_close_tests.rs"]
mod terminal_session_close_tests;
#[cfg(test)]
#[path = "terminal_session_context_tests.rs"]
mod terminal_session_context_tests;
#[cfg(test)]
#[path = "terminal_session_naming_tests.rs"]
mod terminal_session_naming_tests;
#[cfg(test)]
#[path = "terminal_session_p06_gui_measurement_tests.rs"]
mod terminal_session_p06_gui_measurement_tests;
#[cfg(test)]
#[path = "terminal_session_p06_isolation_tests.rs"]
mod terminal_session_p06_isolation_tests;
#[cfg(test)]
#[path = "terminal_session_p06_lifecycle_measurement_tests.rs"]
mod terminal_session_p06_lifecycle_measurement_tests;
#[cfg(test)]
#[path = "terminal_session_p06_measurement_tests.rs"]
mod terminal_session_p06_measurement_tests;
#[cfg(test)]
#[path = "terminal_session_p06_soak_tests.rs"]
mod terminal_session_p06_soak_tests;
#[cfg(test)]
#[path = "terminal_session_p06_stress_tests.rs"]
mod terminal_session_p06_stress_tests;
#[cfg(test)]
#[path = "terminal_session_p06_throughput_tests.rs"]
mod terminal_session_p06_throughput_tests;
#[cfg(test)]
#[path = "terminal_session_tests.rs"]
mod terminal_session_tests;

#[cfg(test)]
static P06_REAL_PTY_TEST_LOCK: Mutex<()> = Mutex::new(());
