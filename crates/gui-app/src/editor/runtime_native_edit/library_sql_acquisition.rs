//! Explicit SQL candidate retention, adoption review, then ordinary placement.
use super::*;
use datum_gui_protocol::library_browser::{
    acquisition::LibraryAcquisition, revision_workflow::LibraryRevisionWorkflow,
};

impl Runtime {
    pub(crate) fn begin_sql_component_review_if_needed(&mut self) -> bool {
        let Some(mut acquisition) = self
            .workspace()
            .library
            .acquisition
            .clone()
            .filter(|a| a.component_picker && a.sql_needs_adoption(&self.workspace().library))
        else {
            return false;
        };
        if let Err(reason) = acquisition.request() {
            self.log_console_refusal(ConsoleFeedbackSource::Tool, reason);
            return true;
        }
        if self.refuse_legacy_library_placement() {
            return true;
        }
        if let Some(configuration) = self.workspace().library.configuration.clone() {
            acquisition.sql.as_mut().unwrap().configuration = Some(Box::new(configuration));
        }
        self.session.workspace_mut().library.acquisition = Some(acquisition);
        self.queue_native_edit(NativeEditAction::LibraryAcquire);
        true
    }

    pub(crate) fn complete_sql_library_acquisition(
        &mut self,
        intent: &NativeEditIntent,
        result: &Result<String, String>,
        acquisition: Option<LibraryAcquisition>,
        followup: Option<LibraryAcquisition>,
    ) -> bool {
        if matches!(intent.action, NativeEditAction::LibraryAcquire)
            && intent
                .library_acquisition
                .as_ref()
                .is_some_and(|r| r.source_format == "datum_sql")
        {
            if let Some(mut acquisition) = acquisition {
                if let Err(reason) = result {
                    acquisition.refusal = Some(reason.clone());
                    self.session.workspace_mut().library.acquisition = Some(acquisition);
                } else if let Err(reason) =
                    self.review_sql_candidate(acquisition.clone(), &intent.project_root)
                {
                    acquisition.revision = self.workspace().scene.source_revision.clone();
                    acquisition.refusal = Some(format!(
                        "Candidate retained; adoption has not occurred: {reason}"
                    ));
                    self.session.workspace_mut().library.acquisition = Some(acquisition);
                }
            }
            return true;
        }
        let Some(acquisition) = followup else {
            return false;
        };
        if matches!(&intent.library,
            Some(datum_gui_protocol::native_edit_client::NativeLibraryEdit::Revision { request, .. })
                if request["action"] == "adopt_profile")
            && result.is_ok()
        {
            self.return_to_sql_picker(acquisition);
            return false;
        }
        let selection = match &intent.library {
            Some(datum_gui_protocol::native_edit_client::NativeLibraryEdit::Revision {
                request,
                ..
            }) if request["action"] == "adopt_selection" => Some(&request["request"]["selected"]),
            _ => None,
        };
        let expected = acquisition
            .sql
            .as_ref()
            .and_then(|sql| sql.selected_reference(&acquisition).ok())
            .and_then(|reference| serde_json::to_value(reference).ok());
        if selection.is_some() && selection == expected.as_ref() && result.is_ok() {
            self.return_to_sql_picker(acquisition);
        } else {
            self.session
                .workspace_mut()
                .library
                .sql_acquisition_after_review = Some(acquisition);
        }
        false
    }

    fn review_sql_candidate(
        &mut self,
        acquisition: LibraryAcquisition,
        root: &std::path::Path,
    ) -> Result<(), String> {
        let reference = acquisition
            .sql
            .as_ref()
            .ok_or("SQL selection unavailable")?
            .selected_reference(&acquisition)?;
        let reference = serde_json::to_value(reference).map_err(|e| e.to_string())?;
        let browser = &self.workspace().library;
        let records = browser
            .revision_inspection
            .as_ref()
            .and_then(|value| value["library"]["available_assets"].as_array())
            .ok_or("Refresh the retained exact revision inventory")?;
        let index = records
            .iter()
            .position(|record| record["revision"] == reference)
            .ok_or("Retained selected revision is absent from the refreshed catalog")?;
        if records[index]["active"] == true {
            self.return_to_sql_picker(acquisition);
            return Ok(());
        }
        let mut review = LibraryRevisionWorkflow::review_selection(browser, root, index)?;
        let name = acquisition
            .preview
            .as_ref()
            .map(|p| p.name.as_str())
            .unwrap_or("selected library definition");
        review.set_purpose(format!("Adopt {name} from the SQLite library"))?;
        let browser = &mut self.session.workspace_mut().library;
        browser.acquisition = None;
        browser.configuration = None;
        browser.sql_acquisition_after_review = Some(acquisition);
        let preview = review.preview_control();
        browser.revision_workflow = Some(review);
        browser.refusal = None;
        let placing = browser.component_review_acquisition().is_some();
        self.show_sql_acquisition_review();
        if placing {
            // The designer already chose the exact asset. Prepare its impact
            // on entry; publication still requires the reviewed Apply action.
            self.activate_library_revision(preview);
        }
        Ok(())
    }

    fn return_to_sql_picker(&mut self, mut acquisition: LibraryAcquisition) {
        self.session
            .workspace_mut()
            .library
            .sql_acquisition_after_review = None;
        let parent = acquisition
            .sql
            .as_mut()
            .and_then(|sql| sql.configuration.take());
        if let Some(mut configuration) = parent {
            if acquisition.component_picker {
                self.refresh_sql_followup_basis(&mut acquisition);
                if self.restore_component_picker_after_adoption(acquisition.clone()) {
                    configuration.picker = Some(acquisition);
                    self.session.workspace_mut().library.configuration = Some(*configuration);
                } else {
                    configuration.refusal = Some(
                        "The original schematic changed; cancel and choose the component again."
                            .into(),
                    );
                    self.session.workspace_mut().library.configuration = Some(*configuration);
                }
                self.restore_component_configuration_focus();
                self.invalidate_frame();
                return;
            }
            if let Some(picker) = configuration.picker.clone()
                && !self.restore_component_picker_after_adoption(picker)
            {
                configuration.refusal = Some("The original schematic changed; component settings were preserved. Cancel and choose the current component again.".into());
                self.session.workspace_mut().library.configuration = Some(*configuration);
                return;
            }
            self.refresh_sql_followup_basis(&mut acquisition);
            if let Some(picker) = &mut configuration.picker {
                self.refresh_sql_followup_basis(picker);
            }
            configuration.footprint_chooser = Some(acquisition.clone());
            if acquisition.sql_needs_adoption(&self.workspace().library) {
                if let Some(sql) = &mut acquisition.sql {
                    sql.configuration = Some(configuration.clone());
                }
                self.session.workspace_mut().library.acquisition = Some(acquisition);
            } else {
                let accepted = configuration
                    .accept_adopted_sql_footprint(&self.workspace().library)
                    .and_then(|()| configuration.reuse_mapping(&self.workspace().library));
                if let Err(reason) = accepted {
                    configuration.refusal = Some(reason);
                }
                self.session.workspace_mut().library.acquisition = configuration.picker.clone();
            }
            self.session.workspace_mut().library.configuration = Some(*configuration);
            self.restore_component_configuration_focus();
            self.invalidate_frame();
            return;
        }
        if acquisition.component_picker {
            if self.restore_component_picker_after_adoption(acquisition) {
                self.sync_component_configuration();
            }
        } else {
            let mut acquisition = acquisition;
            acquisition.revision = self.workspace().scene.source_revision.clone();
            acquisition.tip = self
                .workspace()
                .supervision
                .journal
                .accepted_transaction_tip
                .as_ref()
                .and_then(|tip| tip.parse().ok());
            acquisition.refusal = None;
            self.session.workspace_mut().library.acquisition = Some(acquisition);
        }
        self.invalidate_frame();
    }

    pub(super) fn cancel_sql_acquisition_review(&mut self) {
        let acquisition = self
            .session
            .workspace_mut()
            .library
            .sql_acquisition_after_review
            .take();
        if let Some(mut acquisition) = acquisition {
            if acquisition.component_picker
                && acquisition
                    .sql
                    .as_ref()
                    .is_some_and(|sql| sql.configuration.is_some())
            {
                self.return_to_sql_picker(acquisition);
                return;
            }
            if let Some(mut configuration) = acquisition
                .sql
                .as_mut()
                .and_then(|sql| sql.configuration.take())
            {
                let return_to_chooser = configuration
                    .picker
                    .as_ref()
                    .is_some_and(|p| p.component_picker);
                self.refresh_sql_followup_basis(&mut acquisition);
                configuration.footprint_chooser = return_to_chooser.then(|| acquisition.clone());
                if let Some(picker) = configuration.picker.clone()
                    && !self.restore_component_picker_after_adoption(picker)
                {
                    configuration.refusal = Some("The original schematic changed; component settings were preserved. Cancel and choose the current component again.".into());
                    self.session.workspace_mut().library.configuration = Some(*configuration);
                    self.library_acquisition_work.cancel();
                    return;
                }
                if let Some(picker) = &mut configuration.picker {
                    self.refresh_sql_followup_basis(picker);
                }
                self.session.workspace_mut().library.acquisition = if return_to_chooser {
                    Some(acquisition)
                } else {
                    configuration.picker.clone()
                };
                self.session.workspace_mut().library.configuration = Some(*configuration);
                self.restore_component_configuration_focus();
                self.library_acquisition_work.cancel();
                return;
            }
            if let Some(origin) = self.acquisition_placement_origin_for(&acquisition) {
                self.resume_library_placement(origin, None);
            }
            self.session.workspace_mut().library.acquisition = None;
            self.session.workspace_mut().library.configuration = None;
            self.library_acquisition_work.cancel();
        }
    }

    fn refresh_sql_followup_basis(&self, acquisition: &mut LibraryAcquisition) {
        acquisition.revision = self.workspace().scene.source_revision.clone();
        acquisition.tip = self
            .workspace()
            .supervision
            .journal
            .accepted_transaction_tip
            .as_ref()
            .and_then(|tip| tip.parse().ok());
        acquisition.placement_confirmation = None;
        acquisition.loading = false;
    }

    fn suspend_sql_placement_review(&mut self) {
        if self
            .workspace()
            .library
            .component_review_acquisition()
            .is_some()
        {
            // The captured picker retains its return path while the same
            // Component form hosts the review instead of its old preview.
            self.cancel_native_schematic();
        }
    }

    pub(crate) fn begin_sql_footprint_review_if_needed(&mut self) -> bool {
        if !self
            .workspace()
            .library
            .acquisition
            .as_ref()
            .is_some_and(|a| a.sql_needs_adoption(&self.workspace().library))
        {
            return false;
        }
        if self.refuse_legacy_library_placement() {
            return true;
        }
        let parent = self
            .workspace()
            .library
            .configuration
            .clone()
            .map(|mut parent| {
                let mut choice = self.workspace().library.acquisition.clone().unwrap();
                // The selected read owns this handoff. Do not recursively retain
                // older parent copies inside its captured footprint choice.
                if let Some(sql) = &mut choice.sql {
                    sql.configuration = None;
                }
                parent.footprint_chooser = Some(choice);
                parent
            });
        if let Some(acquisition) = &mut self.session.workspace_mut().library.acquisition
            && let Some(sql) = &mut acquisition.sql
        {
            sql.configuration = parent.clone().map(Box::new);
        }
        // Keep the same form and draft visible while the selected closure is
        // retained. The review handoff clears it only after capturing its return path.
        self.queue_native_edit(NativeEditAction::LibraryAcquire);
        if !self.native_edit.pending() {
            let reason = "The footprint could not be acquired. Component settings were preserved; review the refusal in Console.";
            if let Some(acquisition) = &mut self.session.workspace_mut().library.acquisition {
                acquisition.refusal = Some(reason.into());
            }
            self.session.workspace_mut().library.configuration = parent.map(|mut parent| {
                parent.refusal = Some(reason.into());
                parent
            });
        }
        true
    }

    // The designer explicitly kept the original format at Open. Keep the
    // current selection and leave project-format decisions in the Open flow.
    fn refuse_legacy_library_placement(&mut self) -> bool {
        if !self
            .workspace()
            .library
            .basis
            .as_ref()
            .is_some_and(|model| model.project.schema_version != Some(2))
        {
            return false;
        }
        let message = "This library part needs the current project format. Use File → Open and choose an upgraded copy to place it.";
        let browser = &mut self.session.workspace_mut().library;
        if let Some(selection) = &mut browser.acquisition {
            selection.refusal = Some(message.into());
        }
        if let Some(configuration) = &mut browser.configuration {
            configuration.refusal = Some(message.into());
        }
        self.invalidate_frame();
        true
    }

    pub(crate) fn start_sql_profile_review(&mut self) {
        let result = (|| -> Result<(), String> {
            let acquisition = self
                .workspace()
                .library
                .acquisition
                .clone()
                .ok_or("SQL acquisition closed")?;
            let root = self
                .workspace()
                .backing
                .as_ref()
                .ok_or("Native Project unavailable")?
                .request
                .project_root
                .clone();
            let mut review =
                LibraryRevisionWorkflow::adopt_profile(&self.workspace().library, &root)?;
            review
                .set_purpose("Enable exact library revision retention for this Project".into())?;
            let browser = &mut self.session.workspace_mut().library;
            browser.acquisition = None;
            browser.configuration = None;
            browser.sql_acquisition_after_review = Some(acquisition);
            browser.revision_workflow = Some(review);
            self.show_sql_acquisition_review();
            Ok(())
        })();
        if let Err(reason) = result {
            self.session.workspace_mut().library.refusal = Some(reason);
        }
        self.invalidate_frame();
    }

    fn show_sql_acquisition_review(&mut self) {
        self.suspend_sql_placement_review();
        if self
            .workspace()
            .library
            .component_review_acquisition()
            .is_some()
        {
            let focus = self
                .workspace()
                .library
                .revision_workflow
                .as_ref()
                .unwrap()
                .initial_focus_control();
            let library = &mut self.session.workspace_mut().library;
            library.scroll_offset = 0;
            library.reveal_focus = true;
            library.focus =
                Some(datum_gui_protocol::library_browser::LibraryControl::Revision(focus));
            self.invalidate_frame();
        } else {
            self.open_library();
        }
    }
}
