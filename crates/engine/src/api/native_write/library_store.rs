//! Exact SQL acquisition prepares the existing project operation; no SQL project.
use super::{
    context::{PreparedWrite, WriteProvenance},
    registry::NativeWriteContext,
};
use crate::{
    error::EngineError,
    library_assets::{
        AssetDigest, AssetRevisionRef, encode_metadata,
        manifest::{BlobEntry, LibraryDiscovery, ObjectEntry, ObjectKind},
    },
    substrate::{
        library_asset_operations::{
            LibraryContent, LibraryRecordType, LibraryStateValues, refusal,
        },
        library_asset_resolver::{self, read_state, resolve_state},
    },
};
use serde::Deserialize;
use serde_json::Value;
use std::{collections::BTreeMap, path::PathBuf};
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Acquire {
    store_path: PathBuf,
    store_id: Uuid,
    expected_generation: u64,
    expected_catalog: AssetDigest,
    roots: Vec<AssetRevisionRef>,
}

/// Copy a verified exact closure into the project candidate inventory. The
/// caller's normal proposal/commit route publishes it; adoption stays separate.
pub fn prepare_acquisition(
    context: &NativeWriteContext<'_>,
    provenance: WriteProvenance,
    request: Value,
) -> Result<PreparedWrite, EngineError> {
    let request: Acquire = serde_json::from_value(request)?;
    if context.model.project.schema_version != Some(2) {
        return Err(refusal(
            "separately adopt the existing manifest V2 library profile first",
        ));
    }
    let limits = library_asset_resolver::server_policy()?;
    let previous = read_state(context.project_root, limits)?;
    let old = resolve_state(context.project_root, &previous, &BTreeMap::new(), limits)?;
    if old.catalog().manifest_ref != request.expected_catalog {
        return Err(refusal("project catalog changed since acquisition preview"));
    }
    if request.roots.is_empty() {
        return Err(refusal("SQL acquisition requires explicit exact roots"));
    }
    let (_, source) = crate::library_store::reader::selected(
        &request.store_path,
        request.store_id,
        request.expected_generation,
        &request.roots,
    )?;
    let closure = crate::library_assets::inspect_closure(
        &request.roots,
        &source.assets,
        crate::library_assets::ClosureLimits {
            max_nodes: limits.files,
            max_depth: limits.depth,
        },
    )?;
    let mut manifest = old.manifest().clone();
    // Candidate heads may move; currently adopted project lock remains exact.
    for root in &request.roots {
        manifest.roots.retain(|r| r.asset_id != root.asset_id);
        manifest.roots.push(root.clone());
    }
    manifest.roots.sort();
    let mut objects = BTreeMap::new();
    let mut blobs = BTreeMap::new();
    for (reference, asset) in closure.assets() {
        objects.insert(
            reference.revision_id.clone(),
            (
                ObjectKind::AssetRevision,
                source.objects[&reference.revision_id].clone(),
            ),
        );
        objects.insert(
            asset.revision().provenance_ref.clone(),
            (
                ObjectKind::Provenance,
                source.objects[&asset.revision().provenance_ref].clone(),
            ),
        );
        blobs.insert(
            asset.revision().payload_ref.clone(),
            source.blobs[&asset.revision().payload_ref].clone(),
        );
    }
    for (reference, asset) in closure.assets() {
        let provenance = asset.provenance();
        for evidence in [
            &provenance.sources,
            &provenance.evidence,
            &provenance.rights.evidence,
        ] {
            retain_evidence(&mut blobs, evidence, &source.blobs)?;
        }
        for actor in &provenance.authors {
            retain_evidence(&mut blobs, &actor.verification_evidence, &source.blobs)?;
        }
        if let Some(actor) = &provenance.change_actor {
            retain_evidence(&mut blobs, &actor.verification_evidence, &source.blobs)?;
        }
        for (digest, review) in &source.reviews {
            if &review.subject == reference {
                objects.insert(
                    digest.clone(),
                    (ObjectKind::Review, source.objects[digest].clone()),
                );
                retain_evidence(&mut blobs, &review.evidence, &source.blobs)?;
                retain_evidence(
                    &mut blobs,
                    &review.reviewer.verification_evidence,
                    &source.blobs,
                )?;
            }
        }
    }
    let mut content = Vec::new();
    for (digest, (kind, bytes)) in objects {
        if !manifest.objects.iter().any(|e| e.digest == digest) {
            manifest.objects.push(ObjectEntry {
                digest: digest.clone(),
                kind,
            });
        }
        content.push(LibraryContent::Record {
            record_type: match kind {
                ObjectKind::AssetRevision => LibraryRecordType::AssetRevision,
                ObjectKind::Provenance => LibraryRecordType::Provenance,
                ObjectKind::Review => LibraryRecordType::Review,
            },
            fingerprint: digest.as_str().into(),
            bytes,
        });
    }
    for (digest, bytes) in blobs {
        if !manifest.blobs.iter().any(|e| e.digest == digest) {
            manifest.blobs.push(BlobEntry {
                digest: digest.clone(),
                byte_length: bytes.len() as u64,
                media_type: "application/octet-stream".into(),
            });
        }
        content.push(LibraryContent::Blob {
            fingerprint: digest.as_str().into(),
            bytes,
        });
    }
    manifest.objects.sort_by(|a, b| a.digest.cmp(&b.digest));
    manifest.blobs.sort_by(|a, b| a.digest.cmp(&b.digest));
    let mut assets = old
        .assets()
        .iter()
        .map(|(r, a)| (r, a))
        .collect::<BTreeMap<_, _>>();
    assets.extend(source.assets.iter());
    // Resolve combined roots through the same graph owner, not SQL head labels.
    // Build the combined verifier inventory first; its closure digest is exact refs.
    let mut refs = std::collections::BTreeSet::new();
    fn visit(
        r: &AssetRevisionRef,
        assets: &BTreeMap<&AssetRevisionRef, &crate::library_assets::VerifiedAsset>,
        seen: &mut std::collections::BTreeSet<AssetRevisionRef>,
        depth: usize,
        max: usize,
    ) -> Result<(), EngineError> {
        if seen.contains(r) {
            return Ok(());
        }
        if depth > max {
            return Err(refusal("acquired dependency depth exceeds policy"));
        }
        let asset = assets
            .get(r)
            .ok_or_else(|| refusal("acquired dependency is missing"))?;
        seen.insert(r.clone());
        for dep in &asset.revision().dependencies {
            visit(&dep.target, assets, seen, depth + 1, max)?;
        }
        Ok(())
    }
    for root in &manifest.roots {
        visit(root, &assets, &mut refs, 0, limits.depth)?;
    }
    manifest.closure_digest = AssetDigest::record(
        crate::library_assets::RecordDomain::Closure,
        &encode_metadata(&refs.into_iter().collect::<Vec<_>>())?,
    );
    // This is a transient project preparation ID, not fabricated asset history.
    manifest.release_id = Uuid::new_v4();
    manifest.publication_record_refs.clear();
    let manifest_ref = manifest.fingerprint()?;
    content.push(LibraryContent::Record {
        record_type: LibraryRecordType::ReleaseManifest,
        fingerprint: manifest_ref.as_str().into(),
        bytes: encode_metadata(&manifest)?,
    });
    let discovery = LibraryDiscovery {
        schema_version: 1,
        collection_id: manifest.collection_id,
        profile: crate::library_assets::PROFILE.into(),
        manifest_ref,
    };
    super::library_assets::prepare_library_state(
        context,
        provenance,
        LibraryStateValues {
            lock: previous.lock,
            catalog: encode_metadata(&discovery)?,
        },
        content,
        limits,
    )
}

fn retain_evidence(
    retained: &mut BTreeMap<AssetDigest, Vec<u8>>,
    evidence: &[crate::library_assets::Evidence],
    available: &BTreeMap<AssetDigest, Vec<u8>>,
) -> Result<(), EngineError> {
    for item in evidence {
        if let Some(digest) = &item.retained_blob {
            let bytes = available
                .get(digest)
                .ok_or_else(|| refusal("retained source evidence is missing"))?;
            retained
                .entry(digest.clone())
                .or_insert_with(|| bytes.clone());
        }
    }
    Ok(())
}
