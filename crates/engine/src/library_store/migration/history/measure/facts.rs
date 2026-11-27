//! Retain digests, dependency slots and lengths, never engineering payloads.
use super::*;
use crate::library_assets::{
    AssetKind, AssetProvenance, AssetRevision, Evidence, review::AssetReview,
};
use serde::Deserialize;

pub(super) struct Revision {
    pub edges: Vec<AssetRevisionRef>,
    pub payload: AssetDigest,
    pub provenance: AssetDigest,
    pub bytes: u64,
    pub kind: AssetKind,
    pub contextual_owner: Option<Uuid>,
    pub upgrade_bytes: u64,
}

pub(super) struct Provenance {
    pub evidence: Vec<AssetDigest>,
    pub bytes: u64,
}

pub(super) struct Review {
    pub digest: AssetDigest,
    pub evidence: Vec<AssetDigest>,
    pub bytes: u64,
}

#[derive(Default)]
pub(super) struct Archive {
    pub revisions: BTreeMap<AssetRevisionRef, Revision>,
    pub provenance: BTreeMap<AssetDigest, Provenance>,
    pub reviews: BTreeMap<AssetRevisionRef, Vec<Review>>,
    pub blobs: BTreeMap<AssetDigest, u64>,
    pub manifests: BTreeSet<AssetDigest>,
}

fn evidence(items: &[Evidence], retained: &mut BTreeSet<AssetDigest>) {
    retained.extend(items.iter().filter_map(|item| item.retained_blob.clone()));
}

impl Archive {
    pub(super) fn observe(
        &mut self,
        project: &Path,
        file: &HistoryFile,
        limits: LibraryAssetLimits,
    ) -> Result<(), EngineError> {
        let Some((kind, digest)) = &file.record else {
            if file.relative_path.starts_with("library/blobs/sha256/") {
                self.blobs.insert(file.raw_fingerprint.clone(), file.bytes);
            }
            return Ok(());
        };
        let raw = read(project, &file.relative_path, limits.metadata_bytes)?;
        if raw.len() as u64 != file.bytes || AssetDigest::blob(&raw) != file.raw_fingerprint {
            return Err(incomplete("record changed during resource observation"));
        }
        match kind {
            LibraryRecordType::AssetRevision => {
                let value: AssetRevision = decode_metadata(&raw, limits.metadata_bytes)?;
                let contextual_owner = if value.kind == AssetKind::PinPadMap {
                    #[derive(Deserialize)]
                    struct Owner {
                        part: Uuid,
                    }
                    let payload = read(
                        project,
                        &format!("library/blobs/sha256/{}", value.payload_ref.hex()),
                        limits.blob_bytes,
                    )
                    .map_err(incomplete)?;
                    value.payload_ref.verify_blob(&payload)?;
                    Some(serde_json::from_slice::<Owner>(&payload)?.part)
                } else {
                    None
                };
                let upgrade_bytes = if value.has_legacy_courtyard_encoding() {
                    let payload = read(
                        project,
                        &format!("library/blobs/sha256/{}", value.payload_ref.hex()),
                        limits.blob_bytes,
                    )?;
                    value.payload_ref.verify_blob(&payload)?;
                    crate::library_assets::CourtyardUpgrade::measured_bytes(&value, &payload)?
                } else {
                    0
                };
                self.revisions.insert(
                    value.reference()?,
                    Revision {
                        edges: value
                            .dependencies
                            .into_iter()
                            .map(|dep| dep.target)
                            .collect(),
                        payload: value.payload_ref,
                        provenance: value.provenance_ref,
                        bytes: file.bytes,
                        kind: value.kind,
                        contextual_owner,
                        upgrade_bytes,
                    },
                );
            }
            LibraryRecordType::Provenance => {
                let value: AssetProvenance = decode_metadata(&raw, limits.metadata_bytes)?;
                let mut retained = BTreeSet::new();
                for items in [&value.sources, &value.rights.evidence, &value.evidence] {
                    evidence(items, &mut retained);
                }
                for actor in value.authors.iter().chain(value.change_actor.iter()) {
                    evidence(&actor.verification_evidence, &mut retained);
                }
                self.provenance.insert(
                    digest.clone(),
                    Provenance {
                        evidence: retained.into_iter().collect(),
                        bytes: file.bytes,
                    },
                );
            }
            LibraryRecordType::Review => {
                let value: AssetReview = decode_metadata(&raw, limits.metadata_bytes)?;
                let mut retained = BTreeSet::new();
                evidence(&value.evidence, &mut retained);
                evidence(&value.reviewer.verification_evidence, &mut retained);
                self.reviews.entry(value.subject).or_default().push(Review {
                    digest: digest.clone(),
                    evidence: retained.into_iter().collect(),
                    bytes: file.bytes,
                });
            }
            LibraryRecordType::ReleaseManifest => {
                self.manifests.insert(digest.clone());
            }
        }
        Ok(())
    }

    pub(super) fn validate_evidence(&self) -> Result<(), EngineError> {
        for evidence in self
            .provenance
            .values()
            .map(|value| &value.evidence)
            .chain(self.reviews.values().flatten().map(|value| &value.evidence))
        {
            if evidence
                .iter()
                .any(|digest| !self.blobs.contains_key(digest))
            {
                return Err(incomplete("retained evidence blob missing"));
            }
        }
        Ok(())
    }

    pub(super) fn heads(
        &self,
        roots: &[AssetRevisionRef],
    ) -> Result<BTreeMap<Uuid, AssetRevisionRef>, EngineError> {
        let mut pending = roots.to_vec();
        let mut heads = BTreeMap::new();
        while let Some(reference) = pending.pop() {
            if let Some(prior) = heads.insert(reference.asset_id, reference.clone()) {
                if prior != reference {
                    return Err(incomplete("catalog has conflicting exact heads"));
                }
                continue;
            }
            let fact = self
                .revisions
                .get(&reference)
                .ok_or_else(|| incomplete("catalog exact revision missing"))?;
            pending.extend(fact.edges.iter().cloned());
        }
        Ok(heads)
    }
}
