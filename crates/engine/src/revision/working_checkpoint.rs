//! Explicit interactive Save. Per-gesture native integrity records are built
//! without advancing the live head. A single versioned redo intent covers every
//! production postimage, including journal, integrity head and history cursor.
//!
//! Quiesce older processes before enabling this writer. Their blocking
//! check-completion resolver examines write.lock before waiting on writer.lock.
//! On interruption, reopen with the checkpoint-aware engine once to finish the
//! intent. After retirement, the Project is readable/writable by native v1
//! clients using the original manifest, shard, journal, cursor and head formats.
//! The staged intent stays v1 for its original set of write destinations. A
//! deletion or a newly supported source family requires v2. Both versions use
//! the same stable fence. A v1 reader refuses the v2-only intent by failing to
//! find its required v1 manifest until a v2 reader completes publication.
mod changes;
mod history;
mod io;
mod publication;
mod verify;

use super::{
    ProjectWriteLease, canonical::canonical_bytes, create_directory_durable, transaction_tip,
};
use crate::{
    error::EngineError,
    substrate::{DesignModel, JOURNAL_RELATIVE_PATH, ProjectResolver, TransactionRecord},
};
pub(crate) use changes::WorkingShardChange;
use changes::{Changes, ShardChanges};
use history::History;
pub(crate) use publication::recover;
use publication::{Publication, refusal};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    path::Path,
    sync::Arc,
};
use uuid::Uuid;

type ShardImages = BTreeMap<String, Arc<serde_json::Value>>;

fn same_checkpoint(actual: &DesignModel, expected: &DesignModel) -> bool {
    actual.project.project_id == expected.project.project_id
        && actual.model_revision == expected.model_revision
        && actual
            .source_shards
            .iter()
            .map(|s| (&s.relative_path, &s.content_hash))
            .eq(expected
                .source_shards
                .iter()
                .map(|s| (&s.relative_path, &s.content_hash)))
        && actual.journal == expected.journal
        && actual.journal_cursor == expected.journal_cursor
}

pub(crate) fn save_working_checkpoint<'a>(
    root: &Path,
    base: &DesignModel,
    model: &DesignModel,
    generations: impl Iterator<Item = (&'a TransactionRecord, &'a ShardImages)>,
) -> Result<(), EngineError> {
    let changes = generations.map(|(record, images)| {
        let mut changes = ShardChanges::new();
        for (path, value) in images {
            let head = model
                .source_shards
                .iter()
                .find(|s| &s.relative_path == path)
                .ok_or_else(|| refusal("unknown captured source"))?;
            changes.insert(
                path.clone(),
                WorkingShardChange {
                    kind: head.kind.clone(),
                    value: Some(value.clone()),
                },
            );
        }
        Ok((record, changes))
    });
    save_working_checkpoint_changes(root, base, model, changes)
}

pub(crate) fn save_working_checkpoint_changes<'a>(
    root: &Path,
    base: &DesignModel,
    model: &DesignModel,
    generations: impl Iterator<Item = Result<(&'a TransactionRecord, ShardChanges), EngineError>>,
) -> Result<(), EngineError> {
    let root = root.canonicalize()?;
    let lease = ProjectWriteLease::acquire(&root)?;
    let resolver = ProjectResolver::new(&root);
    let fresh = if io::framed_journal(&root)? {
        resolver.resolve_with_lease(&lease)?
    } else {
        resolver.resolve_for_write_with_lease(&lease)?
    };
    if fresh
        .diagnostics
        .iter()
        .any(|d| d.code == "revision_integrity_unavailable" || d.code.starts_with("journal_"))
    {
        return Err(refusal(
            "saved journal or integrity history requires reconciliation",
        ));
    }
    if fresh.source_shards.iter().any(|s| {
        matches!(
            s.kind,
            crate::substrate::SourceShardKind::BoardRoot
                | crate::substrate::SourceShardKind::ProjectManifest
                | crate::substrate::SourceShardKind::SchematicSheet
        ) && s.dirty_state != crate::substrate::SourceShardDirtyState::Clean
    }) {
        return Err(refusal(
            "persisted Project shards differ from their journal",
        ));
    }
    if same_checkpoint(&fresh, model) {
        return Ok(());
    }
    if !same_checkpoint(&fresh, base)
        || model.project.project_id != base.project.project_id
        || !model.journal.starts_with(&base.journal)
        || model.journal_cursor.applied_transaction_count != model.journal.len()
    {
        return Err(refusal("persisted Project changed before Save"));
    }
    drop(fresh);
    let added = &model.journal[base.journal.len()..];
    let last = added
        .last()
        .ok_or_else(|| refusal("changed state has no accepted history"))?;
    if last.after_model_revision != model.model_revision {
        return Err(refusal("snapshot revision differs from final transaction"));
    }
    let revision = root.join(".datum/revision");
    let stage = revision.join(format!("prepare-save-{}", Uuid::new_v4()));
    create_directory_durable(&stage)?;
    let result = (|| {
        let mut intent = Publication::new(model.project.project_id);
        let mut history = History::new(
            &root,
            &stage,
            model.project.project_id,
            transaction_tip(&base.journal),
        )?;
        let mut journal = io::Journal::open(&root, &stage)?;
        let mut manifest = serde_json::from_slice(&fs::read(root.join("project.json"))?)?;
        let mut latest = Changes::default();
        let mut expected = added.iter();
        let mut revision_before = &base.model_revision;
        for generation in generations {
            let (record, images) = generation?;
            latest.validate(&root, base, &images)?;
            if Some(record) != expected.next() || &record.before_model_revision != revision_before {
                return Err(refusal("checkpoint history discontinuity"));
            }
            revision_before = &record.after_model_revision;
            let header = crate::substrate::working_manifest_postimage(
                &manifest,
                model.project.project_id,
                &record.operations,
            )?;
            if header.as_ref() != images.get("project.json").and_then(|s| s.value.as_deref()) {
                return Err(refusal(
                    "manifest postimage differs from its typed header edits",
                ));
            }
            if let Some(header) = header {
                manifest = header;
            }
            let staged = history.push(record, &images)?;
            latest.record(&staged, &images);
            journal.push(record)?;
        }
        if expected.next().is_some() {
            return Err(refusal("missing checkpoint history"));
        }
        latest.stage(&root, &stage, base, model, &history, &mut intent)?;
        intent.add_staged(
            &root,
            &stage,
            JOURNAL_RELATIVE_PATH,
            None,
            Some(&journal.finish()?),
        )?;
        intent.add(
            &root,
            &stage,
            ".datum/revision/v1/head.json",
            &history.head()?,
        )?;
        intent.add(
            &root,
            &stage,
            ".datum/journal/cursor.json",
            &canonical_bytes(&model.journal_cursor)?,
        )?;
        intent.prepare(&stage)?;
        #[cfg(test)]
        interrupt_writer("prepared");
        lease.validate(&root)?;
        fs::rename(&stage, revision.join("write.lock"))?;
        let confirmed = (|| {
            File::open(&revision)?.sync_all()?;
            recover(&root)?;
            let reopened = resolver.resolve_with_lease(&lease)?;
            if !same_checkpoint(&reopened, model)
                || reopened.diagnostics.iter().any(|d| {
                    d.code == "revision_integrity_unavailable" || d.code.starts_with("journal_")
                })
            {
                return Err(refusal("published checkpoint could not be confirmed"));
            }
            Ok(())
        })();
        confirmed.map_err(|error: EngineError| EngineError::CommitOutcomeUncertain {
            transaction_id: last.transaction_id,
            batch_id: last.batch_id,
            message: error.to_string(),
        })
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(stage);
    }
    result
}

#[cfg(test)]
fn interrupt_writer(point: &str) {
    if std::env::var("DATUM_TEST_CHECKPOINT_STOP").as_deref() == Ok(point) {
        std::process::Command::new("kill")
            .args(["-KILL", &std::process::id().to_string()])
            .status()
            .unwrap();
        unreachable!("writer must be killed at the requested boundary");
    }
}
