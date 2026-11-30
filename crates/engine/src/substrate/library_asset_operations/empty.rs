//! One canonical empty portable release, used by explicit adoption and fresh Projects.
use super::*;
use crate::library_assets::{Actor, PROFILE, encode_metadata};

pub(crate) fn profile(
    project: Uuid,
    release_id: Uuid,
    publisher: &str,
) -> Result<(LibraryStateValues, LibraryContent), EngineError> {
    let lock = ProjectLibraryLock::empty()?;
    let release = LibraryReleaseManifest {
        schema_version: 1,
        collection_id: project,
        release_id,
        publisher: Actor {
            recorded_id: Some(publisher.into()),
            display_name: None,
            verification_evidence: vec![],
        },
        profile: PROFILE.into(),
        roots: vec![],
        closure_digest: lock.closure_digest.clone(),
        objects: vec![],
        blobs: vec![],
        publication_record_refs: vec![],
        extensions: None,
    };
    let release_bytes = encode_metadata(&release)?;
    let digest = release.fingerprint()?;
    let discovery = LibraryDiscovery {
        schema_version: 1,
        collection_id: release.collection_id,
        profile: PROFILE.into(),
        manifest_ref: digest.clone(),
    };
    let state = LibraryStateValues {
        lock: encode_metadata(&lock)?,
        catalog: encode_metadata(&discovery)?,
    };
    Ok((
        state,
        LibraryContent::Record {
            record_type: LibraryRecordType::ReleaseManifest,
            fingerprint: digest.as_str().into(),
            bytes: release_bytes,
        },
    ))
}

pub(crate) fn genesis(project: Uuid) -> Result<(LibraryStateValues, LibraryContent), EngineError> {
    profile(
        project,
        Uuid::new_v5(&project, b"initial-library-release"),
        "datum-project-genesis",
    )
}

/// The ordinary native header and a SetState are insufficient on their own.
/// The first managed change must consume this Project's deterministic empty release,
/// whose original immutable bytes must still exist at their fingerprinted path.
pub(super) fn born_managed_profile(
    project: Uuid,
    transaction: &super::super::TransactionRecord,
    prefix: &[super::super::TransactionRecord],
    shards: &[super::super::SourceShardRef],
) -> Result<Option<u64>, EngineError> {
    use super::super::Operation;
    if !transaction
        .operations
        .iter()
        .any(|op| matches!(op, Operation::LibraryAssets { .. }))
    {
        return Ok(None);
    }
    verify_first_transition(project, prefix, shards)
}

/// Promoted tips can match the on-disk revision without applying operations.
/// Authenticate the origin before either the direct or adjusted tip can return.
pub(in crate::substrate) fn verify_first_transition(
    project: Uuid,
    journal: &[super::super::TransactionRecord],
    shards: &[super::super::SourceShardRef],
) -> Result<Option<u64>, EngineError> {
    use super::super::{Operation, SourceShardKind};
    let first = journal
        .iter()
        .flat_map(|record| &record.operations)
        .find_map(|op| match op {
            Operation::LibraryAssets { operation } => Some(operation),
            _ => None,
        });
    let (owner, previous) = match first {
        None => return Ok(None),
        Some(LibraryAssetOperation::AdoptProfile {
            project_id,
            preimage,
            ..
        }) => {
            super::recorded_legacy_header(project, *project_id, preimage)?;
            return Ok(None);
        }
        Some(LibraryAssetOperation::RefuseProfileInverse { .. }) => {
            return Err(refusal(
                "library profile inverse cannot start Project history",
            ));
        }
        Some(LibraryAssetOperation::SetState {
            project_id,
            previous,
            ..
        }) => (project_id, previous),
    };
    let (initial, release) = genesis(project)?;
    let Some(root) = shards
        .iter()
        .find(|s| s.kind == SourceShardKind::ProjectManifest && s.schema_version == Some(2))
        .and_then(|s| s.path.parent())
    else {
        return Err(refusal(
            "Project genesis library requires the owning managed version-2 header",
        ));
    };
    if *owner != project || *previous != initial {
        return Err(refusal(
            "First managed library transition differs from the Project genesis baseline",
        ));
    }
    let limits = super::super::library_asset_resolver::server_policy()?;
    let original = super::super::library_asset_resolver::read_content(
        root,
        &release.relative_path()?,
        &BTreeMap::new(),
        limits.metadata_bytes.min(release.bytes().len()),
    )?;
    if original != release.bytes() {
        return Err(refusal(
            "Project genesis release differs from its original content",
        ));
    }
    Ok(Some(2))
}
