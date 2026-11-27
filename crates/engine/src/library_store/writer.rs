//! One typed engine transaction owns immutable content, heads and projections.
use super::*;
use crate::{
    library_assets::{
        decode_metadata, encode_metadata,
        manifest::{LibraryDiscovery, LibraryReleaseManifest},
    },
    substrate::{
        CommitSource,
        library_asset_resolver::{LibraryAssetLimits, release},
    },
};
use rusqlite::{OptionalExtension, TransactionBehavior, params};

pub(crate) mod projection;

pub(super) fn retain_content(
    conn: &Connection,
    digest: &str,
    media: &str,
    bytes: &[u8],
) -> Result<(), EngineError> {
    let prior: Option<Vec<u8>> = conn
        .query_row("SELECT bytes FROM content WHERE digest=?1", [digest], |r| {
            r.get(0)
        })
        .optional()?;
    if let Some(prior) = prior {
        if prior != bytes {
            return Err(refusal("library digest collision"));
        }
    } else {
        conn.execute(
            "INSERT INTO content VALUES(?1,?2,?3,?4)",
            params![digest, media, bytes.len() as i64, bytes],
        )?;
    }
    Ok(())
}

pub(super) fn retain_record(
    conn: &Connection,
    digest: &str,
    kind: &str,
    bytes: &[u8],
) -> Result<(), EngineError> {
    let raw = AssetDigest::blob(bytes);
    retain_content(conn, raw.as_str(), "application/json", bytes)?;
    let prior: Option<(String, String)> = conn
        .query_row(
            "SELECT type,raw_content_digest FROM records WHERE digest=?1",
            [digest],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    if let Some((old_kind, old_raw)) = prior {
        if old_kind != kind || old_raw != raw.as_str() {
            return Err(refusal("library record collision"));
        }
    } else {
        conn.execute(
            "INSERT INTO records VALUES(?1,?2,?3)",
            params![digest, kind, raw.as_str()],
        )?;
    }
    Ok(())
}

pub(crate) fn retry(
    conn: &Connection,
    id: Uuid,
    value: &Value,
) -> Result<Option<Value>, EngineError> {
    let prior: Option<(String, String)> = conn
        .query_row(
            "SELECT request_hash,result FROM library_transactions WHERE transaction_uuid=?1",
            [id.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    if let Some((hash, result)) = prior {
        if hash != request_hash(value)?.as_str() {
            return Err(refusal(
                "idempotency key reused with different library request",
            ));
        }
        return Ok(Some(serde_json::from_str(&result)?));
    }
    Ok(None)
}

pub(crate) fn request_hash(value: &Value) -> Result<AssetDigest, EngineError> {
    // Stable object ordering while preserving authored payload_json string bytes.
    Ok(AssetDigest::blob(
        crate::ir::serialization::to_json_deterministic(value)?.as_bytes(),
    ))
}

fn check_generation(conn: &Connection, expected: u64) -> Result<(), EngineError> {
    if generation(conn)? != expected {
        return Err(refusal("stale library generation"));
    }
    Ok(())
}

pub(super) fn import(
    conn: &mut Connection,
    id: Uuid,
    expected: u64,
    path: &Path,
    value: &Value,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    if let Some(result) = retry(conn, id, value)? {
        return Ok(result);
    }
    // Verify bounded source bytes before taking the SQL writer lock.
    let (_, candidate, _) = release::read_candidate_bytes(path)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if let Some(result) = retry(&tx, id, value)? {
        return Ok(result);
    }
    check_generation(&tx, expected)?;
    let (catalog, old) = reader::snapshot(&tx, limits)?;
    let before = canonical_text(&catalog)?;
    for (digest, bytes) in &candidate.blobs {
        retain_content(&tx, digest.as_str(), "application/octet-stream", bytes)?;
    }
    for entry in &candidate.manifest.objects {
        let kind = serde_json::to_value(entry.kind)?
            .as_str()
            .unwrap()
            .to_owned();
        retain_record(
            &tx,
            entry.digest.as_str(),
            &kind,
            &candidate.objects[&entry.digest],
        )?;
    }
    retain_record(
        &tx,
        candidate.manifest.fingerprint()?.as_str(),
        "release-manifest",
        &candidate.manifest_bytes,
    )?;
    let mut manifest = old.manifest;
    for root in &candidate.manifest.roots {
        if let Some(prior) = manifest.roots.iter().find(|r| r.asset_id == root.asset_id) {
            if prior != root {
                return Err(refusal(
                    "import conflicts with an existing workspace head; revise explicitly",
                ));
            }
        } else {
            manifest.roots.push(root.clone());
        }
    }
    manifest.roots.sort();
    for entry in candidate.manifest.objects {
        if !manifest.objects.contains(&entry) {
            manifest.objects.push(entry);
        }
    }
    for entry in candidate.manifest.blobs {
        if !manifest.blobs.contains(&entry) {
            manifest.blobs.push(entry);
        }
    }
    manifest.objects.sort_by(|a, b| a.digest.cmp(&b.digest));
    manifest.blobs.sort_by(|a, b| a.digest.cmp(&b.digest));
    let mut assets = old.assets;
    assets.extend(candidate.assets);
    let closure = crate::library_assets::inspect_closure(
        &manifest.roots,
        &assets,
        crate::library_assets::ClosureLimits {
            max_nodes: limits.files,
            max_depth: limits.depth,
        },
    )?;
    if !closure.graph_report().valid {
        return Err(refusal("combined library graph is invalid"));
    }
    manifest.closure_digest = closure.digest().clone();
    manifest.release_id = id;
    manifest.publication_record_refs.clear();
    finish(tx, id, expected, value, &before, manifest, limits)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn revise(
    conn: &mut Connection,
    id: Uuid,
    expected: u64,
    base: AssetRevisionRef,
    payload: String,
    actor: String,
    purpose: String,
    changed_at: Option<String>,
    value: &Value,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    use crate::api::native_write::{
        context::WriteProvenance,
        library_asset_adoption::{self, CandidateChange, CandidateRequest},
    };
    if actor.trim().is_empty() || purpose.trim().is_empty() {
        return Err(refusal(
            "library revision requires actor and change purpose",
        ));
    }
    if let Some(result) = retry(conn, id, value)? {
        return Ok(result);
    }
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if let Some(result) = retry(&tx, id, value)? {
        return Ok(result);
    }
    check_generation(&tx, expected)?;
    let (catalog, snapshot) = reader::snapshot(&tx, limits)?;
    let source: CommitSource = serde_json::from_value(value["commit_source"].clone())?;
    let provenance = WriteProvenance::new(actor, source, purpose);
    let changed_at = super::revision_sequence::save_time(&tx, changed_at)?;
    let request = CandidateRequest {
        expected_catalog: catalog.manifest_ref.clone(),
        change: CandidateChange::revision(base, Some(payload), false, limits.blob_bytes)?,
        changed_at,
        provenance_override: None,
    };
    let draft = library_asset_adoption::capture::revise_inventory(
        &|id| super::revision_sequence::next(&tx, id, value),
        &snapshot.manifest.roots,
        &snapshot.assets,
        &provenance,
        request,
        limits,
    )?;
    if draft.changed.is_empty() {
        return Err(refusal("library revision has no engineering change"));
    }
    let previous = crate::substrate::library_asset_operations::LibraryStateValues {
        lock: vec![],
        catalog: encode_metadata(&catalog)?,
    };
    let (next, content) = library_asset_adoption::catalog::candidate_state_from_manifest(
        &snapshot.manifest,
        &previous,
        &provenance,
        &draft,
    )?;
    for item in &content {
        use crate::substrate::library_asset_operations::LibraryContent;
        match item {
            LibraryContent::Blob { fingerprint, bytes } => {
                retain_content(&tx, fingerprint, "application/octet-stream", bytes)?
            }
            LibraryContent::Record {
                record_type,
                fingerprint,
                bytes,
            } => retain_record(
                &tx,
                fingerprint,
                serde_json::to_value(record_type)?.as_str().unwrap(),
                bytes,
            )?,
        }
    }
    let next_catalog: LibraryDiscovery = decode_metadata(&next.catalog, limits.metadata_bytes)?;
    let raw = reader::read(
        &tx,
        "records",
        next_catalog.manifest_ref.as_str(),
        limits.metadata_bytes,
        &mut 0,
        limits.total_bytes,
    )?;
    let mut manifest: LibraryReleaseManifest = decode_metadata(&raw, limits.metadata_bytes)?;
    // Request UUID is recorded input, so the authored manifest has no hidden RNG.
    manifest.release_id = id;
    finish(
        tx,
        id,
        expected,
        value,
        &canonical_text(&catalog)?,
        manifest,
        limits,
    )
}

pub(super) fn restore(
    conn: &mut Connection,
    id: Uuid,
    expected: u64,
    target: Uuid,
    redo: bool,
    value: &Value,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    if let Some(result) = retry(conn, id, value)? {
        return Ok(result);
    }
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if let Some(result) = retry(&tx, id, value)? {
        return Ok(result);
    }
    check_generation(&tx, expected)?;
    let (before, after): (String, String) = tx.query_row(
        "SELECT before_catalog,after_catalog FROM library_transactions WHERE transaction_uuid=?1",
        [target.to_string()],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let current: String = tx.query_row("SELECT catalog FROM store_metadata", [], |r| r.get(0))?;
    let (required, next) = if redo {
        (&before, &after)
    } else {
        (&after, &before)
    };
    let read_manifest = |text: &str| -> Result<LibraryReleaseManifest, EngineError> {
        let catalog: LibraryDiscovery = decode_metadata(text.as_bytes(), limits.metadata_bytes)?;
        let bytes = reader::read(
            &tx,
            "records",
            catalog.manifest_ref.as_str(),
            limits.metadata_bytes,
            &mut 0,
            limits.total_bytes,
        )?;
        decode_metadata(&bytes, limits.metadata_bytes)
    };
    let required = read_manifest(required)?;
    let target = read_manifest(next)?;
    let (_, snapshot) = reader::snapshot(&tx, limits)?;
    let mut manifest = snapshot.manifest;
    if manifest.roots != required.roots {
        return Err(refusal(
            "library history target is not the current head/preimage",
        ));
    }
    // Undo restores heads, never shrinks the immutable retained inventory.
    // Exact Get/acquisition of newer revisions remains available after Undo.
    manifest.roots = target.roots;
    manifest.closure_digest = target.closure_digest;
    manifest.release_id = id;
    finish(tx, id, expected, value, &current, manifest, limits)
}

fn finish(
    tx: rusqlite::Transaction<'_>,
    id: Uuid,
    expected: u64,
    value: &Value,
    before: &str,
    manifest: LibraryReleaseManifest,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    let bytes = encode_metadata(&manifest)?;
    retain_record(
        &tx,
        manifest.fingerprint()?.as_str(),
        "release-manifest",
        &bytes,
    )?;
    let catalog = LibraryDiscovery {
        schema_version: 1,
        collection_id: manifest.collection_id,
        profile: crate::library_assets::PROFILE.into(),
        manifest_ref: manifest.fingerprint()?,
    };
    let next = expected
        .checked_add(1)
        .filter(|n| *n <= i64::MAX as u64)
        .ok_or_else(|| refusal("library generation overflow"))?;
    let after = canonical_text(&catalog)?;
    tx.execute(
        "UPDATE store_metadata SET catalog=?1,generation=?2 WHERE singleton=1",
        params![after, next],
    )?;
    let (_, verified) = reader::snapshot(&tx, limits)?;
    projection::update(&tx, &verified, next)?;
    let mut result = response(&tx)?;
    result["transaction_id"] = json!(id);
    result["outcome"] = json!("committed");
    result["commit_source"] = value["commit_source"].clone();
    tx.execute(
        "INSERT INTO library_transactions VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        params![
            id.to_string(),
            request_hash(value)?.as_str(),
            value["action"].as_str().unwrap_or(""),
            expected,
            next,
            before,
            after,
            serde_json::to_string(&result)?,
            serde_json::to_string(value)?
        ],
    )?;
    match tx.commit() {
        Ok(()) => Ok(result),
        Err(error) => Err(EngineError::Operation(format!(
            "library commit outcome uncertain for request {id}; reconnect and retry the identical request before further writes: {error}"
        ))),
    }
}
