//! Retain only the last immutable blob identity per touched path. Its bytes
//! belong to the native integrity store, including intermediate gestures.
use super::super::{AlgorithmQualifiedDigest, IntegrityGeneration};
use super::{
    history::History,
    io::{digest, new_file},
    publication::{Publication, destination, refusal, validate_deletion},
};
use crate::{
    error::EngineError,
    substrate::{DesignModel, SourceShardKind, validate_source_shard_ownership_path},
};
use serde_json::Value;
use std::{collections::BTreeMap, fs::File, path::Path, sync::Arc};

#[derive(Clone)]
pub(crate) struct WorkingShardChange {
    pub(crate) kind: SourceShardKind,
    pub(crate) value: Option<Arc<Value>>,
}

pub(super) type ShardChanges = BTreeMap<String, WorkingShardChange>;

#[derive(Default)]
pub(super) struct Changes(BTreeMap<String, (SourceShardKind, Option<AlgorithmQualifiedDigest>)>);

impl Changes {
    pub(super) fn validate(
        &self,
        root: &Path,
        base: &DesignModel,
        images: &ShardChanges,
    ) -> Result<(), EngineError> {
        for (path, change) in images {
            validate_source_shard_ownership_path(&change.kind, path)?;
            if change.value.is_none() {
                validate_deletion(path, Some(&change.kind))?;
            }
            let (present, kind) = if let Some((kind, prior)) = self.0.get(path) {
                (prior.is_some(), Some(kind))
            } else {
                let prior = base.source_shards.iter().find(|s| s.relative_path == *path);
                let expected =
                    prior.map(|s| AlgorithmQualifiedDigest(format!("sha256:{}", s.content_hash)));
                let actual = digest(&destination(root, path, Some(&change.kind))?)?;
                if actual != expected {
                    return Err(refusal(
                        "source preimage changed or creation collides with an existing file",
                    ));
                }
                (prior.is_some(), prior.map(|s| &s.kind))
            };
            if (present && kind.is_some_and(|kind| kind != &change.kind))
                || (!present && change.value.is_none())
            {
                return Err(refusal(
                    "source identity or existence differs from its checkpoint history",
                ));
            }
        }
        Ok(())
    }
    pub(super) fn record(&mut self, generation: &IntegrityGeneration, images: &ShardChanges) {
        for shard in &generation.affected_shards {
            self.0.insert(
                shard.relative_path.clone(),
                (
                    images[&shard.relative_path].kind.clone(),
                    shard.postimage_blob.clone(),
                ),
            );
        }
    }
    pub(super) fn stage(
        self,
        root: &Path,
        stage: &Path,
        base: &DesignModel,
        model: &DesignModel,
        history: &History,
        publication: &mut Publication,
    ) -> Result<(), EngineError> {
        let before: BTreeMap<_, _> = base
            .source_shards
            .iter()
            .map(|s| (&s.relative_path, (&s.kind, &s.content_hash)))
            .collect();
        let final_heads: BTreeMap<_, _> = model
            .source_shards
            .iter()
            .map(|s| (&s.relative_path, (&s.kind, &s.content_hash)))
            .collect();
        for path in before.keys().chain(final_heads.keys()) {
            if before.get(path) != final_heads.get(path) && !self.0.contains_key(*path) {
                return Err(refusal("checkpoint history omits a changed source"));
            }
        }
        for (path, (kind, hash)) in self.0 {
            let original = before
                .get(&path)
                .map(|(_, hash)| AlgorithmQualifiedDigest(format!("sha256:{hash}")));
            if digest(&destination(root, &path, Some(&kind))?)? != original {
                return Err(refusal("source changed during checkpoint staging"));
            }
            let head = model.source_shards.iter().find(|s| s.relative_path == path);
            let expected =
                head.map(|s| AlgorithmQualifiedDigest(format!("sha256:{}", s.content_hash)));
            if hash != expected || head.is_some_and(|s| s.kind != kind) {
                return Err(refusal(
                    "captured source differs from the final checkpoint model",
                ));
            }
            let source = if let Some(hash) = hash {
                // Production must never share a writable inode with an immutable blob.
                let source = stage.join("next-postimage");
                let mut file = new_file(&source)?;
                std::io::copy(&mut File::open(history.blob(&hash))?, &mut file)?;
                file.sync_all()?;
                Some(source)
            } else {
                None
            };
            publication.add_staged(root, stage, &path, Some(&kind), source.as_deref())?;
        }
        Ok(())
    }
}
