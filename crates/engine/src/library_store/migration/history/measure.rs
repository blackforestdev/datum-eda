//! Resource observations over retained bytes; no policy is installed here.
use super::super::preflight::Measurements;
use super::*;
use crate::library_assets::{encode_metadata, manifest::ObjectKind};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

#[path = "measure/facts.rs"]
mod facts;

fn incomplete(message: impl std::fmt::Display) -> EngineError {
    refusal(format!("managed history preflight incomplete: {message}"))
}

fn add(left: u64, right: u64) -> Result<u64, EngineError> {
    left.checked_add(right)
        .ok_or_else(|| incomplete("resource size overflow"))
}

/// Stat-derived bounds admit only this finite read-only census. They never
/// configure the service or turn archive size into a selected-query budget.
fn bounds(project: &Path) -> Result<LibraryAssetLimits, EngineError> {
    let mut metadata = 0u64;
    let mut blob = 0u64;
    let mut files = 0usize;
    let mut account = |path: &Path, is_blob: bool| -> Result<(), EngineError> {
        let stat = std::fs::symlink_metadata(path)?;
        if !stat.is_file() || stat.file_type().is_symlink() {
            return Err(incomplete("nonregular archive file"));
        }
        if is_blob {
            blob = blob.max(stat.len());
        } else {
            metadata = metadata.max(stat.len());
        }
        files = files
            .checked_add(1)
            .ok_or_else(|| incomplete("file count overflow"))?;
        Ok(())
    };
    account(&project.join("project.json"), false)?;
    for relative in ["library/lock.json", "library/library.json"] {
        let path = project.join(relative);
        if path.try_exists()? {
            account(&path, false)?;
        }
    }
    'directories: for relative in ["library/objects/sha256", "library/blobs/sha256"] {
        let mut directory = project.to_path_buf();
        for component in relative.split('/') {
            directory.push(component);
            let stat = match std::fs::symlink_metadata(&directory) {
                Ok(stat) => stat,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue 'directories,
                Err(error) => return Err(error.into()),
            };
            if !stat.is_dir() || stat.file_type().is_symlink() {
                return Err(incomplete("linked or invalid archive directory"));
            }
        }
        for entry in std::fs::read_dir(directory)? {
            account(&entry?.path(), relative == "library/blobs/sha256")?;
        }
    }
    let metadata = usize::try_from(metadata).map_err(|_| incomplete("metadata size overflow"))?;
    let blob = usize::try_from(blob).map_err(|_| incomplete("blob size overflow"))?;
    Ok(LibraryAssetLimits {
        metadata_bytes: metadata,
        blob_bytes: blob,
        files,
        depth: files,
        total_bytes: metadata.max(blob),
    })
}

pub(in crate::library_store::migration) fn observe(
    project: &Path,
    result: &mut Measurements,
    witness: &mut Sha256,
) -> Result<(), EngineError> {
    let limits = bounds(project)?;
    let mut archive = facts::Archive::default();
    let selection = enumerate(project, limits, |file| {
        witness.update(encode_metadata(&file)?);
        result.max_source_bytes = result.max_source_bytes.max(file.bytes);
        if file.record.is_some() || !file.relative_path.starts_with("library/blobs/") {
            result.max_sealed_metadata_bytes = result.max_sealed_metadata_bytes.max(file.bytes);
        } else {
            result.max_native_payload_bytes = result.max_native_payload_bytes.max(file.bytes);
        }
        archive.observe(project, &file, limits)?;
        Ok(())
    })?;
    let Some(selection) = selection else {
        return Ok(());
    };
    witness.update(encode_metadata(&selection)?);
    archive.validate_evidence()?;
    for reference in selection
        .catalog_roots
        .iter()
        .chain(selection.lock.assets.iter().map(|entry| &entry.asset))
    {
        if !archive.revisions.contains_key(reference) {
            return Err(incomplete("catalog or active lock exact revision missing"));
        }
    }
    if selection
        .lock
        .source_manifests
        .iter()
        .any(|digest| !archive.manifests.contains(digest))
    {
        return Err(incomplete("active lock source manifest missing"));
    }
    let discovery_bytes = super::super::manifest_measure::discovery_size()?;
    let heads = archive.heads(&selection.catalog_roots)?;
    for (root, revision) in &archive.revisions {
        result.max_native_payload_bytes =
            result.max_native_payload_bytes.max(revision.upgrade_bytes);
        let mut roots = vec![root.clone()];
        let mut selected = Selected::new(&archive);
        selected.visit(root, 0)?;
        // Current selections use the same owner augmentation as SQL resolution.
        // Historical forward facts do not invent an exact historical owner edge.
        if heads.get(&root.asset_id) == Some(root) {
            loop {
                let owners = selected
                    .seen
                    .iter()
                    .filter_map(|reference| archive.revisions[reference].contextual_owner)
                    .filter(|owner| !selected.identities.contains_key(owner))
                    .collect::<BTreeSet<_>>();
                if owners.is_empty() {
                    break;
                }
                for owner in owners {
                    let owner = heads
                        .get(&owner)
                        .ok_or_else(|| incomplete("current Map owner Part unavailable"))?;
                    if archive.revisions[owner].kind != crate::library_assets::AssetKind::Part {
                        return Err(incomplete("current Map owner has a different kind"));
                    }
                    selected.visit(owner, 0)?;
                    roots.push(owner.clone());
                }
            }
        }
        let (manifest, files) =
            super::super::manifest_measure::inventory(roots, selected.objects, selected.blobs)?;
        result.max_group_assets = result.max_group_assets.max(selected.seen.len() as u64);
        result.max_group_inventory_files = result
            .max_group_inventory_files
            .max(files)
            .max(selected.inventory_admission);
        result.max_group_forward_depth = result.max_group_forward_depth.max(selected.depth);
        result.max_sealed_metadata_bytes = result
            .max_sealed_metadata_bytes
            .max(manifest)
            .max(discovery_bytes);
        result.max_group_charged_bytes = result
            .max_group_charged_bytes
            .max(add(add(selected.charged, manifest)?, discovery_bytes)?);
    }
    Ok(())
}

#[cfg(test)]
#[path = "measure/tests.rs"]
mod tests;

struct Selected<'a> {
    archive: &'a facts::Archive,
    seen: BTreeSet<AssetRevisionRef>,
    visiting: BTreeSet<AssetRevisionRef>,
    identities: BTreeMap<Uuid, AssetDigest>,
    objects: BTreeMap<AssetDigest, ObjectKind>,
    blobs: BTreeMap<AssetDigest, u64>,
    charged: u64,
    depth: u64,
    review_count: u64,
    inventory_admission: u64,
}

impl<'a> Selected<'a> {
    fn new(archive: &'a facts::Archive) -> Self {
        Self {
            archive,
            seen: BTreeSet::new(),
            visiting: BTreeSet::new(),
            identities: BTreeMap::new(),
            objects: BTreeMap::new(),
            blobs: BTreeMap::new(),
            charged: 0,
            depth: 0,
            review_count: 0,
            inventory_admission: 0,
        }
    }

    fn evidence(&mut self, items: &[AssetDigest]) -> Result<(), EngineError> {
        for digest in items {
            if !self.blobs.contains_key(digest) {
                let bytes = *self
                    .archive
                    .blobs
                    .get(digest)
                    .ok_or_else(|| incomplete("retained evidence blob missing"))?;
                self.charged = add(self.charged, bytes)?;
                self.blobs.insert(digest.clone(), bytes);
            }
        }
        Ok(())
    }

    fn visit(&mut self, reference: &AssetRevisionRef, depth: u64) -> Result<(), EngineError> {
        if self.seen.contains(reference) {
            return Ok(());
        }
        if !self.visiting.insert(reference.clone()) {
            return Err(incomplete("forward dependency cycle"));
        }
        if self
            .identities
            .insert(reference.asset_id, reference.revision_id.clone())
            .is_some_and(|prior| prior != reference.revision_id)
        {
            return Err(incomplete(
                "selected forward closure has conflicting exact revisions",
            ));
        }
        let archive = self.archive;
        let fact = archive
            .revisions
            .get(reference)
            .ok_or_else(|| incomplete("exact dependency revision missing"))?;
        let provenance = archive
            .provenance
            .get(&fact.provenance)
            .ok_or_else(|| incomplete("retained provenance missing"))?;
        let payload = *archive
            .blobs
            .get(&fact.payload)
            .ok_or_else(|| incomplete("retained payload missing"))?;
        // Match closure::exact's reader/owned-payload charge, including its
        // second exact payload allocation; shared provenance is read per asset.
        self.charged = add(
            self.charged,
            add(
                add(fact.bytes, provenance.bytes)?,
                add(add(payload, payload)?, fact.upgrade_bytes)?,
            )?,
        )?;
        self.depth = self.depth.max(add(depth, 1)?);
        for child in &fact.edges {
            self.visit(child, add(depth, 1)?)?;
        }
        self.objects
            .insert(reference.revision_id.clone(), ObjectKind::AssetRevision);
        self.objects
            .insert(fact.provenance.clone(), ObjectKind::Provenance);
        self.blobs.insert(fact.payload.clone(), payload);
        self.evidence(&provenance.evidence)?;
        if let Some(reviews) = archive.reviews.get(reference) {
            for review in reviews {
                // Match Builder::reviews' admission expression, which includes
                // review entries in both the review and object indexes.
                self.inventory_admission = self
                    .inventory_admission
                    .max(add(add(self.review_count, self.objects.len() as u64)?, 1)?);
                if !self.objects.contains_key(&review.digest) {
                    self.charged = add(self.charged, review.bytes)?;
                    self.evidence(&review.evidence)?;
                    self.objects
                        .insert(review.digest.clone(), ObjectKind::Review);
                    self.review_count = add(self.review_count, 1)?;
                }
            }
        }
        self.visiting.remove(reference);
        self.seen.insert(reference.clone());
        Ok(())
    }
}
