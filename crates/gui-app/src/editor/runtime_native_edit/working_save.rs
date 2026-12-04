//! Explicit checkpoints use a separate worker from edit/selection projection.
use super::*;
use eda_engine::substrate::{WorkingDesign, WorkingSnapshot};

struct CheckpointReceipt {
    snapshot: WorkingSnapshot,
    result: Result<()>,
    recovery_warning: Option<String>,
}

#[derive(Default)]
pub(super) struct CheckpointWork {
    pending: Option<mpsc::Receiver<Result<CheckpointReceipt>>>,
    /// Replay this exact capture after an uncertain publication before saving any later edit.
    unconfirmed: Option<WorkingSnapshot>,
    in_flight: Option<WorkingSnapshot>,
    queued: std::collections::VecDeque<(PathBuf, WorkingSnapshot)>,
    /// Number of submitted gestures still preceding each explicit Save.
    boundaries: std::collections::VecDeque<usize>,
}

impl CheckpointWork {
    fn enqueue(&mut self, root: PathBuf, snapshot: WorkingSnapshot) {
        let last = self
            .queued
            .back()
            .map(|(_, capture)| capture)
            .or(self.in_flight.as_ref())
            .or(self.unconfirmed.as_ref());
        if last.is_none_or(|capture| capture.generation() != snapshot.generation()) {
            self.queued.push_back((root, snapshot));
        }
    }

    pub(super) fn needs_confirmation(&self) -> bool {
        self.unconfirmed.is_some()
    }

    pub(super) fn pending(&self) -> bool {
        self.pending.is_some() || !self.boundaries.is_empty()
    }
}

impl Runtime {
    pub(crate) fn save_working_project(&mut self) -> bool {
        // Only submitted edits can still change the generation this Save covers.
        // Read-only projection may continue after the engine has accepted a change.
        if self.native_edit.pending.is_some() {
            let count = self
                .native_edit
                .reference_edits
                .as_ref()
                .map_or(1, |edits| edits.remaining())
                .max(self.native_edit.footprint_poses.len());
            if self.native_edit.checkpoint.boundaries.back() != Some(&count) {
                self.native_edit.checkpoint.boundaries.push_back(count);
            }
            return true;
        }
        let result = self.capture_checkpoint();
        if let Err(error) = result {
            self.cancel_working_close();
            self.log_console_refusal(
                ConsoleFeedbackSource::Workspace,
                format!("Save failed: {error:#}"),
            );
        }
        self.invalidate_frame();
        true
    }

    pub(super) fn capture_due_saves(&mut self) {
        for count in &mut self.native_edit.checkpoint.boundaries {
            *count = count.saturating_sub(1);
        }
        if self.native_edit.checkpoint.boundaries.front() == Some(&0) {
            self.native_edit.checkpoint.boundaries.pop_front();
            self.save_working_project();
        }
    }

    fn capture_checkpoint(&mut self) -> Result<()> {
        let root = self
            .workspace()
            .backing
            .as_ref()
            .context("Open a native Project to save")?
            .request
            .project_root
            .clone();
        let shared = self
            .native_edit
            .working
            .clone()
            .context("Working Project unavailable")?;
        let snapshot = shared
            .lock()
            .map_err(|_| anyhow::anyhow!("Working Project unavailable"))?
            .as_ref()
            .map(WorkingDesign::snapshot);
        if self.native_edit.checkpoint.pending.is_some() {
            if let Some(snapshot) = snapshot {
                self.native_edit.checkpoint.enqueue(root, snapshot);
            }
            return Ok(());
        }
        if let Some(prior) = self.native_edit.checkpoint.unconfirmed.clone() {
            if let Some(next) = snapshot
                && prior.generation() != next.generation()
            {
                self.native_edit.checkpoint.enqueue(root.clone(), next);
            }
            self.start_checkpoint(root, Some(prior))?;
        } else {
            self.start_checkpoint(root, snapshot)?;
        }
        self.log_console_echo(ConsoleFeedbackSource::Workspace, "Saving Project…");
        Ok(())
    }

    fn start_checkpoint(&mut self, root: PathBuf, snapshot: Option<WorkingSnapshot>) -> Result<()> {
        let shared = self
            .native_edit
            .working
            .clone()
            .context("Working Project unavailable")?;
        let wake = self.native_edit.wake.clone();
        let session = self.native_edit.recovery_session_id;
        let restored = self.recovery_work.restored_from;
        let in_flight = snapshot.clone();
        let (send, recv) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("datum-project-save".into())
            .spawn(move || {
                let result = (|| -> Result<_> {
                    let snapshot = match snapshot {
                        Some(snapshot) => snapshot,
                        None => {
                            let mut guard = shared
                                .lock()
                                .map_err(|_| anyhow::anyhow!("Working Project unavailable"))?;
                            if guard.is_none() {
                                *guard = Some(WorkingDesign::open(&root)?);
                            }
                            guard
                                .as_ref()
                                .context("Working Project unavailable")?
                                .snapshot()
                        }
                    };
                    let result = snapshot.save(&root).map_err(anyhow::Error::from);
                    let recovery_warning = if result.is_ok() {
                        crate::working_recovery::retire_saved(
                            session,
                            snapshot.generation(),
                            restored,
                        )
                        .err()
                        .map(|error| error.to_string())
                    } else {
                        None
                    };
                    Ok(CheckpointReceipt {
                        snapshot,
                        result,
                        recovery_warning,
                    })
                })();
                let _ = send.send(result);
                let _ = wake.send_event(());
            })?;
        self.native_edit.checkpoint.in_flight = in_flight;
        self.native_edit.checkpoint.pending = Some(recv);
        Ok(())
    }

    pub(super) fn poll_working_checkpoint(&mut self) -> bool {
        if self.native_edit.pending() {
            return false;
        }
        // Auxiliary workers and refused gestures can retire without producing an
        // edit answer. Every outstanding boundary then refers to this same head.
        if !self.native_edit.checkpoint.boundaries.is_empty() {
            self.native_edit.checkpoint.boundaries.clear();
            self.save_working_project();
            return true;
        }
        let Some(receiver) = &self.native_edit.checkpoint.pending else {
            return false;
        };
        let receipt = match receiver.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return false,
            Err(_) => {
                self.native_edit.checkpoint.unconfirmed =
                    self.native_edit.checkpoint.in_flight.take();
                Err(anyhow::anyhow!(
                    "Save worker stopped. Retry Save to verify the Project before closing"
                ))
            }
            Ok(receipt) => receipt,
        };
        self.native_edit.checkpoint.pending = None;
        self.native_edit.checkpoint.in_flight = None;
        let completed = receipt.and_then(|receipt| {
            if let Err(error) = receipt.result {
                if matches!(
                    error.downcast_ref::<eda_engine::error::EngineError>(),
                    Some(eda_engine::error::EngineError::CommitOutcomeUncertain { .. })
                ) {
                    self.native_edit.checkpoint.unconfirmed = Some(receipt.snapshot);
                }
                return Err(error);
            }
            let shared = self
                .native_edit
                .working
                .as_ref()
                .context("Working Project closed during Save")?;
            let mut guard = shared
                .lock()
                .map_err(|_| anyhow::anyhow!("Working Project unavailable"))?;
            let design = guard
                .as_mut()
                .context("Working Project closed during Save")?;
            design.acknowledge_saved(&receipt.snapshot)?;
            self.native_edit.checkpoint.unconfirmed = None;
            Ok((
                receipt.snapshot,
                design.is_dirty(),
                receipt.recovery_warning,
            ))
        });
        let result = completed.and_then(|(saved, dirty, warning)| {
            self.session.workspace_mut().working_dirty = dirty;
            if let Some(error) = warning {
                self.log_console_refusal(
                    ConsoleFeedbackSource::Workspace,
                    format!("Project saved. Recovery cleanup failed: {error}"),
                );
            } else {
                self.recovery_work.restored_from = None;
            }
            for (_, queued) in &mut self.native_edit.checkpoint.queued {
                *queued = queued.after_saved(&saved)?;
            }
            if let Some((root, next)) = self.native_edit.checkpoint.queued.pop_front() {
                self.start_checkpoint(root, Some(next))?;
            }
            Ok(())
        });
        if let Err(error) = result {
            self.cancel_working_close();
            self.log_console_refusal(
                ConsoleFeedbackSource::Workspace,
                format!("Save failed: {error:#}"),
            );
            if !self.native_edit.checkpoint.needs_confirmation()
                && let Some((root, next)) = self.native_edit.checkpoint.queued.pop_front()
                && let Err(error) = self.start_checkpoint(root, Some(next))
            {
                self.log_console_refusal(
                    ConsoleFeedbackSource::Workspace,
                    format!("Queued Save could not start: {error:#}"),
                );
            }
        } else {
            self.log_console_echo(ConsoleFeedbackSource::Workspace, "Project saved");
            self.continue_working_close();
        }
        self.invalidate_frame();
        true
    }
}
