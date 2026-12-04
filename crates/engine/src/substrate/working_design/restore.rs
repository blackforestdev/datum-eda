use super::*;

impl WorkingDesign {
    /// Reconstruct an unpublished transaction suffix against its original saved base.
    pub fn restore(
        root: &Path,
        base_revision: &ModelRevision,
        base_tip: Option<Uuid>,
        project_id: Uuid,
        records: &[TransactionRecord],
    ) -> Result<Self, EngineError> {
        let mut design = Self::open(root)?;
        let base = design.model();
        if base.project.project_id != project_id
            || &base.model_revision != base_revision
            || base.journal.last().map(|t| t.transaction_id) != base_tip
        {
            return Err(EngineError::Operation(
                "Saved Project differs from the recovery base".into(),
            ));
        }
        for record in records {
            let actual = match record.transaction_kind {
                TransactionKind::Normal => design.edit(OperationBatch {
                    batch_id: record.batch_id,
                    expected_model_revision: Some(record.before_model_revision.clone()),
                    provenance: record.provenance.clone(),
                    operations: record.operations.clone(),
                })?,
                kind => design.compensate(kind, record.provenance.clone(), record.batch_id)?,
            };
            // Agent launch metadata was captured when the edit was accepted.
            // Restore it only after checking the canonical reconstructed transaction.
            let mut transaction = actual.transaction;
            transaction.agent_provenance = record.agent_provenance.clone();
            if &transaction != record {
                return Err(EngineError::Operation(
                    "Recovery transaction differs from the reconstructed edit".into(),
                ));
            }
            if let Some(agent) = &record.agent_provenance {
                super::super::commit::validate_agent_commit_provenance(agent)?;
            }
            Arc::make_mut(&mut design.snapshot.model)
                .journal
                .last_mut()
                .unwrap()
                .agent_provenance = record.agent_provenance.clone();
        }
        Ok(design)
    }
}
