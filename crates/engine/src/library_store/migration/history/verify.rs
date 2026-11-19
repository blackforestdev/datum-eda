//! Per-record normalization; historical reviews retain their original result.
use super::*;
use crate::library_assets::{
    AssetKind, AssetProvenance, AssetRevision, Evidence, review::AssetReview,
};
use crate::substrate::library_asset_resolver::counter_policy;
use rusqlite::params;
use serde::de::DeserializeOwned;
use std::collections::BTreeSet;

#[path = "inventory.rs"]
mod inventory;
use super::super::super::{closure, reader, writer};

fn bytes(
    conn: &Connection,
    table: &str,
    digest: &AssetDigest,
    limits: LibraryAssetLimits,
) -> Result<Vec<u8>, EngineError> {
    reader::read(
        conn,
        table,
        digest.as_str(),
        if table == "records" {
            limits.metadata_bytes
        } else {
            limits.blob_bytes
        },
        &mut 0,
        limits.total_bytes,
    )
}

fn record<T: DeserializeOwned + Serialize>(
    conn: &Connection,
    digest: &AssetDigest,
    limits: LibraryAssetLimits,
) -> Result<T, EngineError> {
    decode_metadata(
        &bytes(conn, "records", digest, limits)?,
        limits.metadata_bytes,
    )
}

fn evidence(
    conn: &Connection,
    items: &[Evidence],
    limits: LibraryAssetLimits,
) -> Result<BTreeSet<AssetDigest>, EngineError> {
    let mut retained = BTreeSet::new();
    for item in items {
        if let Some(digest) = &item.retained_blob {
            digest.verify_blob(&bytes(conn, "content", digest, limits)?)?;
            retained.insert(digest.clone());
        }
    }
    Ok(retained)
}

fn provenance_evidence(
    conn: &Connection,
    value: &AssetProvenance,
    limits: LibraryAssetLimits,
) -> Result<BTreeSet<AssetDigest>, EngineError> {
    let mut retained = BTreeSet::new();
    for items in [&value.sources, &value.evidence, &value.rights.evidence] {
        retained.extend(evidence(conn, items, limits)?);
    }
    for actor in value.authors.iter().chain(value.change_actor.iter()) {
        retained.extend(evidence(conn, &actor.verification_evidence, limits)?);
    }
    Ok(retained)
}

fn reference(conn: &Connection, value: &AssetRevisionRef) -> Result<(), EngineError> {
    let present: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM revisions WHERE asset_uuid=?1 AND revision_digest=?2)",
        params![value.asset_id.to_string(), value.revision_id.as_str()],
        |row| row.get(0),
    )?;
    if !present {
        return Err(refusal("retained history exact revision is unavailable"));
    }
    Ok(())
}

pub(in crate::library_store::migration) fn normalize(
    conn: &Connection,
    file: &HistoryFile,
    phase: NormalizationPhase,
    limits: LibraryAssetLimits,
) -> Result<(), EngineError> {
    let Some((kind, digest)) = &file.record else {
        return Ok(());
    };
    let raw = bytes(conn, "records", digest, limits)?;
    if raw.len() as u64 != file.bytes || AssetDigest::blob(&raw) != file.raw_fingerprint {
        return Err(refusal(
            "retained history bytes differ from the frozen source",
        ));
    }
    if classify_record(&file.relative_path, &raw, limits)? != (*kind, digest.clone()) {
        return Err(refusal("retained history record classification changed"));
    }
    match (kind, phase) {
        (LibraryRecordType::AssetRevision, phase) => {
            let revision: AssetRevision = decode_metadata(&raw, limits.metadata_bytes)?;
            let selected = revision.reference()?;
            let exact = closure::exact(conn, &selected, limits, &mut 0)?;
            if phase == NormalizationPhase::Relations {
                // Portable history may name an unavailable ancestor. Preserve
                // that exact parent reference without inventing its record.
                for dependency in &revision.dependencies {
                    reference(conn, &dependency.target)?;
                }
            }
            let assets = BTreeMap::from([(selected, exact.asset)]);
            match phase {
                NormalizationPhase::Headers => {
                    writer::projection::retain_identities(conn, &assets)?
                }
                NormalizationPhase::Relations => {
                    writer::projection::retain_relationships(conn, &assets)?
                }
            }
        }
        (LibraryRecordType::Provenance, NormalizationPhase::Relations) => {
            let value: AssetProvenance = decode_metadata(&raw, limits.metadata_bytes)?;
            provenance_evidence(conn, &value, limits)?;
        }
        (LibraryRecordType::Review, NormalizationPhase::Relations) => {
            let value: AssetReview = decode_metadata(&raw, limits.metadata_bytes)?;
            // Historical review subjects may be external/unavailable, just as
            // in the existing V1 inventory and schema upgrade. Index the exact
            // claim without manufacturing a subject revision or approval.
            evidence(conn, &value.evidence, limits)?;
            evidence(conn, &value.reviewer.verification_evidence, limits)?;
            // Do not reinterpret a failed or stale review as current approval.
            conn.execute(
                "INSERT OR IGNORE INTO review_subjects VALUES(?1,?2,?3)",
                params![
                    digest.as_str(),
                    value.subject.asset_id.to_string(),
                    value.subject.revision_id.as_str()
                ],
            )?;
        }
        (LibraryRecordType::ReleaseManifest, NormalizationPhase::Relations) => {
            let value: LibraryReleaseManifest = decode_metadata(&raw, limits.metadata_bytes)?;
            inventory::verify(conn, &value, limits)?;
        }
        _ => {}
    }
    Ok(())
}

pub(in crate::library_store::migration) fn verify_active(
    project: &Path,
    selection: &HistorySelection,
    conn: &Connection,
    limits: LibraryAssetLimits,
) -> Result<(), EngineError> {
    if &documents(project, limits)? != selection {
        return Err(refusal("managed Project selection changed after inventory"));
    }
    selection.lock.validate()?;
    let active: BTreeSet<_> = selection
        .lock
        .assets
        .iter()
        .map(|a| a.asset.clone())
        .collect();
    for locked in &selection.lock.assets {
        reference(conn, &locked.asset)?;
        let exact = closure::exact(conn, &locked.asset, limits, &mut 0)?;
        if exact.asset.revision().payload_ref != locked.payload_ref
            || exact
                .asset
                .revision()
                .dependencies
                .iter()
                .any(|d| !active.contains(&d.target))
        {
            return Err(refusal(
                "active lock differs from its retained dependency closure",
            ));
        }
        let raw = read(project, &locked.source_path, limits.blob_bytes)?;
        let value: Value = serde_json::from_slice(&raw)?;
        crate::library_assets::verify_native_snapshot(&raw, &value)?;
        exact.asset.payload().verify_materialization(
            &value,
            counter_policy(
                exact.asset.revision().kind,
                exact.asset.revision().payload_schema_version,
            )?,
        )?;
    }
    for binding in &selection.lock.bindings {
        let exact = closure::exact(conn, &binding.component, limits, &mut 0)?;
        if exact.asset.revision().kind != AssetKind::Part {
            return Err(refusal(
                "retained component binding does not identify a Part",
            ));
        }
    }
    for digest in &selection.lock.source_manifests {
        let manifest: LibraryReleaseManifest = record(conn, digest, limits)?;
        if manifest.fingerprint()? != *digest {
            return Err(refusal("retained source manifest fingerprint differs"));
        }
    }
    Ok(())
}
