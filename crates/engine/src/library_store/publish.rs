//! Publish a read-only native store from a snapshot of reviewed, selected definitions.
pub(super) mod source_inventory;

use super::*;
use crate::library_assets::{PROFILE, manifest::LibraryDiscovery};
use crate::substrate::library_asset_resolver::{
    LibraryAssetLimits, release::LibraryReleaseSnapshot,
};
use rusqlite::params;
use std::collections::BTreeSet;

fn passed(conn: &Connection, reference: &AssetRevisionRef) -> Result<bool, EngineError> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM asset_triage WHERE criterion='origin' AND state='pass'
        AND length(trim(basis,char(9,10,11,12,13,32)))>0 AND asset_uuid=?1 AND revision_digest=?2)",
        params![
            reference.asset_id.to_string(),
            reference.revision_id.as_str()
        ],
        |r| r.get(0),
    )?)
}

pub(super) fn publish(
    conn: &mut Connection,
    generation_pin: u64,
    roots: &[AssetRevisionRef],
    destination: &Path,
    compress_kinds: &[crate::library_assets::AssetKind],
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    let read = conn.transaction()?;
    if schema_v2::version(&read)? != 2 || generation(&read)? != generation_pin {
        return Err(refusal("Release needs the current schema2 generation"));
    }
    v2::query::verify(&read)?;
    if !triage::exists(&read)? {
        return Err(refusal("Release has no recorded origin authority"));
    }
    if roots.is_empty() || roots.len() > limits.files {
        return Err(refusal("Release needs bounded, explicit inventory roots"));
    }
    let mut eligible = BTreeSet::new();
    let mut excluded = Vec::new();
    let mut selected = read.prepare(&format!(
        "SELECT EXISTS(SELECT 1 FROM {} WHERE asset_uuid=?1 AND revision_digest=?2)",
        retirement::VISIBLE_HEADS
    ))?;
    for root in roots {
        if !selected.query_row(
            params![root.asset_id.to_string(), root.revision_id.as_str()],
            |r| r.get::<_, bool>(0),
        )? {
            return Err(refusal("Release root is not the selected revision"));
        }
        if passed(&read, root)? {
            eligible.insert(root.clone());
        } else {
            excluded.push(root.clone());
        }
    }
    drop(selected);
    if eligible.is_empty() {
        return Err(refusal(
            "No selected release roots have an affirmative origin verdict",
        ));
    }
    let snapshot = closure::resolve(&read, &eligible.into_iter().collect::<Vec<_>>(), limits)?;
    for (reference, asset) in &snapshot.assets {
        if !passed(&read, reference)? {
            return Err(refusal(format!(
                "Required release dependency {} {} lacks an affirmative origin verdict",
                reference.asset_id,
                reference.revision_id.as_str()
            )));
        }
        if asset
            .provenance()
            .sources
            .iter()
            .any(|s| s.retained_blob.is_some())
        {
            return Err(refusal(
                "Release revision retains a development source artifact",
            ));
        }
    }
    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let metadata = std::fs::symlink_metadata(parent)?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() || destination.exists() {
        return Err(refusal(
            "Release requires a fresh destination in a regular directory",
        ));
    }
    let stage = parent.join(format!(".datum-library-release-{}.sqlite", Uuid::new_v4()));
    let id = Uuid::new_v4();
    let result = (|| {
        schema::initialize(
            &stage,
            Uuid::new_v4(),
            id,
            snapshot.manifest.collection_id,
            Some(1),
        )?;
        populate(&read, &stage, id, &snapshot, compress_kinds, limits)?;
        read.commit()?;
        let mut verify = open(&stage, id, false)?;
        let check = verify.transaction()?;
        v2::query::verify(&check)?;
        let reopened = closure::resolve(&check, &snapshot.manifest.roots, limits)?;
        if reopened.manifest.closure_digest != snapshot.manifest.closure_digest
            || reopened.assets.keys().ne(snapshot.assets.keys())
        {
            return Err(refusal(
                "Reopened release differs from its verified inventory",
            ));
        }
        for reference in reopened.assets.keys() {
            if !passed(&check, reference)? {
                return Err(refusal("Release lost its exact origin verdict"));
            }
        }
        let mut report = response(&check)?;
        check.commit()?;
        drop(verify);
        std::fs::File::open(&stage)?.sync_all()?;
        std::fs::hard_link(&stage, destination)?;
        std::fs::File::open(parent)?.sync_all().map_err(|err| {
            EngineError::Operation(format!(
                "Release published at {} but directory sync failed: {err}",
                destination.display()
            ))
        })?;
        report["excluded"] = json!(excluded);
        report["destination"] = json!(destination);
        report["inventory_count"] = json!(snapshot.assets.len());
        Ok(report)
    })();
    let _ = std::fs::remove_file(stage);
    result
}

fn populate(
    src: &Connection,
    path: &Path,
    id: Uuid,
    release: &LibraryReleaseSnapshot,
    compress_kinds: &[crate::library_assets::AssetKind],
    limits: LibraryAssetLimits,
) -> Result<(), EngineError> {
    let mut conn = open(path, id, true)?;
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    for (key, bytes) in &release.blobs {
        writer::retain_content(&tx, key.as_str(), "application/octet-stream", bytes)?;
    }
    for entry in &release.manifest.objects {
        writer::retain_record(
            &tx,
            entry.digest.as_str(),
            serde_json::to_value(entry.kind)?.as_str().unwrap(),
            &release.objects[&entry.digest],
        )?;
    }
    let fingerprint = release.manifest.fingerprint()?;
    writer::retain_record(
        &tx,
        fingerprint.as_str(),
        "release-manifest",
        &release.manifest_bytes,
    )?;
    let catalog = LibraryDiscovery {
        schema_version: 1,
        collection_id: release.manifest.collection_id,
        profile: PROFILE.into(),
        manifest_ref: fingerprint,
    };
    tx.execute(
        "UPDATE store_metadata SET catalog=?1,generation=1",
        [canonical_text(&serde_json::to_value(catalog)?)?],
    )?;
    writer::projection::update(&tx, release, 1)?;
    schema_v2::install_tables(&tx)?;
    let mut findings_bytes = 0usize;
    for (reference, asset) in &release.assets {
        v2::identities::retain(&tx, reference, asset)?;
        v2::context::retain(&tx, reference, asset)?;
        for finding in triage::load(src, reference, limits, findings_bytes)? {
            findings_bytes = findings_bytes
                .checked_add(serde_json::to_vec(&finding)?.len())
                .filter(|n| *n <= limits.total_bytes)
                .ok_or_else(|| refusal("Release triage exceeds host admission"))?;
            tx.execute("INSERT INTO asset_triage(asset_uuid,revision_digest,criterion,state,basis,recorded_at) VALUES(?1,?2,?3,?4,?5,?6)",
                params![reference.asset_id.to_string(),reference.revision_id.as_str(),finding["criterion"].as_str(),finding["state"].as_str(),finding["basis"].as_str(),finding["recorded_at"].as_str()])?;
        }
    }
    for (digest, review) in &release.reviews {
        tx.execute(
            "INSERT INTO review_subjects VALUES(?1,?2,?3)",
            params![
                digest.as_str(),
                review.subject.asset_id.to_string(),
                review.subject.revision_id.as_str()
            ],
        )?;
    }
    let footprints = release.assets.iter().filter_map(|(reference, asset)| {
        (asset.revision().kind == crate::library_assets::AssetKind::Footprint).then_some(reference)
    });
    source_inventory::copy(src, &tx, footprints)?;
    schema_v2::seal_heads(&tx, 1)?;
    tx.pragma_update(None, "user_version", 2)?;
    tx.execute("UPDATE store_metadata SET role='installed'", [])?;
    super::packed_payloads::pack(&tx, release, compress_kinds)?;
    tx.commit()?;
    if !compress_kinds.is_empty() {
        // Repack the private stage so the former uncompressed pages do not
        // remain in its freelist or contribute to the shipped file size.
        conn.execute_batch("VACUUM")?;
    }
    Ok(())
}
