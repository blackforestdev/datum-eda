//! Measure the same typed selected-closure manifest shape without inventing
//! engineering content. Digests have their real fixed-width wire representation.
use crate::{
    error::EngineError,
    library_assets::{
        Actor, AssetDigest, AssetRevisionRef, PROFILE, encode_metadata,
        manifest::{BlobEntry, LibraryDiscovery, LibraryReleaseManifest, ObjectEntry, ObjectKind},
    },
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone)]
pub(super) struct Node {
    pub reference: AssetRevisionRef,
    pub provenance: AssetDigest,
    pub payload: (AssetDigest, u64),
    pub source: (AssetDigest, u64),
}

pub(super) fn measure<'a>(
    nodes: impl IntoIterator<Item = &'a Node>,
) -> Result<(u64, u64), EngineError> {
    let mut objects = BTreeMap::new();
    let mut blobs = BTreeMap::new();
    let mut roots = BTreeSet::new();
    for node in nodes {
        roots.insert(node.reference.clone());
        objects.insert(
            node.reference.revision_id.clone(),
            ObjectKind::AssetRevision,
        );
        objects.insert(node.provenance.clone(), ObjectKind::Provenance);
        blobs.insert(node.payload.0.clone(), node.payload.1);
        blobs.insert(node.source.0.clone(), node.source.1);
    }
    inventory(roots.into_iter().collect(), objects, blobs)
}

pub(super) fn inventory(
    mut roots: Vec<AssetRevisionRef>,
    objects: BTreeMap<AssetDigest, ObjectKind>,
    blobs: BTreeMap<AssetDigest, u64>,
) -> Result<(u64, u64), EngineError> {
    roots.sort();
    roots.dedup();
    let files = (objects.len() + blobs.len() + 1) as u64;
    let manifest = LibraryReleaseManifest {
        schema_version: 1,
        collection_id: uuid::Uuid::nil(),
        release_id: uuid::Uuid::nil(),
        publisher: Actor {
            recorded_id: None,
            display_name: None,
            verification_evidence: vec![],
        },
        profile: PROFILE.into(),
        roots,
        closure_digest: AssetDigest::blob(b"measurement only"),
        objects: objects
            .into_iter()
            .map(|(digest, kind)| ObjectEntry { digest, kind })
            .collect(),
        blobs: blobs
            .into_iter()
            .map(|(digest, byte_length)| BlobEntry {
                digest,
                byte_length,
                media_type: "application/octet-stream".into(),
            })
            .collect(),
        publication_record_refs: vec![],
        extensions: None,
    };
    Ok((encode_metadata(&manifest)?.len() as u64, files))
}

/// The selected reader also reads the target store's catalog pointer. All
/// variable fields in this canonical record have fixed-width encodings.
pub(super) fn discovery_size() -> Result<u64, EngineError> {
    let discovery = LibraryDiscovery {
        schema_version: 1,
        collection_id: uuid::Uuid::nil(),
        profile: PROFILE.into(),
        manifest_ref: AssetDigest::blob(&[]),
    };
    Ok(encode_metadata(&discovery)?.len() as u64)
}
