//! An attached editor's canonical model and its unpublished transaction suffix.
use super::*;
use std::sync::Arc;

mod apply;
mod edit;
mod restore;
type Postimages = BTreeMap<String, Arc<serde_json::Value>>;

mod sources;
pub(super) use sources::WorkingSources;

/// One immutable capture for readers and checkpoint writers.
#[derive(Clone)]
pub struct WorkingSnapshot {
    root: PathBuf,
    session: Uuid,
    generation: u64,
    state: Option<Uuid>,
    base: Arc<DesignModel>,
    model: Arc<DesignModel>,
    postimages: Vec<Arc<Postimages>>,
    library: Option<Arc<super::library_asset_resolver::LibraryAssetSnapshot>>,
}

impl WorkingSnapshot {
    pub fn generation(&self) -> u64 {
        self.generation
    }
    pub fn model(&self) -> &DesignModel {
        &self.model
    }
    pub fn base(&self) -> &DesignModel {
        &self.base
    }
    pub fn inspect_library(&self) -> Result<serde_json::Value, EngineError> {
        use crate::api::native_write::{
            library_assets::inspect_working_library, registry::NativeWriteContext,
        };
        let context = NativeWriteContext {
            model: self.model(),
            project_root: &self.root,
        };
        inspect_working_library(&context, self.library.as_deref())
    }
    /// Publish this capture to the Project that supplied its saved base.
    pub fn save(&self, root: &Path) -> Result<(), EngineError> {
        if root.canonicalize()? != self.root {
            return Err(EngineError::Operation(
                "Save target differs from the attached Project".into(),
            ));
        }
        crate::revision::save_working_checkpoint(
            &self.root,
            self.base(),
            self.model(),
            self.generations(),
        )
    }
    /// A queued Save may have captured its edits while the previous Save was still writing.
    pub fn after_saved(&self, previous: &Self) -> Result<Self, EngineError> {
        let covered = self.covered_by(previous)?;
        let mut next = self.clone();
        next.postimages.drain(..covered);
        next.base = previous.model.clone();
        Ok(next)
    }
    fn covered_by(&self, completed: &Self) -> Result<usize, EngineError> {
        if self.session == completed.session
            && completed.generation <= self.generation
            && let Some(covered) = completed
                .model
                .journal
                .len()
                .checked_sub(self.base.journal.len())
            && covered <= self.postimages.len()
        {
            return Ok(covered);
        }
        Err(EngineError::Operation(
            "Save does not extend the completed checkpoint".into(),
        ))
    }
    pub fn generations(
        &self,
    ) -> impl Iterator<
        Item = (
            &TransactionRecord,
            &BTreeMap<String, Arc<serde_json::Value>>,
        ),
    > {
        self.model.journal[self.base.journal.len()..]
            .iter()
            .zip(self.postimages.iter().map(Arc::as_ref))
    }
}

impl DesignModel {
    /// An attached editor projects this immutable generation, including any edits since Save.
    pub fn is_working_generation(&self) -> bool {
        self.working_sources.is_some()
    }
}

pub struct WorkingDesign {
    snapshot: WorkingSnapshot,
    saved_state: Option<Uuid>,
    // A compensating transaction returns to the state immediately before its target.
    previous_states: BTreeMap<Uuid, Option<Uuid>>,
}

impl WorkingDesign {
    pub fn open(root: &Path) -> Result<Self, EngineError> {
        let canonical_root = root.canonicalize()?;
        let root = canonical_root.as_path();
        let lease = crate::revision::ProjectWriteLease::acquire(root)?;
        let (mut model, library) =
            ProjectResolver::new(root).resolve_with_library_profile(&lease)?;
        if model.journal_cursor.applied_transaction_count != model.journal.len()
            || model.diagnostics.iter().any(|d| {
                d.code.starts_with("journal_") || d.code == "revision_integrity_unavailable"
            })
        {
            return Err(EngineError::Operation(
                "Cannot edit a Project with incomplete journal integrity".into(),
            ));
        }
        model.journal_history_targets()?;
        let mut previous_states = BTreeMap::new();
        let mut state = None;
        for tx in &model.journal {
            previous_states.insert(tx.transaction_id, state);
            state = state_after(tx, &previous_states)?;
        }
        model.working_sources = Some(WorkingSources::new(root, &model.source_shards));
        let model = Arc::new(model);
        Ok(Self {
            snapshot: WorkingSnapshot {
                root: canonical_root,
                session: Uuid::new_v4(),
                generation: 0,
                state,
                base: model.clone(),
                model,
                postimages: Vec::new(),
                library: library.map(Arc::new),
            },
            saved_state: state,
            previous_states,
        })
    }
    pub fn model(&self) -> &DesignModel {
        self.snapshot.model()
    }
    /// Share the immutable accepted generation with an editor or background reader.
    pub fn shared_model(&self) -> Arc<DesignModel> {
        self.snapshot.model.clone()
    }
    pub fn snapshot(&self) -> WorkingSnapshot {
        self.snapshot.clone()
    }
    pub fn generation(&self) -> u64 {
        self.snapshot.generation
    }
    pub fn is_dirty(&self) -> bool {
        self.snapshot.state != self.saved_state
    }
    pub fn acknowledge_saved(&mut self, snapshot: &WorkingSnapshot) -> Result<(), EngineError> {
        let covered = self.snapshot.covered_by(snapshot)?;
        self.snapshot.postimages.drain(..covered);
        self.snapshot.base = snapshot.model.clone();
        self.saved_state = snapshot.state;
        Ok(())
    }
    pub fn edit(&mut self, batch: OperationBatch) -> Result<CommitReport, EngineError> {
        self.apply(batch, TransactionKind::Normal, None)
    }
    pub fn undo(&mut self, provenance: CommitProvenance) -> Result<CommitReport, EngineError> {
        self.compensate(TransactionKind::Undo, provenance, Uuid::new_v4())
    }
    pub fn redo(&mut self, provenance: CommitProvenance) -> Result<CommitReport, EngineError> {
        self.compensate(TransactionKind::Redo, provenance, Uuid::new_v4())
    }
    fn compensate(
        &mut self,
        kind: TransactionKind,
        provenance: CommitProvenance,
        batch_id: Uuid,
    ) -> Result<CommitReport, EngineError> {
        let target = self
            .model()
            .journal_history_targets()?
            .target(kind)
            .cloned()
            .ok_or_else(|| {
                EngineError::Operation(format!("No transaction available for {kind:?}"))
            })?;
        for op in &target.operations {
            edit::Edit::classify(op)?;
        }
        let batch = OperationBatch {
            batch_id,
            expected_model_revision: Some(self.model().model_revision.clone()),
            provenance,
            operations: target.inverse_operations.clone(),
        };
        self.apply(batch, kind, Some(&target))
    }
}

fn state_after(
    tx: &TransactionRecord,
    previous: &BTreeMap<Uuid, Option<Uuid>>,
) -> Result<Option<Uuid>, EngineError> {
    match tx.undo_of.or(tx.redo_of) {
        None => Ok(Some(tx.transaction_id)),
        Some(id) => previous
            .get(&id)
            .copied()
            .ok_or_else(|| EngineError::Operation("Missing working history target".into())),
    }
}
