//! Verify portable manifest inventories one retained record/blob at a time.
use super::*;
use crate::library_assets::{RecordDomain, encode_metadata, manifest::ObjectKind};

pub(super) fn verify(
    conn: &Connection,
    manifest: &LibraryReleaseManifest,
    limits: LibraryAssetLimits,
) -> Result<(), EngineError> {
    manifest.validate()?;
    let own = manifest.fingerprint()?;
    let listed: BTreeMap<_, _> = manifest
        .objects
        .iter()
        .map(|e| (e.digest.clone(), e.kind))
        .collect();
    let blobs: BTreeSet<_> = manifest.blobs.iter().map(|e| e.digest.clone()).collect();
    let mut revisions = BTreeMap::new();
    let mut retained = evidence(conn, &manifest.publisher.verification_evidence, limits)?;
    for entry in &manifest.objects {
        if entry.digest == own {
            return Err(refusal("manifest may not inventory itself"));
        }
        let raw = bytes(conn, "records", &entry.digest, limits)?;
        let domain = match entry.kind {
            ObjectKind::AssetRevision => {
                let value: AssetRevision = decode_metadata(&raw, limits.metadata_bytes)?;
                let selected = value.reference()?;
                reference(conn, &selected)?;
                if listed.get(&value.provenance_ref) != Some(&ObjectKind::Provenance)
                    || !blobs.contains(&value.payload_ref)
                    || value.dependencies.iter().any(|d| {
                        listed.get(&d.target.revision_id) != Some(&ObjectKind::AssetRevision)
                    })
                {
                    return Err(refusal(
                        "manifest revision dependencies/provenance/payload absent from inventory",
                    ));
                }
                revisions.insert(
                    selected,
                    value
                        .dependencies
                        .into_iter()
                        .map(|d| d.target)
                        .collect::<Vec<_>>(),
                );
                RecordDomain::AssetRevision
            }
            ObjectKind::Provenance => {
                let value: AssetProvenance = decode_metadata(&raw, limits.metadata_bytes)?;
                retained.extend(provenance_evidence(conn, &value, limits)?);
                RecordDomain::Provenance
            }
            ObjectKind::Review => {
                let value: AssetReview = decode_metadata(&raw, limits.metadata_bytes)?;
                retained.extend(evidence(conn, &value.evidence, limits)?);
                retained.extend(evidence(
                    conn,
                    &value.reviewer.verification_evidence,
                    limits,
                )?);
                RecordDomain::Review
            }
        };
        if AssetDigest::record(domain, &raw) != entry.digest {
            return Err(refusal(
                "manifest inventory object type/fingerprint differs",
            ));
        }
    }
    if !retained.is_subset(&blobs) {
        return Err(refusal(
            "manifest evidence is absent from its blob inventory",
        ));
    }
    for entry in &manifest.blobs {
        let raw = bytes(conn, "content", &entry.digest, limits)?;
        if raw.len() as u64 != entry.byte_length {
            return Err(refusal("manifest blob length differs"));
        }
        entry.digest.verify_blob(&raw)?;
    }
    // This walk carries exact references and dependency metadata, never payloads.
    let mut reached = BTreeSet::new();
    let mut identities = BTreeMap::new();
    let mut pending = manifest
        .roots
        .iter()
        .cloned()
        .map(|r| (r, 0usize))
        .collect::<Vec<_>>();
    while let Some((selected, depth)) = pending.pop() {
        if depth > limits.depth {
            return Err(refusal("retained manifest exceeds closure depth policy"));
        }
        if !reached.insert(selected.clone()) {
            continue;
        }
        if reached.len() > limits.files {
            return Err(refusal("retained manifest exceeds closure file policy"));
        }
        if identities
            .insert(selected.asset_id, selected.revision_id.clone())
            .is_some_and(|prior| prior != selected.revision_id)
        {
            return Err(refusal(
                "retained manifest has conflicting active revisions",
            ));
        }
        let dependencies = revisions.get(&selected).ok_or_else(|| {
            refusal("manifest root/dependency exact reference absent from inventory")
        })?;
        pending.extend(dependencies.iter().cloned().map(|r| (r, depth + 1)));
    }
    let refs: Vec<_> = reached.into_iter().collect();
    if AssetDigest::record(RecordDomain::Closure, &encode_metadata(&refs)?)
        != manifest.closure_digest
    {
        return Err(refusal(
            "manifest exact dependency closure fingerprint differs",
        ));
    }
    Ok(())
}
