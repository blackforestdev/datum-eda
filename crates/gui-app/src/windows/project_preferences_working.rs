//! Route Project preferences through the model owned by the open editor.
use super::*;
use eda_engine::api::native_write::PreparedWrite;
use eda_engine::substrate::{DesignModel, WorkingDesign};
use std::sync::Arc;

impl ProjectPreferencesCoordinator {
    pub(super) fn preference_model(&mut self, root: &Path) -> Result<Arc<DesignModel>> {
        let Some(shared) = &self.working else {
            return Ok(self.read_cache.resolve(root)?);
        };
        let mut guard = shared
            .lock()
            .map_err(|_| anyhow::anyhow!("Working Project unavailable"))?;
        if guard.is_none() {
            *guard = Some(WorkingDesign::open(root)?);
        }
        Ok(guard
            .as_ref()
            .context("Working Project unavailable")?
            .shared_model())
    }

    pub(super) fn apply_preference(
        &mut self,
        root: &Path,
        mut model: Arc<DesignModel>,
        write: PreparedWrite,
    ) -> Result<Arc<DesignModel>> {
        if let Some(shared) = &self.working {
            let mut guard = shared
                .lock()
                .map_err(|_| anyhow::anyhow!("Working Project unavailable"))?;
            let design = guard.as_mut().context("Working Project unavailable")?;
            design.edit(write.batch)?;
            return Ok(design.shared_model());
        }
        commit_prepared(Arc::make_mut(&mut model), root, write)?;
        Ok(self.read_cache.resolve(root)?)
    }
}

impl Runtime {
    pub(super) fn refresh_working_preferences(&mut self) -> Result<()> {
        let Some(shared) = &self.project_preferences.working else {
            return Ok(());
        };
        let model = {
            let guard = shared
                .lock()
                .map_err(|_| anyhow::anyhow!("Working Project unavailable"))?;
            let Some(design) = guard.as_ref() else {
                return Ok(());
            };
            design.shared_model()
        };
        if self
            .workspace()
            .library
            .basis
            .as_ref()
            .is_some_and(|displayed| Arc::ptr_eq(displayed, &model))
        {
            return Ok(());
        }
        let request = &self
            .workspace()
            .backing
            .as_ref()
            .context("Missing working Project origin")?
            .request;
        let mut next = datum_gui_protocol::workspace_loading::project_board_editor_workspace(
            request,
            model.clone(),
        )?;
        let inputs = crate::native_edit_selection::Inputs::capture(self);
        let selection = crate::native_edit_selection::prepare_from_model(
            &mut next,
            inputs,
            model,
            Default::default(),
        )?;
        self.publish_prepared_workspace(next, selection);
        Ok(())
    }

    pub(crate) fn open_project_preferences(&mut self) -> bool {
        if self.native_edit.working.is_some() && self.native_edit.pending() {
            self.log_console_refusal(
                datum_gui_protocol::ConsoleFeedbackSource::Workspace,
                "Wait for the current edit before opening Project Preferences",
            );
            return true;
        }
        if self.workspace().ui.global_preferences.open {
            self.close_global_preferences();
        }
        let invoker = self.application_focus();
        let mut coordinator = std::mem::replace(
            &mut self.project_preferences,
            ProjectPreferencesCoordinator::new(),
        );
        coordinator.working = self.native_edit.working.clone();
        let result = coordinator.open_dialog(self.session.workspace_mut(), invoker);
        self.project_preferences = coordinator;
        let result = result.and_then(|opened| {
            self.refresh_working_preferences()?;
            Ok(opened)
        });
        match result {
            Ok(opened) => {
                self.set_application_focus(ApplicationFocus::Overlay);
                self.project_preferences_raise_requested = true;
                if opened {
                    self.announce_project_preferences(
                        if self.project_preferences.working.is_some() {
                            "Project Preferences opened. Units update immediately. Apply Fabrication changes, then save the Project."
                        } else {
                            "Project Preferences opened. Units save immediately. Fabrication changes are saved with Apply to project."
                        },
                        AnnouncementPriority::Medium,
                    );
                }
            }
            Err(error) => self.log_console_refusal(
                datum_gui_protocol::ConsoleFeedbackSource::Menu,
                format!("Project Preferences unavailable: {error}"),
            ),
        }
        self.invalidate_frame();
        true
    }
}
