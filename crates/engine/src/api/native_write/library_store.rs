//! Exact SQL acquisition prepares the existing project operation; no SQL project.
use super::{
    context::{PreparedWrite, WriteProvenance},
    registry::NativeWriteContext,
};
use crate::{
    error::EngineError,
    library_assets::{
        AssetDigest, AssetKind, AssetRevisionRef, ClosureLimits, encode_metadata, inspect_closure,
        manifest::{BlobEntry, LibraryDiscovery, ObjectEntry, ObjectKind},
    },
    substrate::{
        library_asset_operations::{
            LibraryContent, LibraryRecordType, LibraryStateValues, refusal,
        },
        library_asset_resolver::{
            self, LibraryAssetLimits, LibraryAssetSnapshot, read_state,
            release::LibraryReleaseSnapshot, resolve_state,
        },
    },
};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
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
    require_managed_project(context)?;
    let (limits, previous, old) = project_basis(context)?;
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
    prepare_candidate(
        context,
        provenance,
        request.store_id,
        (limits, previous, old),
        source,
    )
}

pub(super) fn require_managed_project(context: &NativeWriteContext<'_>) -> Result<(), EngineError> {
    if context.model.project.schema_version != Some(2) {
        return Err(refusal(
            "separately adopt the existing manifest V2 library profile first",
        ));
    }
    Ok(())
}

type ProjectBasis = (LibraryAssetLimits, LibraryStateValues, LibraryAssetSnapshot);

fn project_basis(context: &NativeWriteContext<'_>) -> Result<ProjectBasis, EngineError> {
    let limits = library_asset_resolver::server_policy()?;
    let previous = read_state(context.project_root, limits)?;
    let old = resolve_state(context.project_root, &previous, &BTreeMap::new(), limits)?;
    Ok((limits, previous, old))
}

pub(super) fn prepare_named_acquisition(
    context: &NativeWriteContext<'_>,
    provenance: WriteProvenance,
    path: &Path,
    store_id: Uuid,
    generation: u64,
    root: &AssetRevisionRef,
    expected_digest: &str,
) -> Result<PreparedWrite, EngineError> {
    let (_, source) = crate::library_store::reader::selected(
        path,
        store_id,
        generation,
        std::slice::from_ref(root),
    )?;
    if source.manifest.closure_digest.as_str() != expected_digest {
        return Err(refusal(
            "SQL library closure changed since preview; choose again",
        ));
    }
    prepare_candidate(
        context,
        provenance,
        store_id,
        project_basis(context)?,
        source,
    )
}

fn prepare_candidate(
    context: &NativeWriteContext<'_>,
    provenance: WriteProvenance,
    store_id: Uuid,
    (limits, previous, old): ProjectBasis,
    source: LibraryReleaseSnapshot,
) -> Result<PreparedWrite, EngineError> {
    let closure = inspect_closure(
        &source.manifest.roots,
        &source.assets,
        ClosureLimits {
            max_nodes: limits.files,
            max_depth: limits.depth,
        },
    )?;
    let mut manifest = old.manifest().clone();
    // Reconcile only the candidate basis. Active lock/materialized definitions
    // and every old immutable object remain independently retained below.
    manifest.roots = candidate_roots(&old, &closure, &source.manifest.roots, limits)?;
    let mut objects = BTreeMap::new();
    let mut blobs = BTreeMap::new();
    let mut authorities = manifest
        .extensions
        .as_ref()
        .and_then(|e| e.get("datum.qualification_stores"))
        .map(|v| serde_json::from_value::<BTreeMap<String, Uuid>>(v.clone()))
        .transpose()?
        .unwrap_or_default();
    for (reference, asset) in closure.assets() {
        if asset.revision().kind == crate::library_assets::AssetKind::Part
            && authorities
                .insert(reference.revision_id.as_str().into(), store_id)
                .is_some_and(|id| id != store_id)
        {
            return Err(refusal(
                "Part revision already has another recorded qualification store",
            ));
        }
    }
    if !authorities.is_empty() {
        manifest
            .extensions
            .get_or_insert_with(BTreeMap::new)
            .insert(
                "datum.qualification_stores".into(),
                serde_json::to_value(authorities)?,
            );
    }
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
    // Move the already verified inventories; do not duplicate retained payloads
    // or maintain a separate dependency walker for acquisition.
    let mut assets = old.into_assets();
    assets.extend(source.assets);
    let combined = inspect_closure(
        &manifest.roots,
        &assets,
        ClosureLimits {
            max_nodes: limits.files,
            max_depth: limits.depth,
        },
    )?;
    if !combined.graph_report().valid {
        return Err(refusal("acquired candidate graph is invalid"));
    }
    manifest.closure_digest = combined.digest().clone();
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
    let state = LibraryStateValues {
        lock: previous.lock.clone(),
        catalog: encode_metadata(&discovery)?,
    };
    super::library_assets::prepare_library_state_from_previous(
        context, provenance, previous, state, content, limits,
    )
}

fn candidate_roots(
    previous: &library_asset_resolver::LibraryAssetSnapshot,
    incoming: &crate::library_assets::AssetClosure<'_>,
    selected: &[AssetRevisionRef],
    limits: library_asset_resolver::LibraryAssetLimits,
) -> Result<Vec<AssetRevisionRef>, EngineError> {
    let bounds = ClosureLimits {
        max_nodes: limits.files,
        max_depth: limits.depth,
    };
    let old_basis = inspect_closure(&previous.manifest().roots, previous.assets(), bounds)?;
    let old_heads = old_basis
        .assets()
        .keys()
        .map(|r| (r.asset_id, r))
        .collect::<BTreeMap<_, _>>();
    let imported = incoming
        .assets()
        .keys()
        .map(|r| (r.asset_id, r))
        .collect::<BTreeMap<_, _>>();
    let mut roots = selected.to_vec();
    for root in &previous.manifest().roots {
        if let Some(replacement) = imported.get(&root.asset_id) {
            // Preserve an independent root's membership when its exact revision
            // also occurs inside the explicitly acquired qualified closure.
            roots.push((**replacement).clone());
            continue;
        }
        let closure = inspect_closure(std::slice::from_ref(root), previous.assets(), bounds)?;
        let mut conflict = closure.assets().keys().any(|reference| {
            imported
                .get(&reference.asset_id)
                .is_some_and(|selected| *selected != reference)
        });
        for asset in closure
            .assets()
            .values()
            .filter(|a| a.revision().kind == AssetKind::PinPadMap)
        {
            let owner: Uuid = serde_json::from_value(asset.payload().value()["part"].clone())?;
            if let (Some(old), Some(new)) = (old_heads.get(&owner), imported.get(&owner)) {
                conflict |= old != new;
            }
        }
        if !conflict {
            roots.push(root.clone());
        }
    }
    roots.sort();
    roots.dedup();
    Ok(roots)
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
