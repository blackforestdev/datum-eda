//! Close decisions belong to the shared Project, not an individual pane.
use super::*;
use datum_gui_protocol::ProjectCloseChoice as Choice;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::keyboard::{Key, NamedKey};

pub(crate) enum Destination {
    Quit,
    Replace(PathBuf, bool),
}

pub(super) struct CloseRequest {
    target: Destination,
    decision: Option<Choice>,
    pressed: Option<Choice>,
}

impl Runtime {
    fn working_close_needs_save(&self) -> bool {
        // Projection can fail after the engine has accepted an edit. An
        // unavailable owner must also keep the designer in the close workflow.
        self.native_edit.checkpoint.needs_confirmation()
            || self.native_edit.working.as_ref().is_some_and(|handle| {
                handle.try_lock().map_or(true, |working| {
                    working.as_ref().is_some_and(|design| design.is_dirty())
                })
            })
    }

    pub(crate) fn request_working_close(&mut self, target: Destination) -> bool {
        if self.native_edit.working.is_none() {
            return false;
        }
        if self.native_edit.closing.is_some() {
            return true;
        }
        if !self.working_close_needs_save()
            && !self.native_edit.pending()
            && !self.native_edit.checkpoint.pending()
        {
            if matches!(target, Destination::Quit)
                && self.has_session_recovery()
                && let Err(error) = self.discard_working_recovery()
            {
                self.log_console_refusal(
                    ConsoleFeedbackSource::Workspace,
                    format!("Could not retire recovery before closing: {error:#}"),
                );
                return true;
            }
            return false;
        }
        self.native_edit.closing = Some(CloseRequest {
            target,
            decision: None,
            pressed: None,
        });
        self.session.workspace_mut().ui.project_close = Some(Choice::Cancel);
        self.invalidate_frame();
        true
    }

    pub(super) fn cancel_working_close(&mut self) {
        if let Some(close) = self.native_edit.closing.take()
            && matches!(close.target, Destination::Replace(_, _))
        {
            self.close_project_open();
        }
        self.session.workspace_mut().ui.project_close = None;
        self.invalidate_frame();
    }

    pub(crate) fn choose_working_close(&mut self, choice: Choice) -> bool {
        let Some(close) = self.native_edit.closing.as_mut() else {
            return false;
        };
        if choice == Choice::Cancel {
            self.cancel_working_close();
        } else {
            close.decision = Some(choice);
            self.continue_working_close();
        }
        true
    }

    pub(crate) fn continue_working_close(&mut self) {
        let Some(choice) = self
            .native_edit
            .closing
            .as_ref()
            .and_then(|close| close.decision)
        else {
            return;
        };
        if self.native_edit.pending() || self.native_edit.checkpoint.pending() {
            return;
        }
        if choice == Choice::Discard && self.native_edit.checkpoint.needs_confirmation() {
            self.cancel_working_close();
            self.log_console_refusal(
                ConsoleFeedbackSource::Workspace,
                "The last Save could not be confirmed. Retry Save before discarding later edits.",
            );
            return;
        }
        if choice == Choice::Save && self.working_close_needs_save() {
            self.save_working_project();
            return;
        }
        // Replacement can still fail or be canceled in the destination chooser.
        // Retire its origin only once the replacement is ready to publish.
        if choice == Choice::Discard
            && self
                .native_edit
                .closing
                .as_ref()
                .is_some_and(|c| matches!(c.target, Destination::Quit))
            && let Err(error) = self.discard_working_recovery()
        {
            self.cancel_working_close();
            self.log_console_refusal(
                ConsoleFeedbackSource::Workspace,
                format!("Discard failed: {error:#}"),
            );
            return;
        }
        let Some(close) = self.native_edit.closing.take() else {
            return;
        };
        self.session.workspace_mut().ui.project_close = None;
        match close.target {
            Destination::Quit => self.begin_application_terminal_shutdown(),
            Destination::Replace(path, copy) => self.start_confirmed_project_open(path, copy),
        }
    }

    pub(crate) fn handle_working_close_event(&mut self, event: &WindowEvent) -> bool {
        let Some(focus) = self.workspace().ui.project_close else {
            return false;
        };
        match event {
            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed && !event.repeat =>
            {
                match &event.logical_key {
                    Key::Named(NamedKey::Escape) => {
                        self.choose_working_close(Choice::Cancel);
                    }
                    Key::Named(NamedKey::Enter | NamedKey::Space) => {
                        self.choose_working_close(focus);
                    }
                    Key::Named(NamedKey::Tab) => {
                        let choices = [Choice::Save, Choice::Discard, Choice::Cancel];
                        let index = choices.iter().position(|c| *c == focus).unwrap_or(2);
                        self.session.workspace_mut().ui.project_close = Some(
                            choices[(index + if self.modifiers.shift_key() { 2 } else { 1 }) % 3],
                        );
                        self.invalidate_frame();
                    }
                    _ => {}
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.last_cursor_pos = Some((position.x as f32, position.y as f32))
            }
            WindowEvent::CursorLeft { .. } => self.last_cursor_pos = None,
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                let target = self
                    .last_cursor_pos
                    .and_then(|(x, y)| self.presented_hits.hit_test(x, y))
                    .and_then(|hit| match hit {
                        HitTarget::ProjectClose(choice) => Some(*choice),
                        _ => None,
                    });
                if let Some(close) = &mut self.native_edit.closing {
                    match state {
                        ElementState::Pressed => close.pressed = target,
                        ElementState::Released => {
                            if let Some(choice) = close
                                .pressed
                                .take()
                                .filter(|choice| Some(*choice) == target)
                            {
                                self.choose_working_close(choice);
                            }
                        }
                    }
                }
            }
            WindowEvent::KeyboardInput { .. }
            | WindowEvent::MouseInput { .. }
            | WindowEvent::MouseWheel { .. }
            | WindowEvent::Ime(_)
            | WindowEvent::Touch(_) => {}
            _ => return false,
        }
        true
    }
}
