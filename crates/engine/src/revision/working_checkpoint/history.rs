//! Build the existing native integrity chain against a private head. Copy only
//! the active generation and its referenced blobs to seed authority evaluation.
use std::{
    collections::BTreeMap,
    fs::{self, File},
    path::Path,
};

use super::super::{
    IntegrityGeneration, RevisionAuthorityStore, RevisionDesignCommitContext,
    RevisionDesignCommitInput, canonical::canonical_bytes, create_directory_durable,
    finalize_revision_design_commit_plan, prepare_revision_design_commit,
};
use super::WorkingShardChange;
use super::publication::{put_new, refusal};
use crate::{
    error::EngineError,
    substrate::{TransactionKind, TransactionRecord},
};
use uuid::Uuid;

fn install(source: &Path, dest: &Path) -> Result<(), EngineError> {
    let parent = dest
        .parent()
        .ok_or_else(|| refusal("missing integrity directory"))?;
    create_directory_durable(parent)?;
    match fs::hard_link(source, dest) {
        Ok(()) => File::open(parent)?.sync_all()?,
        Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {
            if !fs::symlink_metadata(dest)?.is_file()
                || !super::super::canonical::same_bytes(File::open(source)?, File::open(dest)?)?
            {
                return Err(refusal("immutable integrity object differs"));
            }
        }
        Err(err) => return Err(err.into()),
    }
    Ok(())
}

fn install_generation(
    from: &RevisionAuthorityStore,
    to: &RevisionAuthorityStore,
    generation: &IntegrityGeneration,
) -> Result<(), EngineError> {
    for digest in std::iter::once(&generation.transaction_blob)
        .chain(generation.authority_snapshot_blob.iter())
        .chain(
            generation
                .affected_shards
                .iter()
                .filter_map(|s| s.postimage_blob.as_ref()),
        )
    {
        install(&from.blob_path(digest), &to.blob_path(digest))?;
    }
    install(
        &from.generation_path(&generation.integrity_root),
        &to.generation_path(&generation.integrity_root),
    )
}

pub(super) struct History {
    live: RevisionAuthorityStore,
    private: RevisionAuthorityStore,
    project_id: Uuid,
    tip: Option<Uuid>,
}

impl History {
    pub(super) fn new(
        root: &Path,
        stage: &Path,
        project_id: Uuid,
        tip: Option<Uuid>,
    ) -> Result<Self, EngineError> {
        let live = RevisionAuthorityStore::new(root);
        // Walk each controlled directory so an intermediate symlink cannot
        // redirect immutable history installation outside the writer lease.
        for relative in [
            ".datum/revision/v1",
            ".datum/revision/v1/blobs",
            ".datum/revision/v1/blobs/sha256",
            ".datum/revision/v1/generations",
        ] {
            create_directory_durable(root.join(relative))?;
        }
        let private = RevisionAuthorityStore::from_store_root(stage.join("history"));
        create_directory_durable(&private.root)?;
        if let Some(head) = live.read_head().transpose()? {
            let generation =
                serde_json::from_slice(&fs::read(live.generation_path(&head.integrity_root))?)?;
            install_generation(&live, &private, &generation)?;
            put_new(&private.root.join("head.json"), &canonical_bytes(&head)?)?;
        }
        Ok(Self {
            live,
            private,
            project_id,
            tip,
        })
    }
    pub(super) fn push(
        &mut self,
        record: &TransactionRecord,
        images: &BTreeMap<String, WorkingShardChange>,
    ) -> Result<IntegrityGeneration, EngineError> {
        let context = match record.transaction_kind {
            TransactionKind::Normal => RevisionDesignCommitContext::Normal,
            TransactionKind::Undo => RevisionDesignCommitContext::Undo,
            TransactionKind::Redo => RevisionDesignCommitContext::Redo,
        };
        let input = RevisionDesignCommitInput {
            related_transaction: record.undo_of.or(record.redo_of),
            ..Default::default()
        };
        let plan = prepare_revision_design_commit(&self.private, self.project_id, context, &input)?;
        let authority =
            finalize_revision_design_commit_plan(plan, self.project_id, record.transaction_id)?;
        let postimages = images.iter().map(|(path, change)| {
            (
                path.clone(),
                change
                    .value
                    .as_deref()
                    .map(super::super::store::IntegrityImage::Json),
            )
        });
        let generation = self.private.stage_transaction_images(
            self.project_id,
            record,
            self.tip,
            postimages,
            authority.as_ref(),
        )?;
        let data = generation.generation.clone();
        generation.promote()?;
        install_generation(&self.private, &self.live, &data)?;
        self.tip = Some(record.transaction_id);
        Ok(data)
    }
    pub(super) fn blob(&self, hash: &super::super::AlgorithmQualifiedDigest) -> std::path::PathBuf {
        self.live.blob_path(hash)
    }
    pub(super) fn head(&self) -> Result<Vec<u8>, EngineError> {
        Ok(fs::read(self.private.root.join("head.json"))?)
    }
}
