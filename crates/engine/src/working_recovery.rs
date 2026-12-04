//! Recovery versions live in the user's state directory, outside the saved Project.
use crate::error::EngineError;
use crate::substrate::{ModelRevision, TransactionRecord};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// Only the accepted journal suffix is stored. Replaying it requires the matching saved base.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RecoveryVersion {
    pub session: Uuid,
    pub project: Uuid,
    pub generation: u64,
    pub base_revision: ModelRevision,
    pub base_tip: Option<Uuid>,
    pub records: Vec<TransactionRecord>,
}

pub struct RecoveryStore(Connection, PathBuf);

impl RecoveryStore {
    pub fn open(state_dir: &Path) -> Result<Self, EngineError> {
        use std::os::unix::fs::DirBuilderExt;
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(state_dir)?;
        let connection = Connection::open(state_dir.join("working-recovery-v1.sqlite"))?;
        connection.execute_batch(
            "PRAGMA synchronous=FULL;
             CREATE TABLE IF NOT EXISTS sessions (
                 id TEXT PRIMARY KEY, saved INTEGER, discarded INTEGER NOT NULL DEFAULT 0
             );
             CREATE TABLE IF NOT EXISTS versions (
                 sequence INTEGER PRIMARY KEY AUTOINCREMENT,
                 root BLOB NOT NULL, project TEXT NOT NULL, session TEXT NOT NULL,
                 generation INTEGER NOT NULL, payload BLOB NOT NULL,
                 UNIQUE(session, generation)
             );
             CREATE INDEX IF NOT EXISTS recovery_by_project ON versions(root, project, sequence);",
        )?;
        Ok(Self(connection, state_dir.to_owned()))
    }

    pub fn publish(
        &mut self,
        root: &Path,
        version: &RecoveryVersion,
        retained: u16,
    ) -> Result<(), EngineError> {
        let path = root.canonicalize()?;
        let session = version.session.to_string();
        let payload = serde_json::to_vec(version)?;
        let tx = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute("INSERT OR IGNORE INTO sessions(id) VALUES (?1)", [&session])?;
        // A write may finish after Save, Discard, or a newer timer tick.
        tx.execute(
            "INSERT OR IGNORE INTO versions(root, project, session, generation, payload)
             SELECT ?1, ?2, id, ?4, ?5 FROM sessions WHERE id=?3 AND discarded=0
             AND (saved IS NULL OR saved < ?4)
             AND NOT EXISTS (SELECT 1 FROM versions WHERE session=?3 AND generation>=?4)",
            params![
                path.as_os_str().as_encoded_bytes(),
                version.project.to_string(),
                session,
                version.generation,
                payload
            ],
        )?;
        tx.execute(
            "DELETE FROM versions WHERE session=?1 AND sequence NOT IN
             (SELECT sequence FROM versions WHERE session=?1 ORDER BY generation DESC LIMIT ?2)",
            params![session, retained.max(1)],
        )?;
        #[cfg(test)]
        crash_tests::interrupt_pending_recovery(version.session);
        tx.commit()?;
        Ok(())
    }

    /// Returns the last complete version for this particular copy of the Project.
    /// The caller verifies its base revision and tip before replay.
    pub fn latest(
        &self,
        root: &Path,
        project: Uuid,
    ) -> Result<Option<RecoveryVersion>, EngineError> {
        self.find_version(root, project, |_| Some(true))
    }

    /// Prefer outstanding edits that can be replayed against this saved copy.
    /// Keep an externally diverged version available when none can be replayed.
    pub fn latest_for_model(
        &self,
        root: &Path,
        model: &crate::substrate::DesignModel,
    ) -> Result<Option<RecoveryVersion>, EngineError> {
        self.find_version(root, model.project.project_id, |version| {
            version
                .remaining_after(model)
                .map(|remaining| !remaining.is_empty())
        })
    }

    fn find_version(
        &self,
        root: &Path,
        project: Uuid,
        applicable: impl Fn(&RecoveryVersion) -> Option<bool>,
    ) -> Result<Option<RecoveryVersion>, EngineError> {
        let mut diverged = None;
        let path = root.canonicalize()?;
        let mut candidates = self.0.prepare("SELECT session, max(sequence) AS last FROM versions WHERE root=?1 AND project=?2 GROUP BY session ORDER BY last DESC")?;
        let sessions = candidates.query_map(
            params![path.as_os_str().as_encoded_bytes(), project.to_string()],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)),
        )?;
        for session in sessions {
            let (id, seq) = session?;
            let id = Uuid::parse_str(&id)
                .map_err(|_| EngineError::Validation("Invalid recovery session ID".into()))?;
            if let Some(_released) = self.try_own(id)? {
                let payload: Option<Vec<u8>> = self
                    .0
                    .query_row(
                        "SELECT payload FROM versions WHERE sequence=?1",
                        [seq],
                        |row| row.get(0),
                    )
                    .optional()?;
                if let Some(bytes) = payload {
                    let version = serde_json::from_slice(&bytes)?;
                    match applicable(&version) {
                        Some(true) => return Ok(Some(version)),
                        None if diverged.is_none() => diverged = Some(version),
                        _ => {}
                    }
                }
            }
        }
        Ok(diverged)
    }

    /// Claim the exact version offered by a chooser. Its previous owner may
    /// have restored, retired or superseded it while the chooser was open.
    pub fn claim_version(
        &self,
        root: &Path,
        version: &RecoveryVersion,
    ) -> Result<File, EngineError> {
        let owner = self.try_own(version.session)?.ok_or_else(|| {
            EngineError::Operation("This recovery copy is already open in another editor".into())
        })?;
        let root = root.canonicalize()?;
        let current: Option<Vec<u8>> = self.0.query_row(
            "SELECT payload FROM versions WHERE root=?1 AND project=?2 AND session=?3 ORDER BY generation DESC LIMIT 1",
            params![root.as_os_str().as_encoded_bytes(), version.project.to_string(), version.session.to_string()],
            |row| row.get(0),
        ).optional()?;
        if current.as_deref() != Some(&serde_json::to_vec(version)?[..]) {
            return Err(EngineError::Operation("The offered recovery copy changed. Reopen the Project to refresh recovery choices.".into()));
        }
        Ok(owner)
    }

    /// An open editor keeps this descriptor alive while its recovery versions are eligible.
    /// Process exit releases it, including abnormal termination.
    pub fn try_own(&self, session: Uuid) -> Result<Option<File>, EngineError> {
        use std::os::unix::fs::OpenOptionsExt;
        let file = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(self.1.join(format!("{session}.lock")))?;
        match file.try_lock() {
            Ok(()) => Ok(Some(file)),
            Err(std::fs::TryLockError::WouldBlock) => Ok(None),
            Err(std::fs::TryLockError::Error(e)) => Err(e.into()),
        }
    }

    pub fn retire_saved(&mut self, session: Uuid, generation: u64) -> Result<(), EngineError> {
        let id = session.to_string();
        let tx = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO sessions(id, saved) VALUES (?1, ?2)
                    ON CONFLICT(id) DO UPDATE SET saved=max(coalesce(saved,0),excluded.saved)",
            params![id, generation],
        )?;
        tx.execute(
            "DELETE FROM versions WHERE session=?1 AND generation<=?2",
            params![id, generation],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn discard(&mut self, session: Uuid) -> Result<(), EngineError> {
        let id = session.to_string();
        let tx = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO sessions(id, discarded) VALUES (?1, 1)
                    ON CONFLICT(id) DO UPDATE SET discarded=1",
            [&id],
        )?;
        tx.execute("DELETE FROM versions WHERE session=?1", [&id])?;
        tx.commit()?;
        Ok(())
    }
}

impl RecoveryVersion {
    /// A previous Save can cover a prefix of the capture while the timer was writing.
    pub fn remaining_after<'a>(
        &'a self,
        saved: &crate::substrate::DesignModel,
    ) -> Option<&'a [TransactionRecord]> {
        if saved.project.project_id != self.project {
            return None;
        }
        let start = match self.base_tip {
            None => 0,
            Some(tip) => {
                saved
                    .journal
                    .iter()
                    .position(|record| record.transaction_id == tip)?
                    + 1
            }
        };
        let covered = saved.journal.get(start..)?;
        if !self.records.starts_with(covered) {
            return None;
        }
        let revision = covered
            .last()
            .map(|record| &record.after_model_revision)
            .unwrap_or(&self.base_revision);
        (revision == &saved.model_revision).then(|| &self.records[covered.len()..])
    }
}

#[cfg(test)]
#[path = "working_recovery_crash_tests.rs"]
mod crash_tests;
