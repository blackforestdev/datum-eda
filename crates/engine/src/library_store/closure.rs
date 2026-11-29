//! Selected immutable SQL reads. Unrelated catalog payloads are never visited.
use super::*;
use crate::{
    library_assets::{
        Actor, AssetProvenance, AssetRevision, ClosureLimits, Evidence, PROFILE, VerifiedAsset,
        decode_metadata, encode_metadata, inspect_closure,
        manifest::{BlobEntry, LibraryDiscovery, LibraryReleaseManifest, ObjectEntry, ObjectKind},
    },
    substrate::library_asset_resolver::{
        LibraryAssetLimits, counter_policy, release::LibraryReleaseSnapshot,
    },
};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) struct Exact {
    pub(crate) asset: VerifiedAsset,
    revision_bytes: Vec<u8>,
    provenance_bytes: Vec<u8>,
    payload_bytes: Vec<u8>,
}

/// Verify a single authored revision without interpreting a mutable head or
/// claiming its forward engineering closure has already been resolved.
pub(crate) fn exact(
    conn: &Connection,
    reference: &AssetRevisionRef,
    limits: LibraryAssetLimits,
    used: &mut usize,
) -> Result<Exact, EngineError> {
    let revision_bytes = reader::read(
        conn,
        "records",
        reference.revision_id.as_str(),
        limits.metadata_bytes,
        used,
        limits.total_bytes,
    )?;
    let revision: AssetRevision = decode_metadata(&revision_bytes, limits.metadata_bytes)?;
    if revision.reference()? != *reference {
        return Err(refusal(
            "SQL revision identity differs from selected exact reference",
        ));
    }
    let provenance_bytes = reader::read(
        conn,
        "records",
        revision.provenance_ref.as_str(),
        limits.metadata_bytes,
        used,
        limits.total_bytes,
    )?;
    let payload_bytes = reader::read(
        conn,
        "content",
        revision.payload_ref.as_str(),
        limits.blob_bytes,
        used,
        limits.total_bytes,
    )?;
    let next = used
        .checked_add(payload_bytes.len())
        .ok_or_else(|| refusal("selected payload allocation overflows"))?;
    if next > limits.total_bytes {
        return Err(refusal("selected payload allocation exceeds host policy"));
    }
    *used = next;
    let upgrade = if revision.has_legacy_courtyard_encoding() {
        super::courtyard_migration::selected(
            conn,
            revision.payload_ref.as_str(),
            limits.blob_bytes,
            used,
            limits.total_bytes,
        )?
    } else {
        None
    };
    let asset = VerifiedAsset::read_projected(
        reference,
        &revision_bytes,
        &provenance_bytes,
        &payload_bytes,
        limits.metadata_bytes.max(limits.blob_bytes),
        counter_policy(revision.kind, revision.payload_schema_version)?,
        upgrade.as_ref(),
    )?;
    crate::substrate::library_asset_resolver::release::validate_models(&asset)?;
    Ok(Exact {
        asset,
        revision_bytes,
        provenance_bytes,
        payload_bytes,
    })
}

pub(crate) fn resolve(
    conn: &Connection,
    roots: &[AssetRevisionRef],
    limits: LibraryAssetLimits,
) -> Result<LibraryReleaseSnapshot, EngineError> {
    resolve_with_owner(conn, roots, limits, |id| super::v2::current(conn, id))
}

/// Working-set-bounded post-commit graph validation (PM071).
///
/// The commit path previously re-resolved every manifest root's closure into one
/// resident snapshot purely to run the graph/integrity validation — the measured
/// `commit:after-validation-reresolve` peak that scaled with store size and
/// OOM-killed the full-store coalesce/undo. Memory must scale with the operation,
/// not the store, so validate the same roots in bounded batches: each batch
/// resolves and validates its own closure and is released before the next, so
/// resident memory is one batch, not the library.
///
/// Two operation-wide invariants a single whole-set resolve enforced must be
/// restored across the batches, or the split changes validation semantics:
/// - Admission. limits.files/total_bytes/metadata_bytes bound the whole
///   operation, not each batch. A shared `StreamAccount` counts distinct assets
///   and bytes once (dedup for deps reached from multiple batches) and gates the
///   operation-wide manifest once, so an operation that joint resolution would
///   reject on size cannot slip through batch-wise.
/// - Contextual owner selection. A Map's proposed owner Part may fall in another
///   batch with no forward edge supplying it; resolving owners against installed
///   heads would silently select the OLD owner. The `proposed` head map (the
///   operation's complete changed-head set) is passed into the owner closure so
///   every batch selects the proposed owner, matching joint resolution where the
///   proposed owner is present and takes precedence.
pub(crate) fn validate_streaming(
    conn: &Connection,
    roots: &[AssetRevisionRef],
    proposed: &BTreeMap<Uuid, AssetRevisionRef>,
    limits: LibraryAssetLimits,
) -> Result<(), EngineError> {
    // Bounded validation window: resident closure memory is one batch. The shared
    // account carries operation-wide admission across batches; the proposed-aware
    // owner closure carries operation-wide owner selection.
    const VALIDATION_BATCH_ROOTS: usize = 16;
    let mut account = StreamAccount::default();
    for batch in roots.chunks(VALIDATION_BATCH_ROOTS) {
        resolve_accounted(
            conn,
            batch,
            limits,
            &mut account,
            owner_closure(conn, proposed),
        )?;
    }
    account.finalize(conn, limits)?;
    Ok(())
}

/// Operation-wide admission accounting threaded across streamed resolution
/// batches (PM071). A single whole-set resolve enforced limits.files/total_bytes/
/// metadata_bytes over the entire closure; independent per-batch resolves reset
/// those counters, so an operation could exceed a limit joint resolution rejects.
/// This account counts distinct assets and blob bytes once (BTreeMap/BTreeSet
/// dedup for deps reached from multiple batches) and accumulates the operation's
/// manifest entries so the manifest size gate is applied once against the whole
/// operation, not per batch.
#[derive(Default)]
pub(crate) struct StreamAccount {
    assets: BTreeSet<AssetRevisionRef>,
    objects: BTreeMap<AssetDigest, ObjectKind>,
    blobs: BTreeMap<AssetDigest, u64>,
    roots: BTreeSet<AssetRevisionRef>,
}

impl StreamAccount {
    /// Fold one batch's resolved closure into the operation-wide totals and
    /// enforce the node and aggregate-byte caps across all batches so far.
    fn merge(
        &mut self,
        snapshot: &LibraryReleaseSnapshot,
        limits: LibraryAssetLimits,
    ) -> Result<(), EngineError> {
        for reference in snapshot.assets.keys() {
            self.assets.insert(reference.clone());
        }
        if self.assets.len() > limits.files {
            return Err(refusal("selected dependency closure exceeds host policy"));
        }
        for object in &snapshot.manifest.objects {
            self.objects
                .entry(object.digest.clone())
                .or_insert(object.kind);
        }
        for blob in &snapshot.manifest.blobs {
            self.blobs
                .entry(blob.digest.clone())
                .or_insert(blob.byte_length);
        }
        self.roots.extend(snapshot.manifest.roots.iter().cloned());
        let blob_bytes: u64 = self.blobs.values().copied().sum();
        if usize::try_from(blob_bytes).is_err() || blob_bytes as usize > limits.total_bytes {
            return Err(refusal("aggregate selected payload exceeds host policy"));
        }
        Ok(())
    }

    /// Gate the operation-wide manifest once: the same metadata_bytes / total_bytes
    /// manifest check a single whole-set resolve applied, now over every batch's
    /// deduplicated entries.
    fn finalize(&self, conn: &Connection, limits: LibraryAssetLimits) -> Result<(), EngineError> {
        let text: String = conn.query_row(
            "SELECT catalog FROM store_metadata WHERE singleton=1",
            [],
            |r| r.get(0),
        )?;
        let catalog: LibraryDiscovery = decode_metadata(text.as_bytes(), limits.metadata_bytes)?;
        let mut roots: Vec<AssetRevisionRef> = self.roots.iter().cloned().collect();
        roots.sort();
        roots.dedup();
        let digest = AssetDigest::record(
            crate::library_assets::RecordDomain::Closure,
            &encode_metadata(&roots.iter().collect::<Vec<_>>())?,
        );
        let release_id = Uuid::parse_str(&digest.hex()[..32])
            .map_err(|_| refusal("invalid operation closure digest"))?;
        let objects: Vec<ObjectEntry> = self
            .objects
            .iter()
            .map(|(digest, kind)| ObjectEntry {
                digest: digest.clone(),
                kind: *kind,
            })
            .collect();
        let blobs: Vec<BlobEntry> = self
            .blobs
            .iter()
            .map(|(digest, byte_length)| BlobEntry {
                digest: digest.clone(),
                byte_length: *byte_length,
                media_type: "application/octet-stream".into(),
            })
            .collect();
        let manifest = LibraryReleaseManifest {
            schema_version: 1,
            collection_id: catalog.collection_id,
            release_id,
            publisher: Actor {
                recorded_id: None,
                display_name: None,
                verification_evidence: vec![],
            },
            profile: PROFILE.into(),
            roots,
            closure_digest: digest,
            objects,
            blobs,
            publication_record_refs: vec![],
            extensions: None,
        };
        let manifest_bytes = encode_metadata(&manifest)?;
        let blob_bytes: u64 = self.blobs.values().copied().sum();
        let fits_total = usize::try_from(blob_bytes)
            .ok()
            .and_then(|used| used.checked_add(text.len()))
            .and_then(|used| used.checked_add(manifest_bytes.len()))
            .is_some_and(|used| used <= limits.total_bytes);
        if manifest_bytes.len() > limits.metadata_bytes || !fits_total {
            return Err(refusal(
                "operation closure metadata exceeds host resource policy",
            ));
        }
        Ok(())
    }
}

/// Resolve one batch and fold it into the operation-wide admission account
/// (PM071). resolve_with_owner itself is unchanged; the per-batch manifest gate
/// it still applies is a (passing) subset of the operation-wide gate finalize
/// enforces.
fn resolve_accounted(
    conn: &Connection,
    roots: &[AssetRevisionRef],
    limits: LibraryAssetLimits,
    account: &mut StreamAccount,
    owner: impl FnMut(Uuid) -> Result<Option<AssetRevisionRef>, EngineError>,
) -> Result<LibraryReleaseSnapshot, EngineError> {
    let snapshot = resolve_with_owner(conn, roots, limits, owner)?;
    account.merge(&snapshot, limits)?;
    Ok(snapshot)
}

/// Working-set-bounded resolve+stage (PM071 undo/redo). Resolve each bounded
/// batch of roots with the proposed-aware owner closure and operation-wide
/// admission account, hand the batch snapshot to `stage`, and release it before
/// the next batch; the operation-wide manifest gate runs once at the end. The
/// proposed map and shared account restore the two cross-batch invariants a
/// single whole-set resolve had (owner selection + aggregate admission).
pub(crate) fn stage_streaming(
    conn: &Connection,
    roots: &[AssetRevisionRef],
    proposed: &BTreeMap<Uuid, AssetRevisionRef>,
    limits: LibraryAssetLimits,
    mut stage: impl FnMut(&LibraryReleaseSnapshot) -> Result<(), EngineError>,
) -> Result<(), EngineError> {
    const STAGE_BATCH: usize = 16;
    let mut account = StreamAccount::default();
    for batch in roots.chunks(STAGE_BATCH) {
        let snapshot = resolve_accounted(
            conn,
            batch,
            limits,
            &mut account,
            owner_closure(conn, proposed),
        )?;
        stage(&snapshot)?;
    }
    account.finalize(conn, limits)?;
    Ok(())
}

/// Owner closure for streamed resolution: the operation's proposed heads win over
/// installed heads so a proposed owner in another batch is visible (PM071).
fn owner_closure<'a>(
    conn: &'a Connection,
    proposed: &'a BTreeMap<Uuid, AssetRevisionRef>,
) -> impl Fn(Uuid) -> Result<Option<AssetRevisionRef>, EngineError> + 'a {
    move |id| match proposed.get(&id) {
        Some(reference) => Ok(Some(reference.clone())),
        None => super::v2::current(conn, id),
    }
}

pub(crate) fn resolve_with_owner(
    conn: &Connection,
    roots: &[AssetRevisionRef],
    limits: LibraryAssetLimits,
    mut owner: impl FnMut(Uuid) -> Result<Option<AssetRevisionRef>, EngineError>,
) -> Result<LibraryReleaseSnapshot, EngineError> {
    if roots.is_empty() || roots.len() > limits.files {
        return Err(refusal("selected closure needs bounded explicit roots"));
    }
    let mut builder = Builder {
        conn,
        limits,
        used: 0,
        visiting: BTreeSet::new(),
        assets: BTreeMap::new(),
        objects: BTreeMap::new(),
        blobs: BTreeMap::new(),
        reviews: BTreeMap::new(),
    };
    for root in roots {
        builder.visit(root, 0)?;
    }
    // Contextual owners validate Maps without creating a forward dependency.
    // An explicitly selected Part revision wins over a current-owner lookup.
    let mut selected_roots = roots.to_vec();
    let mut checked = BTreeSet::new();
    loop {
        let pending = builder
            .assets
            .iter()
            .filter(|(reference, _)| !checked.contains(*reference))
            .map(|(reference, asset)| Ok((reference.clone(), super::v2::context::target(asset)?)))
            .collect::<Result<Vec<_>, EngineError>>()?;
        if pending.is_empty() {
            break;
        }
        for (reference, target) in pending {
            checked.insert(reference);
            let Some(target) = target else {
                continue;
            };
            if builder
                .assets
                .keys()
                .any(|reference| reference.asset_id == target)
            {
                continue;
            }
            if let Some(reference) = owner(target)? {
                builder.visit(&reference, 0)?;
                selected_roots.push(reference);
            }
        }
    }
    let closure = inspect_closure(
        &selected_roots,
        &builder.assets,
        ClosureLimits {
            max_nodes: limits.files,
            max_depth: limits.depth,
        },
    )?;
    if !closure.graph_report().valid {
        return Err(refusal(format!(
            "selected native graph invalid: {:?}",
            closure.graph_report().diagnostics
        )));
    }
    let digest = closure.digest().clone();
    let text: String = conn.query_row(
        "SELECT catalog FROM store_metadata WHERE singleton=1",
        [],
        |r| r.get(0),
    )?;
    let catalog: LibraryDiscovery = decode_metadata(text.as_bytes(), limits.metadata_bytes)?;
    let release_id = Uuid::parse_str(&digest.hex()[..32])
        .map_err(|_| refusal("invalid selected closure digest"))?;
    let mut roots = selected_roots;
    roots.sort();
    roots.dedup();
    let mut entries = Vec::new();
    for (digest, bytes) in &builder.objects {
        let revision = builder.assets.keys().any(|r| &r.revision_id == digest);
        let review = builder.reviews.contains_key(digest);
        let kind = if revision {
            ObjectKind::AssetRevision
        } else if review {
            ObjectKind::Review
        } else {
            ObjectKind::Provenance
        };
        // Every non-revision entry in this scoped inventory came from a verified
        // selected asset's provenance reference, never a guessed record type.
        if !revision && !review {
            decode_metadata::<AssetProvenance>(bytes, limits.metadata_bytes)?;
        }
        entries.push(ObjectEntry {
            digest: digest.clone(),
            kind,
        });
    }
    let blobs = builder
        .blobs
        .iter()
        .map(|(digest, bytes)| BlobEntry {
            digest: digest.clone(),
            byte_length: bytes.len() as u64,
            media_type: "application/octet-stream".into(),
        })
        .collect();
    let manifest = LibraryReleaseManifest {
        schema_version: 1,
        collection_id: catalog.collection_id,
        release_id,
        publisher: Actor {
            recorded_id: None,
            display_name: None,
            verification_evidence: vec![],
        },
        profile: PROFILE.into(),
        roots,
        closure_digest: digest,
        objects: entries,
        blobs,
        publication_record_refs: vec![],
        extensions: None,
    };
    manifest.verify_inventory(&builder.objects, &builder.blobs, limits.metadata_bytes)?;
    let manifest_bytes = encode_metadata(&manifest)?;
    let fits_total = builder
        .used
        .checked_add(text.len())
        .and_then(|used| used.checked_add(manifest_bytes.len()))
        .is_some_and(|used| used <= limits.total_bytes);
    if manifest_bytes.len() > limits.metadata_bytes || !fits_total {
        return Err(refusal(
            "selected closure metadata exceeds host resource policy",
        ));
    }
    Ok(LibraryReleaseSnapshot {
        manifest,
        manifest_bytes,
        assets: builder.assets,
        objects: builder.objects,
        blobs: builder.blobs,
        reviews: builder.reviews,
    })
}

struct Builder<'a> {
    conn: &'a Connection,
    limits: LibraryAssetLimits,
    used: usize,
    visiting: BTreeSet<AssetRevisionRef>,
    assets: BTreeMap<AssetRevisionRef, VerifiedAsset>,
    objects: BTreeMap<AssetDigest, Vec<u8>>,
    blobs: BTreeMap<AssetDigest, Vec<u8>>,
    reviews: BTreeMap<AssetDigest, crate::library_assets::review::AssetReview>,
}
impl Builder<'_> {
    fn visit(&mut self, reference: &AssetRevisionRef, depth: usize) -> Result<(), EngineError> {
        if self.assets.contains_key(reference) {
            return Ok(());
        }
        if self.visiting.contains(reference) {
            return Err(refusal("selected closure has a forward dependency cycle"));
        }
        if depth >= self.limits.depth
            || self.assets.len() + self.visiting.len() >= self.limits.files
        {
            return Err(refusal("selected dependency closure exceeds host policy"));
        }
        self.visiting.insert(reference.clone());
        let Exact {
            asset,
            revision_bytes,
            provenance_bytes,
            payload_bytes,
        } = exact(self.conn, reference, self.limits, &mut self.used)?;
        for dependency in &asset.revision().dependencies {
            self.visit(&dependency.target, depth + 1)?;
        }
        self.objects
            .insert(reference.revision_id.clone(), revision_bytes);
        self.objects
            .insert(asset.revision().provenance_ref.clone(), provenance_bytes);
        self.blobs
            .insert(asset.revision().payload_ref.clone(), payload_bytes);
        let provenance = asset.provenance();
        for evidence in [
            &provenance.sources,
            &provenance.evidence,
            &provenance.rights.evidence,
        ] {
            self.evidence(evidence)?;
        }
        for actor in &provenance.authors {
            self.evidence(&actor.verification_evidence)?;
        }
        if let Some(actor) = &provenance.change_actor {
            self.evidence(&actor.verification_evidence)?;
        }
        self.reviews(reference)?;
        self.visiting.remove(reference);
        self.assets.insert(reference.clone(), asset);
        Ok(())
    }
    fn evidence(&mut self, items: &[Evidence]) -> Result<(), EngineError> {
        for item in items {
            if let Some(digest) = &item.retained_blob {
                if !self.blobs.contains_key(digest) {
                    let bytes = reader::read(
                        self.conn,
                        "content",
                        digest.as_str(),
                        self.limits.blob_bytes,
                        &mut self.used,
                        self.limits.total_bytes,
                    )?;
                    digest.verify_blob(&bytes)?;
                    self.blobs.insert(digest.clone(), bytes);
                }
            }
        }
        Ok(())
    }
    fn reviews(&mut self, reference: &AssetRevisionRef) -> Result<(), EngineError> {
        let v2 = super::schema_v2::version(self.conn)? == 2;
        let sql = if v2 {
            "SELECT record_digest FROM review_subjects WHERE asset_uuid=?1 AND revision_digest=?2 ORDER BY record_digest"
        } else {
            "SELECT digest FROM records WHERE type='review' AND ?1 IS NOT NULL AND ?2 IS NOT NULL ORDER BY digest"
        };
        let conn = self.conn;
        let mut stmt = conn.prepare(sql)?;
        let rows = stmt.query_map(
            rusqlite::params![
                reference.asset_id.to_string(),
                reference.revision_id.as_str()
            ],
            |r| r.get::<_, String>(0),
        )?;
        for row in rows {
            if self.reviews.len() + self.objects.len() >= self.limits.files {
                return Err(refusal("selected evidence inventory exceeds host policy"));
            }
            let digest = AssetDigest::parse(row?)?;
            if self.reviews.contains_key(&digest) {
                continue;
            }
            let bytes = reader::read(
                self.conn,
                "records",
                digest.as_str(),
                self.limits.metadata_bytes,
                &mut self.used,
                self.limits.total_bytes,
            )?;
            let review: crate::library_assets::review::AssetReview =
                decode_metadata(&bytes, self.limits.metadata_bytes)?;
            if review.fingerprint()? != digest {
                return Err(refusal("selected review digest mismatch"));
            }
            if &review.subject != reference {
                continue;
            }
            self.evidence(&review.evidence)?;
            self.evidence(&review.reviewer.verification_evidence)?;
            self.objects.insert(digest.clone(), bytes);
            self.reviews.insert(digest, review);
        }
        Ok(())
    }
}
