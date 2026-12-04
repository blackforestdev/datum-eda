use super::*;

impl WorkingDesign {
    pub(super) fn apply(
        &mut self,
        batch: OperationBatch,
        kind: TransactionKind,
        target: Option<&TransactionRecord>,
    ) -> Result<CommitReport, EngineError> {
        let model = self.model();
        if batch.expected_model_revision.as_ref() != Some(&model.model_revision) {
            return Err(EngineError::Operation(
                "Working Project revision changed".into(),
            ));
        }
        if model.journal.iter().any(|tx| tx.batch_id == batch.batch_id) {
            return Err(EngineError::Operation(
                "Duplicate working batch identity".into(),
            ));
        }
        super::super::commit::validate_object_revision_guards(model, &batch.operations)?;
        let batch = super::super::commit::batch_without_object_revision_guards(batch)?;
        super::super::commit::validate_direct_commit_proposal_policy(
            &batch,
            kind,
            super::super::commit::CommitPolicyContext::Direct,
        )?;
        // The journal owner requires a current canonical profile-4 source for a
        // placement with bound pads. The captured descriptor pins the original bytes.
        if super::super::component_pad_source::touches_batch(model, &batch)? {
            let head = model
                .source_shards
                .iter()
                .find(|s| s.kind == SourceShardKind::BoardRoot)
                .ok_or_else(|| EngineError::Operation("Missing Board source".into()))?;
            let board = model.capture_source_shard_value(head.shard_id)?;
            if board["schema_version"].as_u64() != Some(4)
                || super::super::journal::canonical_json_hash(&board)? != head.content_hash
            {
                return Err(EngineError::Operation(
                    "Current canonical profile-4 board preimage required".into(),
                ));
            }
        }
        if kind == TransactionKind::Normal {
            super::super::process_operations::fabrication::validate_batch(model, &batch)?;
        }
        let mut sources = BTreeMap::new();
        let mut inverses = BTreeMap::new();
        let mut membership = BTreeMap::new();
        for op in &batch.operations {
            let edit = super::edit::Edit::classify(op)?;
            let owning = edit.source_id(model, &mut membership)?;
            let source = match sources.entry(owning) {
                std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::btree_map::Entry::Vacant(entry) => {
                    let value = if self.snapshot.library.is_some() && edit.is_manifest() {
                        let limits = super::super::library_asset_resolver::server_policy()?;
                        model
                            .capture_source_shard_value_bounded(
                                &self.snapshot.root,
                                owning,
                                limits.metadata_bytes,
                            )?
                            .0
                    } else {
                        model.capture_source_shard_value(owning)?
                    };
                    entry.insert(value)
                }
            };
            edit.apply(model, kind, source, op, inverses.entry(owning).or_default())?;
        }
        // The durable journal orders inverses by source partition, then
        // reverses each transaction. Keep the same order for mixed-pane batches.
        let mut inverse: Vec<_> = model
            .source_shards
            .iter()
            .filter_map(|head| inverses.remove(&head.shard_id))
            .flatten()
            .collect();
        inverse.reverse();
        let mut candidate = model.clone();
        let mut report = candidate.commit_without_direct_policy(batch)?;
        let mut images = Postimages::new();
        for (id, value) in sources {
            let head = candidate
                .source_shards
                .iter_mut()
                .find(|s| s.shard_id == id)
                .expect("validated source");
            let bytes = format!(
                "{}\n",
                crate::ir::serialization::to_json_deterministic(&value)?
            );
            head.content_hash = sha256_hex(bytes.as_bytes());
            head.schema_version = value["schema_version"].as_u64();
            let value = Arc::new(value);
            images.insert(head.relative_path.clone(), value.clone());
            candidate
                .working_sources
                .as_mut()
                .expect("attached working model")
                .replace(id, value, bytes.len());
        }
        let tx = &mut report.transaction;
        tx.transaction_kind = kind;
        tx.inverse_operations = target.map_or(inverse, |t| t.operations.clone());
        match kind {
            TransactionKind::Undo => tx.undo_of = target.map(|t| t.transaction_id),
            TransactionKind::Redo => tx.redo_of = target.map(|t| t.transaction_id),
            TransactionKind::Normal => (),
        }
        *candidate.journal.last_mut().expect("accepted transaction") = tx.clone();
        super::super::commit::refresh_journaled_report_revision(&mut candidate, &mut report, None)?;
        candidate.journal_cursor.applied_transaction_count = candidate.journal.len();
        let candidate = Arc::new(candidate);
        if let Some(library) = &self.snapshot.library {
            super::super::library_asset_journal_ops::admission::validate_working_edit(
                &self.snapshot.root,
                model,
                candidate.clone(),
                library,
                &report.transaction.operations,
            )?;
        }
        let tx = &report.transaction;
        let state = state_after(tx, &self.previous_states)?;
        self.previous_states
            .insert(tx.transaction_id, self.snapshot.state);
        self.snapshot.state = state;
        self.snapshot.generation += 1;
        self.snapshot.model = candidate;
        self.snapshot.postimages.push(Arc::new(images));
        Ok(report)
    }
}
