//! Guard GUI-owned requests before recording or dispatching a Terminal command.
use super::*;
use datum_gui_protocol::TerminalCommandHandoff;

fn requires_saved_input(command_id: &str) -> bool {
    command_id.starts_with("datum.output_job.")
        || command_id.starts_with("datum.manufacturing.")
        || matches!(
            command_id,
            "datum.artifact.export_manufacturing_set"
                | "datum.artifact.generate"
                | "datum.artifact.start_output_job_run"
                | "datum.artifact.validate_manufacturing_set"
        )
}

impl Runtime {
    pub(super) fn dispatch_production_handoff(
        &mut self,
        handoff: &TerminalCommandHandoff,
        output_job: bool,
    ) -> bool {
        if (output_job || requires_saved_input(&handoff.command_id))
            && let Some(owner) = &self.native_edit.working
        {
            let root = self
                .workspace()
                .backing
                .as_ref()
                .map(|b| &b.request.project_root);
            let shell_root = self
                .terminal_sessions
                .active_origin_context()
                .and_then(|c| c.project_root.as_ref());
            let refusal = if root.is_none() || root != shell_root {
                Some(
                    "Select a Terminal session bound to this Project before running the production command.",
                )
            } else if self.native_edit.pending()
                || self.native_edit.checkpoint_unsettled()
                || owner.try_lock().map_or(true, |owner| {
                    owner.as_ref().is_some_and(|design| design.is_dirty())
                })
            {
                Some(
                    "Production commands read the saved Project. Choose File > Save, wait for Save to finish, then run the command again.",
                )
            } else {
                None
            };
            if let Some(message) = refusal {
                self.log_console_critical_refusal_for_action(
                    ConsoleFeedbackSource::Production,
                    &handoff.command,
                    message,
                );
                return true;
            }
        }
        self.set_active_dock(DockTab::Terminal);
        let origin = if output_job {
            "production_output_job_run"
        } else {
            "production_terminal_command"
        };
        let command =
            prepare_terminal_command_execution(self.terminal_sessions.active(), origin, handoff)
                .unwrap_or_else(|err| {
                    self.log_terminal_event(format!("terminal handoff prepare failed: {err}"));
                    handoff.command.clone()
                });
        let mut bytes = command.into_bytes();
        bytes.push(b'\r');
        if self.write_foreign_shell_bytes(&bytes) {
            self.log_console_echo_for_action(
                ConsoleFeedbackSource::Production,
                &handoff.command,
                if output_job || requires_saved_input(&handoff.command_id) {
                    "Production command sent to Terminal using the saved Project"
                } else {
                    "Production command sent to Terminal"
                },
            );
        } else {
            self.log_console_critical_refusal_for_action(
                ConsoleFeedbackSource::Production,
                &handoff.command,
                "Production command could not be sent to Terminal",
            );
        }
        true
    }
}
