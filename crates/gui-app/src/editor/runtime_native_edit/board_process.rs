//! Read-only board process inspection and exact previews on the native edit service.
use super::*;
use datum_gui_protocol::board_authoring_controls::BoardControl;
use datum_gui_protocol::board_process_form::{
    BoardProcessForm, ProcessControl as Control, ProcessReview,
};
use datum_gui_protocol::native_edit_client::board_process::ProcessAction;
use winit::keyboard::{Key, NamedKey};

pub(super) struct ProcessReply {
    session: eda_engine::substrate::ObjectId,
    preview: bool,
    result: Result<ProcessReview, String>,
}

impl Runtime {
    pub(crate) fn handle_board_process(&mut self, control: Control) -> bool {
        if self.native_edit.pending() || self.native_edit.blocked {
            return self.board_authoring_error("Wait for the project edit or refresh the board");
        }
        if control == Control::Open {
            if let Some(form) = self.workspace().authoring.board_process.as_ref()
                && form.inspection.is_some()
                && form.current(self.workspace())
            {
                self.set_application_focus(ApplicationFocus::Editor(form.basis.pane));
                return true;
            }
            if self.workspace().authoring.gesture.is_active()
                || self.workspace().authoring.board_controls.is_some()
                || self.native_edit.preview.is_some()
                || self.workspace().ui.board_transfer.is_some()
                || self.workspace().schematic_authoring.delete_review.is_some()
                || self.workspace().library.draft.is_some()
                || self.workspace().library.acquisition.is_some()
                || self.workspace().schematic_authoring.active()
            {
                return self.board_authoring_error("Finish or cancel the current edit first");
            }
            let form = match BoardProcessForm::capture(self.workspace()) {
                Ok(form) => form,
                Err(reason) => return self.board_authoring_error(reason),
            };
            let state = self.session.workspace_mut();
            state.set_tool(WorkspaceTool::Select);
            state.inspector_context.owner =
                datum_gui_protocol::inspector_context::InspectorOwner::Selection;
            state.ui.selection_inspector.reset_scroll();
            state.authoring.board_process = Some(form);
        }
        let Some(form) = self.workspace().authoring.board_process.as_ref() else {
            return false;
        };
        if control == Control::Cancel {
            self.session.workspace_mut().authoring.board_process = None;
            self.invalidate_frame();
            return true;
        }
        if !form.current(self.workspace()) {
            return self.process_refusal("Board or history changed. Reopen process review.".into());
        }
        let pane = form.basis.pane;
        self.set_application_focus(ApplicationFocus::Editor(pane));
        let working_model = self
            .native_edit
            .working
            .as_ref()
            .map(|_| self.workspace().library.basis.clone());
        let form = self
            .session
            .workspace_mut()
            .authoring
            .board_process
            .as_mut()
            .unwrap();
        form.focus = control;
        let action = match control {
            Control::Open => ProcessAction::Inspect,
            Control::Field(_) => {
                if let Some(region) = self
                    .presented_hits
                    .regions()
                    .iter()
                    .find(|r| r.target == HitTarget::BoardAuthoring(BoardControl::Process(control)))
                    .cloned()
                    && let Some((x, _)) = self.last_cursor_pos
                {
                    self.start_dialog_editor_pointer(region, x, self.scale_factor);
                    self.finish_dialog_editor_pointer();
                }
                self.invalidate_frame();
                return true;
            }
            Control::Face { front, mask } => {
                form.cycle_face(front, mask);
                self.invalidate_frame();
                return true;
            }
            Control::Preview => {
                form.invalidate_preview();
                match form.settings() {
                    Ok(settings) => ProcessAction::Preview { settings },
                    Err(reason) => return self.process_refusal(reason),
                }
            }
            Control::Apply | Control::Adopt => {
                let adopt = control == Control::Adopt;
                if !form.preview.as_ref().is_some_and(|review| {
                    review.needs_adoption == adopt
                        && review.review_hash.as_deref().is_some_and(|s| !s.is_empty())
                }) {
                    return self.process_refusal("Preview the current board process first".into());
                }
                return self.queue_native_edit(NativeEditAction::BoardProcess { adopt });
            }
            Control::Cancel => unreachable!(),
        };
        let session = form.session;
        let args = (form.root.clone(), form.basis.revision.clone(), form.tip);
        let preview = matches!(action, ProcessAction::Preview { .. });
        let (sender, receiver) = mpsc::sync_channel(1);
        let owner = self.native_edit.client.clone();
        let wake = self.native_edit.wake.clone();
        let task = std::thread::Builder::new()
            .name("datum-board-process-review".into())
            .spawn(move || {
                let result = (|| -> Result<_> {
                    if let Some(model) = working_model {
                        let model = model.context("Working board is unavailable")?;
                        let settings = match &action {
                            ProcessAction::Inspect => None,
                            ProcessAction::Preview { settings } => Some(settings),
                            _ => {
                                anyhow::bail!("Board process review requires inspection or preview")
                            }
                        };
                        let result = eda_engine::api::native_write::process::board_review::review(
                            &model, settings,
                        )?;
                        return Ok(serde_json::from_value(result)?);
                    }
                    let mut owner = owner
                        .lock()
                        .map_err(|_| anyhow::anyhow!("Native editor worker unavailable"))?;
                    if owner.is_none() {
                        *owner = Some(NativeProjectClient::spawn()?);
                    }
                    owner
                        .as_ref()
                        .unwrap()
                        .board_process(&args.0, &args.1, args.2, action)
                })()
                .map_err(|e| format!("{e:#}"));
                drop(owner);
                let _ = sender.send(ProcessReply {
                    session,
                    preview,
                    result,
                });
                let _ = wake.send_event(());
            });
        match task {
            Ok(_) => {
                form.pending = true;
                self.native_edit.process_pending = Some(receiver);
            }
            Err(error) => {
                form.refusal = Some(error.to_string());
            }
        }
        self.invalidate_frame();
        true
    }

    pub(super) fn poll_board_process(&mut self) -> bool {
        let Some(receiver) = &self.native_edit.process_pending else {
            return false;
        };
        let answer = match receiver.try_recv() {
            Ok(reply) => Some(reply),
            Err(mpsc::TryRecvError::Empty) => return false,
            Err(mpsc::TryRecvError::Disconnected) => None,
        };
        self.native_edit.process_pending = None;
        let state = self.session.workspace_mut();
        let Some(form) = state.authoring.board_process.as_mut() else {
            return true;
        };
        form.pending = false;
        match answer {
            Some(reply) if reply.session == form.session => {
                form.refusal = reply
                    .result
                    .and_then(|review| form.receive(review, reply.preview))
                    .err();
                if !reply.preview {
                    form.focus =
                        Control::Field(datum_gui_protocol::board_process_form::ProcessField::Basis);
                }
            }
            None => form.refusal = Some("Board process worker stopped. Reopen the review.".into()),
            _ => {}
        }
        self.invalidate_frame();
        true
    }

    pub(crate) fn process_refusal(&mut self, reason: String) -> bool {
        if let Some(form) = &mut self.session.workspace_mut().authoring.board_process {
            form.refusal = Some(reason.clone());
        }
        self.log_console_refusal(ConsoleFeedbackSource::Tool, reason);
        self.invalidate_frame();
        true
    }

    pub(crate) fn board_process_key(&mut self, key: &Key, state: ElementState) -> bool {
        let Some(form) = self.workspace().authoring.board_process.as_ref() else {
            return false;
        };
        if state != ElementState::Pressed
            || self.application_focus() != ApplicationFocus::Editor(form.basis.pane)
            || self.workspace().ui.layout.focused != form.basis.pane
        {
            return false;
        }
        if self.native_edit.pending() {
            return true;
        }
        if matches!(key, Key::Named(NamedKey::Escape)) {
            return self.handle_board_process(Control::Cancel);
        }
        let focus = form.focus;
        if matches!(key, Key::Named(NamedKey::Tab)) {
            use datum_gui_protocol::board_process_form::ProcessField::{Basis, Mask, Paste};
            let mut order = vec![
                Control::Field(Basis),
                Control::Field(Mask),
                Control::Field(Paste),
            ];
            if form.inspection.as_ref().is_some_and(|s| s.needs_adoption) {
                for front in [true, false] {
                    for mask in [true, false] {
                        order.push(Control::Face { front, mask });
                    }
                }
            }
            order.push(Control::Preview);
            if let Some(review) = &form.preview
                && review.review_hash.is_some()
            {
                order.push(if review.needs_adoption {
                    Control::Adopt
                } else {
                    Control::Apply
                });
            }
            order.push(Control::Cancel);
            let n = order.len();
            let i = order.iter().position(|c| *c == focus).unwrap_or(0);
            self.session
                .workspace_mut()
                .authoring
                .board_process
                .as_mut()
                .unwrap()
                .focus = order[(i + if self.modifiers.shift_key() { n - 1 } else { 1 }) % n];
            self.invalidate_frame();
            return true;
        }
        if self.handle_shared_editor_input(key, state) {
            return true;
        }
        if matches!(key, Key::Named(NamedKey::Enter | NamedKey::Space)) {
            return self.handle_board_process(if matches!(focus, Control::Field(_)) {
                Control::Preview
            } else {
                focus
            });
        }
        true
    }
}
