//! The recovery clock is independent of input and production Save.
use super::*;
use eda_engine::substrate::ObjectId as Uuid;
use eda_engine::working_recovery::{RecoveryStore, RecoveryVersion};
use std::sync::mpsc;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
struct RecoveryState {
    generation: u64,
    dirty: bool,
}

#[derive(Default)]
pub(super) struct RecoveryWork {
    pub(super) restored_from: Option<(Uuid, std::fs::File)>,
    session: Option<Uuid>,
    owner: std::sync::Arc<std::sync::OnceLock<std::fs::File>>,
    interval: Option<Duration>,
    next: Option<Instant>,
    completed: Option<RecoveryState>,
    writing: Option<(Uuid, mpsc::Receiver<Result<Option<RecoveryState>>>)>,
}

fn store_directory() -> Result<PathBuf> {
    let state = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state")))
        .context("Recovery needs a user state directory")?;
    Ok(state.join("datum-eda/recovery"))
}

pub(super) fn lookup(
    root: &Path,
    model: &eda_engine::substrate::DesignModel,
) -> Result<Option<RecoveryVersion>> {
    let directory = store_directory()?;
    if !directory.join("working-recovery-v1.sqlite").try_exists()? {
        return Ok(None);
    }
    Ok(RecoveryStore::open(&directory)?.latest_for_model(root, model)?)
}

pub(super) fn claim(root: &Path, version: &RecoveryVersion) -> Result<std::fs::File> {
    Ok(RecoveryStore::open(&store_directory()?)?.claim_version(root, version)?)
}

/// Runs on the checkpoint worker after publication. A late timer write must
/// observe the saved watermark even when it is still opening its database.
pub(super) fn retire_saved(
    session: Uuid,
    generation: u64,
    restored_from: Option<Uuid>,
) -> Result<()> {
    let directory = store_directory()?;
    let mut store = RecoveryStore::open(&directory)?;
    store.retire_saved(session, generation)?;
    if let Some(old) = restored_from {
        store.discard(old)?;
    }
    Ok(())
}

impl Runtime {
    pub(super) fn has_session_recovery(&self) -> bool {
        self.recovery_work.owner.get().is_some()
            || self.recovery_work.writing.is_some()
            || self.recovery_work.restored_from.is_some()
    }

    pub(super) fn discard_working_recovery(&mut self) -> Result<()> {
        let directory = store_directory()?;
        if self.recovery_work.writing.is_some() || directory.exists() {
            let mut store = RecoveryStore::open(&directory)?;
            store.discard(self.native_edit.recovery_session_id)?;
            if let Some((old, _)) = &self.recovery_work.restored_from {
                store.discard(*old)?;
                self.recovery_work.restored_from = None;
            }
        }
        // If a subsequent handoff fails, further edits in this Project need a
        // fresh session identity: Discard permanently fences the previous one.
        self.native_edit.recovery_session_id = Uuid::new_v4();
        self.recovery_work.next = None;
        Ok(())
    }

    pub(super) fn poll_working_recovery(&mut self, now: Instant) -> Option<Instant> {
        if self.application_shutdown_started.is_some() {
            return None;
        }
        let handle = self.native_edit.working.as_ref()?.clone();
        let session = self.native_edit.recovery_session_id;
        let policy = self.global_preferences.recovery_policy.as_ref()?;
        let interval = if policy.get("recovery")?.as_bool()? {
            match policy.get("interval")?.as_str()? {
                "5m" => Some(Duration::from_secs(300)),
                "10m" => Some(Duration::from_secs(600)),
                "30m" => Some(Duration::from_secs(1800)),
                _ => None,
            }
        } else {
            None
        };
        let retained = policy.get("retained_versions")?.as_u64()?.try_into().ok()?;
        let work = &mut self.recovery_work;
        if work.session != Some(session) {
            work.owner = Default::default();
            work.completed = None;
        }
        if work.session != Some(session) || work.interval != interval {
            work.session = Some(session);
            work.interval = interval;
            work.next = interval.map(|interval| now + interval);
        }
        if let Some((writer_session, rx)) = &work.writing {
            let writer_session = *writer_session;
            match rx.try_recv() {
                Err(mpsc::TryRecvError::Empty) => return Some(now + Duration::from_millis(200)),
                result => {
                    work.writing = None;
                    match result.map_err(anyhow::Error::from).and_then(|saved| saved) {
                        Ok(state) if writer_session == session => work.completed = state,
                        Ok(_) => {}
                        Err(error) => self.log_console_refusal(
                            ConsoleFeedbackSource::Viewport,
                            format!("Project recovery failed: {error}"),
                        ),
                    }
                }
            }
        }
        let next = self.recovery_work.next?;
        if now < next {
            return Some(next);
        }
        self.recovery_work.next = Some(now + interval?);
        let root = self
            .workspace()
            .backing
            .as_ref()?
            .request
            .project_root
            .clone();
        let (tx, rx) = mpsc::channel();
        let owner = self.recovery_work.owner.clone();
        let restored_from = self.recovery_work.restored_from.as_ref().map(|(id, _)| *id);
        let completed = self.recovery_work.completed;
        self.recovery_work.writing = Some((session, rx));
        std::thread::spawn(move || {
            let result = (|| -> Result<Option<RecoveryState>> {
                let (snapshot, state) = {
                    let guard = handle
                        .lock()
                        .map_err(|_| anyhow::anyhow!("working session unavailable"))?;
                    let Some(design) = guard.as_ref() else {
                        return Ok(None);
                    };
                    let state = RecoveryState {
                        generation: design.generation(),
                        dirty: design.is_dirty(),
                    };
                    if completed == Some(state) {
                        return Ok(completed);
                    }
                    (state.dirty.then(|| design.snapshot()), state)
                };
                let Some(snap) = snapshot else {
                    // Undo can return to the saved state after a dirty recovery
                    // version was published. Advance the timer watermark too.
                    if owner.get().is_some() || restored_from.is_some() {
                        retire_saved(session, state.generation, restored_from)?;
                    }
                    return Ok(Some(state));
                };
                let base = snap.base();
                let records = snap
                    .model()
                    .journal
                    .get(base.journal.len()..)
                    .context("Recovery history does not extend its saved base")?;
                let version = RecoveryVersion {
                    session,
                    generation: snap.generation(),
                    project: base.project.project_id,
                    base_revision: base.model_revision.clone(),
                    base_tip: base.journal.last().map(|tx| tx.transaction_id),
                    records: records.to_vec(),
                };
                let mut store = RecoveryStore::open(&store_directory()?)?;
                if owner.get().is_none() {
                    let lock = store
                        .try_own(session)?
                        .context("Recovery session already in use")?;
                    let _ = owner.set(lock);
                }
                store.publish(&root, &version, retained)?;
                Ok(Some(state))
            })();
            let _ = tx.send(result);
        });
        Some(now + Duration::from_millis(200))
    }
}
