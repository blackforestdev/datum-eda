//! Bind new source destinations and tombstones to the native per-gesture
//! integrity chain before allowing recovery to change their production paths.
use super::{
    super::{
        AffectedShardAction, AlgorithmQualifiedDigest, IntegrityGeneration, IntegrityHead,
        RevisionAuthorityStore,
    },
    publication::{Publication, refusal},
};
use crate::{error::EngineError, substrate::JOURNAL_RELATIVE_PATH};
use std::{collections::BTreeMap, fs::File, path::Path};

pub(super) fn sources(root: &Path, marker: &Path, intent: &Publication) -> Result<(), EngineError> {
    let index = intent
        .files
        .iter()
        .position(|entry| entry.relative == ".datum/revision/v1/head.json")
        .ok_or_else(|| refusal("source checkpoint has no native integrity head"))?;
    let head: IntegrityHead = serde_json::from_reader(File::open(marker.join(index.to_string()))?)?;
    if head.project_id != intent.project_id {
        return Err(refusal("checkpoint integrity head differs from Project"));
    }
    let mut sources: BTreeMap<&str, Option<&AlgorithmQualifiedDigest>> = intent
        .files
        .iter()
        .filter(|f| {
            !matches!(
                f.relative.as_str(),
                JOURNAL_RELATIVE_PATH
                    | ".datum/revision/v1/head.json"
                    | ".datum/journal/cursor.json"
            )
        })
        .map(|f| (f.relative.as_str(), f.after.as_ref()))
        .collect();
    let store = RevisionAuthorityStore::new(root);
    let mut next = Some(head.integrity_root);
    let mut transaction = Some(head.transaction_id);
    while !sources.is_empty() {
        let hash =
            next.ok_or_else(|| refusal("checkpoint source is missing from native history"))?;
        let generation: IntegrityGeneration =
            serde_json::from_reader(File::open(store.generation_path(&hash))?)?;
        if generation.integrity_root != hash
            || generation.project_id != head.project_id
            || Some(generation.transaction_id) != transaction
        {
            return Err(refusal("invalid checkpoint source ancestry"));
        }
        store.verify_generation(&generation)?;
        for shard in &generation.affected_shards {
            if let Some(expected) = sources.remove(shard.relative_path.as_str()) {
                let action = if expected.is_some() {
                    AffectedShardAction::Write
                } else {
                    AffectedShardAction::Delete
                };
                if shard.action != action || shard.postimage_blob.as_ref() != expected {
                    return Err(refusal(
                        "checkpoint source action differs from native history",
                    ));
                }
            }
        }
        next = generation.parent_integrity_root;
        transaction = generation.parent_transaction_id;
    }
    Ok(())
}
