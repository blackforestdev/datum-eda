//! Prepare panes outside input dispatch. Publish only the latest accepted model
//! with the current selection and layout, even after the dialog has closed.
use super::*;
use crate::native_edit_selection::{Inputs, Prepared, prepare_from_model};
use datum_gui_protocol::ReviewWorkspaceState;
use eda_engine::substrate::DesignModel;
use std::sync::{Arc, mpsc};

type Projected = (ReviewWorkspaceState, Prepared);
pub(crate) struct Projection(mpsc::Receiver<Result<Projected>>);

impl Runtime {
    fn start_preference_projection(
        &mut self,
        project: impl FnOnce() -> Result<Projected> + Send + 'static,
    ) -> Result<()> {
        let (tx, rx) = mpsc::sync_channel(1);
        let wake = self.native_edit.wake.clone();
        std::thread::Builder::new()
            .name("datum-project-preferences".into())
            .spawn(move || {
                let _ = tx.send(project());
                let _ = wake.send_event(());
            })?;
        self.native_edit.preference_projection = Some(Projection(rx));
        Ok(())
    }

    fn preference_snapshot(&self) -> Result<Option<(Arc<DesignModel>, bool)>> {
        let Some(shared) = &self.native_edit.working else {
            return Ok(None);
        };
        let guard = shared
            .lock()
            .map_err(|_| anyhow::anyhow!("Working Project unavailable"))?;
        Ok(guard
            .as_ref()
            .map(|design| (design.shared_model(), design.is_dirty())))
    }

    pub(super) fn refresh_working_preferences(&mut self) -> Result<()> {
        let Some((model, dirty)) = self.preference_snapshot()? else {
            return Ok(());
        };
        self.session.workspace_mut().working_dirty = dirty;
        if self.native_edit.preference_projection.is_some()
            || self
                .workspace()
                .library
                .basis
                .as_ref()
                .is_some_and(|displayed| Arc::ptr_eq(displayed, &model))
        {
            return Ok(());
        }
        let request = self
            .workspace()
            .backing
            .as_ref()
            .context("Missing working Project origin")?
            .request
            .clone();
        let inputs = Inputs::capture(self);
        self.start_preference_projection(move || {
            let mut next = datum_gui_protocol::workspace_loading::project_board_editor_workspace(
                &request,
                model.clone(),
            )?;
            let selection = prepare_from_model(&mut next, inputs, model, Default::default())?;
            Ok((next, selection))
        })
    }

    pub(crate) fn poll_preference_projection(&mut self) -> bool {
        let Some(Projection(rx)) = &self.native_edit.preference_projection else {
            return false;
        };
        let result = match rx.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return false,
            Err(e) => Err(e.into()),
            Ok(result) => result,
        };
        self.native_edit.preference_projection = None;
        let result = result.and_then(|(mut next, selection)| {
            let Some((current, dirty)) = self.preference_snapshot()? else {
                return Ok(());
            };
            if !Arc::ptr_eq(&current, &selection.session.model) {
                return self.refresh_working_preferences();
            }
            if !selection.inputs.matches(self) {
                let inputs = Inputs::capture(self);
                return self.start_preference_projection(move || {
                    let selection = selection.with_inputs(&mut next, inputs)?;
                    Ok((next, selection))
                });
            }
            next.working_dirty = dirty;
            self.publish_prepared_workspace(next, selection);
            Ok(())
        });
        if let Err(error) = result {
            self.log_console_refusal(
                datum_gui_protocol::ConsoleFeedbackSource::Workspace,
                format!("Could not refresh the Project after changing preferences: {error:#}"),
            );
        }
        self.invalidate_frame();
        true
    }
}
