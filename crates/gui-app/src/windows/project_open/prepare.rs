use super::*;

impl Runtime {
    pub(crate) fn begin_project_open(&mut self) -> bool {
        if let Some(root) = self.workspace().ui.project_open.created_root.clone() {
            if !self.project_open.pending() {
                self.load_project_root(root);
            }
            return true;
        }
        if let Some(choice) = &self.project_open.choice {
            self.start_open_worker(choice.root.clone(), false);
            return true;
        }
        // Bind this action to the current Location/candidate, never an older scan.
        self.refresh_folder_browser();
        let directory = self.workspace().ui.project_open.directory.clone();
        if self.project_open.locating_recent.is_some()
            && !self.workspace().ui.project_open.open_enabled()
        {
            return false;
        }
        if let Some(name) = self.project_open.locating_recent.take() {
            self.folder_browser.cancel();
            self.start_recent_open(name, directory.into());
        } else {
            self.load_project_root(directory.into());
        }
        true
    }

    pub(super) fn load_project_root(&mut self, directory: std::path::PathBuf) {
        self.start_open_worker(directory, false);
    }

    pub(crate) fn open_legacy_copy(&mut self) {
        if let Some(choice) = &self.project_open.choice {
            self.start_open_worker(choice.root.clone(), true);
        }
    }

    pub(super) fn origin_working_generation(&self) -> Result<Option<u64>> {
        let Some(handle) = &self.native_edit.working else {
            return Ok(None);
        };
        let owner = handle
            .try_lock()
            .map_err(|_| anyhow::anyhow!("Current Project edit became busy; retry Open"))?;
        Ok(owner.as_ref().map(|design| design.generation()))
    }

    fn start_open_worker(&mut self, directory: std::path::PathBuf, copy: bool) {
        if !self.request_working_close(
            crate::runtime_native_edit::WorkingCloseDestination::Replace(directory.clone(), copy),
        ) {
            self.start_confirmed_project_open(directory, copy);
        }
    }

    pub(crate) fn start_confirmed_project_open(
        &mut self,
        directory: std::path::PathBuf,
        copy: bool,
    ) {
        if self.project_open.pending() {
            return;
        }
        let recent = matches!(
            self.workspace().ui.recent_open,
            Some(RecentOpenState::Opening { .. })
        );
        let choice = self.project_open.choice.clone();
        let copied = self.project_open.copied.clone();
        let recovery = self.project_open.recovery.clone();
        let working_enabled = self.native_edit.working.is_some();
        let check_upgrade =
            choice.is_none() && self.workspace().ui.project_open.created_root.is_none();
        let request = (|| -> Result<_> {
            anyhow::ensure!(
                !self.folder_host_actions_pending(),
                "Wait for the submitted folder action to finish before opening a Project"
            );
            anyhow::ensure!(
                !self.native_edit.pending() && !self.check_work.pending(),
                "Wait for the current Project edit before opening another Project"
            );
            anyhow::ensure!(
                self.project_open.pending.is_none(),
                "Open Project is already preparing"
            );
            anyhow::ensure!(
                recent || self.workspace().ui.project_open.open_enabled(),
                "Choose a native Project directory"
            );
            let origin = if self.workspace().project_unopened {
                ProjectOpenOrigin::capture_unopened(self.project_open.session_generation)
            } else {
                let root = &self
                    .workspace()
                    .backing
                    .as_ref()
                    .context("Current Project backing unavailable")?
                    .request
                    .project_root;
                ProjectOpenOrigin::capture(root, self.project_open.session_generation)?
            };
            Ok((
                origin,
                self.origin_working_generation()?,
                self.terminal_sessions.reserve_project_terminal()?,
            ))
        })();
        let (origin, origin_working_generation, reservation) = match request {
            Ok(request) => request,
            Err(error) => {
                self.refuse_project_open(format!("{error:#}"));
                return;
            }
        };
        let include_review = self.workspace_include_review;
        let profile = self.terminal_profiles.selected().clone();
        self.project_open.generation = self.project_open.generation.wrapping_add(1);
        let ticket = self.project_open.generation;
        let wake = self.project_open.wake.clone();
        let (sender, receiver) = mpsc::channel();
        let worker = std::thread::Builder::new()
            .name("datum-project-open".into())
            .spawn(move || {
                let result = (|| -> Result<OpenOutcome> {
                    let mut prepared = match choice {
                        Some(basis) if copy && recovery.is_none() => {
                            return Ok(OpenOutcome::Copied(upgrade::upgrade_copy(
                                &directory, &basis,
                            )?));
                        }
                        Some(basis) => {
                            basis.revalidate()?;
                            (*basis).clone()
                        }
                        None => {
                            match super::prepare_project_directory(&directory, include_review) {
                                Err(error)
                                    if recent && matches!(directory.try_exists(), Ok(false)) =>
                                {
                                    return Ok(OpenOutcome::MissingRecent(format!("{error:#}")));
                                }
                                result => result?,
                            }
                        }
                    };
                    if let Some(receipt) = copied {
                        receipt.verify(&prepared)?;
                    }
                    if check_upgrade
                        && prepared.model.project.schema_version == Some(1)
                        && upgrade::upgrade_available(&prepared.root)?
                    {
                        return Ok(OpenOutcome::Choice(std::sync::Arc::new(prepared)));
                    }
                    let mut working = None;
                    let mut recovered_from = None;
                    if working_enabled {
                        if let Some(version) = recovery {
                            if copy {
                                let base = &prepared.model;
                                let records = version.remaining_after(base).context("Recovery base changed. Open saved to keep the recovery copy available.")?;
                                let design = eda_engine::substrate::WorkingDesign::restore(&prepared.root, &base.model_revision, base.journal.last().map(|r| r.transaction_id), base.project.project_id, records)?;
                                let request = &prepared.workspace.backing.as_ref().context("Missing recovery origin")?.request;
                                prepared.workspace = datum_gui_protocol::workspace_loading::project_board_editor_workspace(request, design.shared_model())?;
                                working = Some(design);
                                recovered_from = Some(version.session);
                            }
                        } else if let Some(version) = crate::working_recovery::lookup(&prepared.root, prepared.model.project.project_id)? {
                            if version.remaining_after(&prepared.model) != Some(&[][..]) {
                                return Ok(OpenOutcome::Recovery(std::sync::Arc::new(prepared),version));
                            }
                        }
                    }
                    if working_enabled && working.is_none() {
                        let design = eda_engine::substrate::WorkingDesign::open(&prepared.root)?;
                        let model = design.model();
                        anyhow::ensure!(model.model_revision == prepared.model.model_revision
                            && model.project.project_id == prepared.model.project.project_id
                            && model.journal.last() == prepared.model.journal.last(),
                            "Project changed while its working session was opening. Reopen it to continue.");
                        working = Some(design);
                    }
                    let selection = working.as_ref().and_then(|design| {
                        let model = design.shared_model();
                        prepared.workspace.library.basis = Some(model.clone());
                        // Partial projects can open even when picking lacks a complete electrical basis.
                        let authority = datum_gui_protocol::selection_resolution::NativeSelectionResolution::capture_shared(model.clone()).ok()?;
                        Some(runtime_selection::NativeSelectionSession::prepared(model, std::sync::Arc::new(authority), None))
                    });
                    let mut context =
                        crate::terminal_session::terminal_launch_context_from_state_with_cursor(
                            &prepared.root,
                            &prepared.workspace,
                            None,
                        );
                    context.terminal_profile = profile;
                    let terminal = reservation.prepare(context.clone())?;
                    // The PTY can take time to initialize. Revalidate the exact
                    // resolved source and history again after all staging work.
                    let admission = prepared.admit()?;
                    Ok(OpenOutcome::Ready(Box::new(Answer {
                        origin,
                        origin_working_generation,
                        ticket,
                        prepared,
                        terminal,
                        context,
                        working,
                        selection,
                        recovered_from,
                        _admission: admission,
                    })))
                })()
                .map_err(|error| format!("{error:#}"));
                let _ = sender.send(result);
                let _ = wake.send_event(());
            });
        match worker {
            Ok(_) => {
                self.project_open.pending = Some(receiver);
                let dialog = &mut self.session.workspace_mut().ui.project_open;
                dialog.busy = true;
                dialog.copy_pending = copy;
                dialog.refusal = None;
            }
            Err(error) => {
                self.refuse_project_open(format!("Open Project worker unavailable: {error}"));
            }
        }
        self.invalidate_frame();
    }
}
