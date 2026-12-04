//! Transactional native Project replacement. Preparation and source
//! revalidation run off the event thread; publication is origin-qualified.
use super::*;
use crate::terminal_session::PreparedProjectTerminal;
use datum_gui_protocol::{
    PreparedProjectOpen, ProjectOpenFocus, ProjectOpenOrigin, RecentOpenState,
};
use std::sync::mpsc;

#[path = "project_open/prepare.rs"]
mod prepare;
#[path = "project_open/publication.rs"]
mod publication;
#[path = "project_open/recent.rs"]
pub(super) mod recent;
#[path = "project_open/recent_input.rs"]
mod recent_input;

#[path = "project_open/upgrade.rs"]
mod upgrade;
pub(crate) use upgrade::upgrade_available;

enum OpenOutcome {
    Recovery(
        std::sync::Arc<PreparedProjectOpen>,
        eda_engine::working_recovery::RecoveryVersion,
    ),
    MissingRecent(String),
    Copied(upgrade::UpgradedCopy),
    Choice(std::sync::Arc<PreparedProjectOpen>),
    Ready(Box<Answer>),
}

struct Answer {
    origin: ProjectOpenOrigin,
    origin_working_generation: Option<u64>,
    ticket: u64,
    prepared: PreparedProjectOpen,
    terminal: PreparedProjectTerminal,
    context: TerminalLaunchContext,
    working: Option<eda_engine::substrate::WorkingDesign>,
    selection: Option<runtime_selection::NativeSelectionSession>,
    recovered_from: Option<(eda_engine::substrate::ObjectId, std::fs::File)>,
    _admission: eda_engine::revision::ProjectWriteLease,
}

pub(super) struct OpenWork {
    generation: u64,
    pub(super) session_generation: u64,
    locating_recent: Option<String>,
    recent_pointer_down: bool,
    recent_pressed_control: Option<HitTarget>,
    choice: Option<std::sync::Arc<PreparedProjectOpen>>,
    recovery: Option<eda_engine::working_recovery::RecoveryVersion>,
    copied: Option<upgrade::UpgradedCopy>,
    pending: Option<mpsc::Receiver<Result<OpenOutcome, String>>>,
    wake: winit::event_loop::EventLoopProxy<()>,
}

impl OpenWork {
    pub(super) fn pending(&self) -> bool {
        self.pending.is_some()
    }
    pub(super) fn new(wake: winit::event_loop::EventLoopProxy<()>) -> Self {
        Self {
            generation: 0,
            session_generation: 0,
            locating_recent: None,
            recent_pointer_down: false,
            recent_pressed_control: None,
            choice: None,
            recovery: None,
            copied: None,
            pending: None,
            wake,
        }
    }
    pub(super) fn cancel(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.pending = None;
        self.locating_recent = None;
        self.choice = None;
        self.copied = None;
        self.recovery = None;
    }
}

/// Preserve the exact displayed/chosen filesystem path through source admission.
pub(crate) fn prepare_project_directory(
    input: impl AsRef<std::path::Path>,
    include_review: bool,
) -> Result<PreparedProjectOpen> {
    PreparedProjectOpen::prepare(input.as_ref(), include_review)
}

impl Runtime {
    pub(super) fn open_project(&mut self) -> bool {
        if !self.prepare_project_open_ui() {
            return false;
        }
        self.session.workspace_mut().ui.project_open.open = true;
        self.init_project_navigation(datum_gui_protocol::FolderBrowserMode::Open, "");
        self.invalidate_frame();
        true
    }

    fn prepare_project_open_ui(&mut self) -> bool {
        if self.workspace().ui.project_open.copy_pending {
            return false;
        }
        self.folder_browser.cancel();
        self.project_open.cancel();
        if self.workspace().ui.global_preferences.open {
            self.close_global_preferences();
        }
        if self.workspace().ui.project_preferences.open {
            self.close_project_preferences();
        }
        self.finish_terminal_split_drag();
        self.finish_dock_resize_drag();
        self.cancel_terminal_tab_drag();
        self.cancel_terminal_text_selection_drag();
        self.divider_drag = None;
        self.terminal_mouse_button = None;
        self.cancel_native_selection_gesture();
        let ui = &mut self.session.workspace_mut().ui;
        ui.active_menu = None;
        ui.active_submenu = None;
        ui.new_project.open = false;
        ui.project_open = Default::default();
        ui.recent_open = None;
        ui.focus = ApplicationFocus::Overlay;
        true
    }

    pub(super) fn open_created_project(&mut self, root: std::path::PathBuf) {
        self.open_created_destination(root, None);
    }

    fn open_created_destination(
        &mut self,
        root: std::path::PathBuf,
        copied: Option<upgrade::UpgradedCopy>,
    ) {
        self.folder_browser.cancel();
        self.project_open.cancel();
        self.project_open.copied = copied;
        let ui = &mut self.session.workspace_mut().ui;
        ui.project_open = datum_gui_protocol::ProjectOpenDialogState {
            open: true,
            created_root: Some(root.clone()),
            focus: ProjectOpenFocus::Open,
            ..Default::default()
        };
        ui.focus = ApplicationFocus::Overlay;
        self.load_project_root(root);
    }

    fn refuse_project_open(&mut self, reason: String) {
        let reason = match &self.workspace().ui.project_open.created_root {
            Some(root) => format!(
                "Project created at {}. Opening failed: {reason}",
                root.display()
            ),
            None => reason,
        };
        let reason = match self
            .project_open
            .copied
            .as_ref()
            .and_then(|receipt| receipt.warning.as_ref())
        {
            Some(warning) => format!("{reason}. {warning}"),
            None => reason,
        };
        self.log_console_echo(ConsoleFeedbackSource::Viewport, reason.clone());
        if !self.fail_recent_open(reason.clone(), false) {
            self.session.workspace_mut().ui.project_open.refusal = Some(reason);
        }
        self.invalidate_frame();
    }

    pub(super) fn close_project_open(&mut self) -> bool {
        if self.workspace().ui.project_open.copy_pending {
            return false;
        }
        self.folder_browser.cancel();
        self.project_open.cancel();
        let ui = &mut self.session.workspace_mut().ui;
        ui.project_open = Default::default();
        ui.recent_open = None;
        ui.focus = ApplicationFocus::Editor(ui.layout.focused);
        self.invalidate_frame();
        true
    }

    pub(super) fn handle_project_open_key(&mut self, event: &winit::event::KeyEvent) -> bool {
        use winit::keyboard::{Key, NamedKey};
        if !self.workspace().ui.project_open.open {
            return false;
        }
        if event.state != winit::event::ElementState::Pressed {
            return true;
        }
        if !self.workspace().ui.project_open.offers_choice()
            && (self.handle_folder_actions_key(event)
                || self.handle_shared_editor_key(event)
                || self.handle_folder_browser_key(event))
        {
            return true;
        }
        match &event.logical_key {
            Key::Named(NamedKey::Escape) => {
                // The owned host can retire before key-up reaches Main. Keep
                // that release in the shared retiring-overlay key cycle.
                self.menu_keys
                    .consume_escape_release(&event.logical_key, event.state, true);
                self.close_project_open();
            }
            Key::Named(NamedKey::Tab) => {
                let reverse = self.modifiers.shift_key();
                let expanded = self
                    .folder_browser
                    .state
                    .as_ref()
                    .is_some_and(|s| s.expanded);
                self.session
                    .workspace_mut()
                    .ui
                    .project_open
                    .move_focus(reverse, expanded);
            }
            Key::Named(NamedKey::Enter | NamedKey::Space) => {
                match self.workspace().ui.project_open.focus {
                    ProjectOpenFocus::Cancel => {
                        self.close_project_open();
                    }
                    ProjectOpenFocus::UpgradeCopy => {
                        self.open_legacy_copy();
                    }
                    ProjectOpenFocus::Open => {
                        self.begin_project_open();
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        self.invalidate_frame();
        true
    }
}
