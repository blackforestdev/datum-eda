//! Retain immutable bytes, stage changed projections and validate the joint
//! prospective graph before the journal transaction can advance its heads.
use super::*;
use crate::library_assets::{VerifiedAsset, encode_metadata};
use crate::library_store::{closure, writer};
use crate::substrate::library_asset_resolver::release::LibraryReleaseSnapshot;
use std::collections::BTreeMap;

pub(super) const CHANGED_EXACT_BATCH: usize = 16;

pub(in crate::library_store::v2) fn retain_content(
    tx: &Connection,
    snapshot: &LibraryReleaseSnapshot,
    limits: LibraryAssetLimits,
) -> Result<(), EngineError> {
    for (digest, bytes) in &snapshot.blobs {
        writer::retain_content(tx, digest.as_str(), "application/octet-stream", bytes)?;
    }
    for entry in &snapshot.manifest.objects {
        writer::retain_record(
            tx,
            entry.digest.as_str(),
            serde_json::to_value(entry.kind)?.as_str().unwrap(),
            &snapshot.objects[&entry.digest],
        )?;
        if entry.kind == crate::library_assets::manifest::ObjectKind::Review {
            let review: crate::library_assets::review::AssetReview =
                crate::library_assets::decode_metadata(
                    &snapshot.objects[&entry.digest],
                    limits.metadata_bytes,
                )?;
            tx.execute(
                "INSERT OR IGNORE INTO review_subjects VALUES(?1,?2,?3)",
                params![
                    entry.digest.as_str(),
                    review.subject.asset_id.to_string(),
                    review.subject.revision_id.as_str()
                ],
            )?;
        }
    }
    Ok(())
}

/// How commit() obtains the closure it stages into its single transaction.
pub(in crate::library_store::v2) enum CommitStaging {
    /// A fully-built (possibly transformed) snapshot, staged as-is then released.
    /// Used for resident create, revise and import plans.
    Resident(LibraryReleaseSnapshot),
    /// Undo/Redo restores a verified closure from retained immutable rows.
    StreamedRoots(Vec<AssetRevisionRef>),
    /// Draft already retained under this same transaction.
    Coalesced {
        roots: Vec<AssetRevisionRef>,
        summary: Value,
        alias_heads: Vec<AssetRevisionRef>,
    },
}

pub(super) fn prepare(
    tx: &Connection,
    staging: CommitStaging,
    after: &Heads,
    scope: &BTreeSet<Uuid>,
    limits: LibraryAssetLimits,
) -> Result<Option<(Value, Vec<AssetRevisionRef>)>, EngineError> {
    // Proposed owners take precedence over installed heads during validation.
    let proposed: BTreeMap<Uuid, AssetRevisionRef> = after
        .heads
        .iter()
        .map(|reference| (reference.asset_id, reference.clone()))
        .collect();
    // All three staging paths retain immutable bytes in the same transaction.
    let mut coalesce_summary = None;
    let validation_roots_source: Vec<AssetRevisionRef> = match staging {
        CommitStaging::Resident(mut snapshot) => {
            retain_content(tx, &snapshot, limits)?;
            // An incoming legacy footprint needs its authenticated courtyard
            // projection before the exact reader can verify it in this destination.
            writer::projection::retain(tx, &snapshot.assets)?;
            phase_rss("commit:after-stage");
            snapshot.assets = BTreeMap::new();
            snapshot.objects = BTreeMap::new();
            snapshot.blobs = BTreeMap::new();
            phase_rss("commit:after-snapshot-release");
            snapshot.manifest.roots
        }
        CommitStaging::Coalesced {
            roots,
            summary,
            alias_heads,
        } => {
            coalesce_summary = Some((summary, alias_heads));
            roots
        }
        CommitStaging::StreamedRoots(roots) => {
            closure::stage_streaming(tx, &roots, &proposed, limits)?;
            phase_rss("commit:after-stage");
            phase_rss("commit:after-snapshot-release");
            roots
        }
    };
    // Read and project the changed exact definitions after staging, using the
    // shared verifier. No current global manifest or unrelated payload is needed.
    // Install all identities before relationships. The first pass charges
    // logical bytes across the operation; physical rereads are batch-local.
    let read_batch = |batch: &[AssetRevisionRef],
                      used: &mut usize|
     -> Result<BTreeMap<AssetRevisionRef, VerifiedAsset>, EngineError> {
        let mut staged = BTreeMap::new();
        for reference in batch {
            staged.insert(
                reference.clone(),
                closure::exact(tx, reference, limits, used)?.asset,
            );
        }
        Ok(staged)
    };
    // Identities pass: one operation-wide byte counter across all batches so the
    // aggregate changed-head payload is admitted against total_bytes exactly once.
    let mut used = 0;
    for batch in after.heads.chunks(CHANGED_EXACT_BATCH) {
        writer::projection::retain_identities(tx, &read_batch(batch, &mut used)?)?;
    }
    // Relationships re-read the same already-admitted heads; a per-batch counter is
    // sufficient here because admission was enforced by the identities pass.
    for batch in after.heads.chunks(CHANGED_EXACT_BATCH) {
        let mut reread = 0;
        writer::projection::retain_relationships(tx, &read_batch(batch, &mut reread)?)?;
    }
    phase_rss("commit:after-changed-exact");
    if !after.heads.is_empty() {
        // Preserve the existing pool graph/mapping validator after a draft,
        // rather than treating matching SQL foreign keys as engineering proof.
        let mut validation_roots: BTreeMap<_, _> = validation_roots_source
            .iter()
            .filter(|reference| !scope.contains(&reference.asset_id))
            .map(|reference| (reference.asset_id, reference.clone()))
            .collect();
        for reference in &after.heads {
            validation_roots.insert(reference.asset_id, reference.clone());
        }
        // Working-set-bounded validation (PM071): validate the same roots in
        // bounded batches instead of materialising every root's closure into one
        // resident snapshot. Residency scales with the batch, not the store; this
        // is the measured `after-validation-reresolve` OOM for bulk commits.
        closure::validate_streaming(
            tx,
            &validation_roots.into_values().collect::<Vec<_>>(),
            &proposed,
            limits,
        )?;
    }
    phase_rss("commit:after-validation-reresolve");
    Ok(coalesce_summary)
}

pub(in crate::library_store::v2) fn empty_snapshot(
    conn: &Connection,
) -> Result<LibraryReleaseSnapshot, EngineError> {
    let text: String = conn.query_row("SELECT catalog FROM store_metadata", [], |r| r.get(0))?;
    let catalog: crate::library_assets::manifest::LibraryDiscovery = serde_json::from_str(&text)?;
    let roots: Vec<AssetRevisionRef> = vec![];
    let manifest = crate::library_assets::manifest::LibraryReleaseManifest {
        schema_version: 1,
        collection_id: catalog.collection_id,
        release_id: catalog.collection_id,
        publisher: crate::library_assets::Actor {
            recorded_id: None,
            display_name: None,
            verification_evidence: vec![],
        },
        profile: crate::library_assets::PROFILE.into(),
        roots: vec![],
        closure_digest: AssetDigest::record(
            crate::library_assets::RecordDomain::Closure,
            &encode_metadata(&roots)?,
        ),
        objects: vec![],
        blobs: vec![],
        publication_record_refs: vec![],
        extensions: None,
    };
    Ok(LibraryReleaseSnapshot {
        manifest_bytes: encode_metadata(&manifest)?,
        manifest,
        assets: BTreeMap::new(),
        objects: BTreeMap::new(),
        blobs: BTreeMap::new(),
        reviews: BTreeMap::new(),
    })
}
