//! Bounded affected-head plans; retained unrelated payload/history stays on disk.
use super::*;
use crate::{
    api::native_write::{
        WriteProvenance,
        library_asset_adoption::{self, CandidateChange, CandidateRequest},
    },
    library_assets::{VerifiedAsset, encode_metadata},
    substrate::library_asset_resolver::release::LibraryReleaseSnapshot,
};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub(super) struct Heads {
    pub(super) heads: Vec<AssetRevisionRef>,
    pub(super) roots: Vec<AssetRevisionRef>,
}

/// Emit the process resident set at a mutation phase boundary when
/// `DATUM_COALESCE_PHASE_RSS` is set. Zero cost when unset. Used to attribute
/// the bulk-coalesce peak across closure resolve, draft build, staging, the
/// changed-exact reads and the validation re-resolve.
pub(super) fn phase_rss(label: &str) {
    if std::env::var_os("DATUM_COALESCE_PHASE_RSS").is_none() {
        return;
    }
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        if let Some(rss) = status.lines().find_map(|l| l.strip_prefix("VmRSS:")) {
            eprintln!("[phase-rss] {label}: {}", rss.trim());
        }
    }
}

pub(super) fn request(
    conn: &mut Connection,
    request: Request,
    value: &Value,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    let (id, expected) = match &request {
        Request::RetainUpstream {
            request_id,
            expected_generation,
            ..
        }
        | Request::Import {
            request_id,
            expected_generation,
            ..
        }
        | Request::CommitDefinition {
            request_id,
            expected_generation,
            ..
        }
        | Request::Create {
            request_id,
            expected_generation,
            ..
        }
        | Request::Coalesce {
            request_id,
            expected_generation,
            ..
        }
        | Request::Revise {
            request_id,
            expected_generation,
            ..
        }
        | Request::Undo {
            request_id,
            expected_generation,
            ..
        }
        | Request::Redo {
            request_id,
            expected_generation,
            ..
        } => (*request_id, *expected_generation),
        _ => return Err(refusal("unsupported schema2 library mutation")),
    };
    if let Some(result) = retry(conn, id, value)? {
        return Ok(result);
    }
    if generation(conn)? != expected {
        return Err(refusal("stale SQL library generation"));
    }
    match request {
        Request::RetainUpstream {
            candidate,
            selection,
            previous,
            ..
        } => super::upstream::retain(
            conn,
            id,
            expected,
            value,
            selection.read(&candidate, limits)?,
            &previous,
            limits,
        ),
        Request::CommitDefinition {
            base,
            definition,
            expected_preview_digest,
            actor,
            purpose,
            changed_at,
            ..
        } => {
            if definition.fields.contains_key("restore_source_geometry")
                && super::history::hints(conn)?.1.is_some()
            {
                return Err(refusal(
                    "source geometry refresh would displace existing redo history",
                ));
            }
            let plan = super::super::authoring::plan(conn, expected, base, definition)?;
            if plan.preview_digest != expected_preview_digest {
                return Err(refusal(
                    "definition preview changed; inspect a new preview before saving",
                ));
            }
            super::definitions::commit(
                conn, id, expected, value, plan, actor, purpose, changed_at, limits,
            )
        }
        Request::Create {
            kind,
            payload_json,
            actor,
            purpose,
            changed_at,
            ..
        } => {
            let plan = super::definitions::raw_plan(conn, kind, payload_json, limits)?;
            super::definitions::commit(
                conn, id, expected, value, plan, actor, purpose, changed_at, limits,
            )
        }
        Request::Coalesce {
            actor,
            purpose,
            changed_at,
            aliases,
            ..
        } => super::remap::apply(
            conn, id, expected, aliases, actor, purpose, changed_at, value, limits,
        ),
        Request::Import {
            candidate,
            selection,
            ..
        } => {
            let snapshot = match selection {
                Some(selection) => {
                    if super::history::hints(conn)?.1.is_some() {
                        return Err(refusal(
                            "selected import would discard outstanding library redo history",
                        ));
                    }
                    selection.read(&candidate, limits)?
                }
                None => {
                    crate::substrate::library_asset_resolver::release::read_candidate_bytes(
                        &candidate,
                    )?
                    .1
                }
            };
            let selected = crate::library_assets::inspect_closure(
                &snapshot.manifest.roots,
                &snapshot.assets,
                crate::library_assets::ClosureLimits {
                    max_nodes: limits.files,
                    max_depth: limits.depth,
                },
            )?;
            let mut after = Heads {
                heads: selected.assets().keys().cloned().collect(),
                roots: snapshot.manifest.roots.clone(),
            };
            for reference in &after.heads {
                if current(conn, reference.asset_id)?
                    .as_ref()
                    .is_some_and(|r| r != reference)
                {
                    return Err(refusal(
                        "import conflicts with an active SQL revision; revise explicitly",
                    ));
                }
            }
            // Dependencies may also be independently authored collection roots.
            // Import unions roots; entering a dependency in the changed scope
            // must not revoke its existing membership.
            let retained_roots = roots_for(conn, &after.heads)?;
            for reference in &after.heads {
                if retained_roots.contains(&reference.asset_id) {
                    after.roots.push(reference.clone());
                }
            }
            after.roots.sort();
            after.roots.dedup();
            commit(
                conn,
                id,
                expected,
                value,
                CommitStaging::Resident(snapshot),
                after,
                None,
                limits,
            )
        }
        Request::Revise {
            base,
            payload_json,
            actor,
            purpose,
            changed_at,
            ..
        } => {
            if actor.trim().is_empty() || purpose.trim().is_empty() {
                return Err(refusal("revision requires recorded actor and purpose"));
            }
            let read = conn.transaction()?;
            if generation(&read)? != expected {
                return Err(refusal("stale SQL revision generation"));
            }
            if current(&read, base.asset_id)?.as_ref() != Some(&base) {
                return Err(refusal("revision is not the selected current SQL head"));
            }
            let affected = affected(&read, &base, limits.files)?;
            let mut snapshot = super::super::closure::resolve(&read, &affected, limits)?;
            let raw: Value = crate::library_assets::reader_view::read(payload_json.as_bytes())?;
            let kind = snapshot
                .assets
                .get(&base)
                .ok_or_else(|| refusal("revision base is unavailable"))?
                .revision()
                .kind;
            let mut selected_roots = snapshot.manifest.roots.clone();
            for slot in crate::library_assets::payload_reference_slots(kind, &raw)? {
                let target = current(&read, slot.target_id)?
                    .ok_or_else(|| refusal("revised definition dependency is unavailable"))?;
                if !snapshot.assets.contains_key(&target) {
                    selected_roots.push(target);
                }
            }
            selected_roots.sort();
            selected_roots.dedup();
            if selected_roots != snapshot.manifest.roots {
                snapshot = super::super::closure::resolve(&read, &selected_roots, limits)?;
            }
            super::prospective::validate_raw_relationships(&read, &snapshot, &base, &raw)?;
            if kind == crate::library_assets::AssetKind::Unit {
                super::prospective::validate_unit_ownership(&read, Some(&base), &raw)?;
            }
            let source = serde_json::from_value(value["commit_source"].clone())?;
            let provenance = WriteProvenance::new(actor, source, purpose);
            let changed_at = super::super::revision_sequence::save_time(&read, changed_at)?;
            let change = CandidateRequest {
                expected_catalog: snapshot.manifest.fingerprint()?,
                change: CandidateChange::native_edit(base, payload_json, limits.blob_bytes)?,
                changed_at,
                provenance_override: None,
            };
            let draft = library_asset_adoption::capture::revise_inventory(
                &|id| super::super::revision_sequence::next(&read, id, value),
                &snapshot.manifest.roots,
                &snapshot.assets,
                &provenance,
                change,
                limits,
            )?;
            if draft.changed.is_empty() {
                return Err(refusal("SQL revision has no engineering change"));
            }
            let roots = roots_for(&read, &draft.changed)?;
            let mut after = Heads {
                heads: draft.changed.clone(),
                roots: vec![],
            };
            for reference in &draft.changed {
                if roots.contains(&reference.asset_id) {
                    after.roots.push(reference.clone());
                }
            }
            // The existing pure revision planner supplies exactly new immutable
            // records. It never scans native project files in SQL scope.
            let mut updated = snapshot;
            for item in draft.content {
                use crate::substrate::library_asset_operations::LibraryContent;
                match item {
                    LibraryContent::Blob { fingerprint, bytes } => {
                        updated
                            .blobs
                            .insert(AssetDigest::parse(fingerprint)?, bytes);
                    }
                    LibraryContent::Record {
                        fingerprint,
                        record_type,
                        bytes,
                    } => {
                        let kind=match record_type{
                            crate::substrate::library_asset_operations::LibraryRecordType::AssetRevision=>crate::library_assets::manifest::ObjectKind::AssetRevision,
                            crate::substrate::library_asset_operations::LibraryRecordType::Provenance=>crate::library_assets::manifest::ObjectKind::Provenance,
                            _=>return Err(refusal("unexpected revision-planner record")),
                        };
                        let digest = AssetDigest::parse(fingerprint)?;
                        updated.manifest.objects.push(
                            crate::library_assets::manifest::ObjectEntry {
                                digest: digest.clone(),
                                kind,
                            },
                        );
                        updated.objects.insert(digest, bytes);
                    }
                }
            }
            read.commit()?;
            commit(
                conn,
                id,
                expected,
                value,
                CommitStaging::Resident(updated),
                after,
                None,
                limits,
            )
        }
        Request::Undo { transaction_id, .. } | Request::Redo { transaction_id, .. } => {
            let redo = value["action"] == json!("redo");
            super::history::check_target(conn, redo, transaction_id)?;
            let pair:Option<(String,String)>=conn.query_row("SELECT before_heads,after_heads FROM workspace_transactions WHERE transaction_uuid=?1",[transaction_id.to_string()],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;
            let (before, after) = if let Some((before, after)) = pair {
                (
                    serde_json::from_str::<Heads>(&before)?,
                    serde_json::from_str::<Heads>(&after)?,
                )
            } else {
                super::legacy::heads(conn, transaction_id, limits)?
            };
            let (required, target) = if redo {
                (before, after)
            } else {
                (after, before)
            };
            let scope: Vec<_> = required
                .heads
                .iter()
                .chain(target.heads.iter())
                .map(|r| r.asset_id)
                .collect();
            compare_heads(conn, &required, &scope)?;
            let roots: Vec<_> = target.heads.clone();
            // Undo/redo restores retained history; stage it as StreamedRoots so
            // commit() resolves+stages in bounded batches rather than building the
            // whole ~8 GB closure up front (PM071). The empty case keeps the
            // resident empty snapshot (nothing to stream).
            let staging = if roots.is_empty() {
                CommitStaging::Resident(empty_snapshot(conn)?)
            } else {
                CommitStaging::StreamedRoots(roots)
            };
            commit(
                conn,
                id,
                expected,
                value,
                staging,
                target,
                Some(scope),
                limits,
            )
        }
        _ => unreachable!(),
    }
}

pub(crate) fn current(
    conn: &Connection,
    id: Uuid,
) -> Result<Option<AssetRevisionRef>, EngineError> {
    let digest: Option<String> = conn
        .query_row(
            "SELECT revision_digest FROM workspace_heads WHERE asset_uuid=?1",
            [id.to_string()],
            |r| r.get(0),
        )
        .optional()?;
    digest
        .map(|revision| {
            Ok(AssetRevisionRef {
                asset_id: id,
                revision_id: AssetDigest::parse(revision)?,
            })
        })
        .transpose()
}

pub(crate) fn affected(
    conn: &Connection,
    base: &AssetRevisionRef,
    max: usize,
) -> Result<Vec<AssetRevisionRef>, EngineError> {
    let mut queue = VecDeque::from([base.clone()]);
    let mut seen = BTreeSet::new();
    while let Some(reference) = queue.pop_front() {
        if !seen.insert(reference.clone()) {
            continue;
        }
        if seen.len() > max {
            return Err(refusal("affected SQL users exceed bounded job policy"));
        }
        if current(conn, reference.asset_id)?.as_ref() == Some(&reference) {
            queue.extend(super::context::users(conn, reference.asset_id, max)?);
            if let Some(owner) = super::context::owner(conn, &reference)? {
                queue.push_back(owner);
            }
        }
        let mut stmt=conn.prepare("SELECT DISTINCT h.asset_uuid,h.revision_digest FROM dependencies d JOIN workspace_heads h ON h.revision_digest=d.owner_revision WHERE d.target_asset=?1 AND d.target_revision=?2 ORDER BY h.asset_uuid")?;
        for row in stmt.query_map(
            params![
                reference.asset_id.to_string(),
                reference.revision_id.as_str()
            ],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )? {
            let (id, digest) = row?;
            queue.push_back(AssetRevisionRef {
                asset_id: id
                    .parse()
                    .map_err(|_| refusal("invalid dependent SQL UUID"))?,
                revision_id: AssetDigest::parse(digest)?,
            });
        }
    }
    Ok(seen.into_iter().collect())
}

pub(super) fn roots_for(
    conn: &Connection,
    refs: &[AssetRevisionRef],
) -> Result<BTreeSet<Uuid>, EngineError> {
    let mut roots = BTreeSet::new();
    for reference in refs {
        let count: i64 = conn.query_row(
            "SELECT count(*) FROM collection_members WHERE asset_uuid=?1",
            [reference.asset_id.to_string()],
            |r| r.get(0),
        )?;
        if count != 0 {
            roots.insert(reference.asset_id);
        }
    }
    Ok(roots)
}

pub(crate) fn retry(
    conn: &Connection,
    id: Uuid,
    value: &Value,
) -> Result<Option<Value>, EngineError> {
    let prior: Option<(String, String)> = conn
        .query_row(
            "SELECT request_hash,result FROM workspace_transactions WHERE transaction_uuid=?1",
            [id.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    if let Some((hash, result)) = prior {
        if hash != super::super::writer::request_hash(value)?.as_str() {
            return Err(refusal("SQL request idempotency collision"));
        }
        return Ok(Some(serde_json::from_str(&result)?));
    }
    // An upgrade never makes a previously committed v1 request repeat a write.
    super::super::writer::retry(conn, id, value)
}

fn before(conn: &Connection, scope: &BTreeSet<Uuid>) -> Result<Heads, EngineError> {
    let mut result = Heads::default();
    for id in scope {
        if let Some(reference) = current(conn, *id)? {
            if roots_for(conn, std::slice::from_ref(&reference))?.contains(id) {
                result.roots.push(reference.clone());
            }
            result.heads.push(reference);
        }
    }
    Ok(result)
}

fn compare_heads(conn: &Connection, required: &Heads, scope: &[Uuid]) -> Result<(), EngineError> {
    let scope = scope.iter().copied().collect();
    if canonical_text(&before(conn, &scope)?)? != canonical_text(required)? {
        return Err(refusal("SQL history preimage/head set changed"));
    }
    Ok(())
}

pub(super) fn retain_content(
    tx: &Connection,
    snapshot: &LibraryReleaseSnapshot,
    limits: LibraryAssetLimits,
) -> Result<(), EngineError> {
    for (digest, bytes) in &snapshot.blobs {
        super::super::writer::retain_content(
            tx,
            digest.as_str(),
            "application/octet-stream",
            bytes,
        )?;
    }
    for entry in &snapshot.manifest.objects {
        super::super::writer::retain_record(
            tx,
            entry.digest.as_str(),
            serde_json::to_value(entry.kind)?.as_str().unwrap(),
            &snapshot.objects[&entry.digest],
        )?;
        if entry.kind == crate::library_assets::manifest::ObjectKind::Review {
            let review: crate::library_assets::review::AssetReview =
                crate::library_assets::decode_metadata(
                    &snapshot.objects[&entry.digest],
                    limits.metadata_bytes,
                )?;
            tx.execute(
                "INSERT OR IGNORE INTO review_subjects VALUES(?1,?2,?3)",
                params![
                    entry.digest.as_str(),
                    review.subject.asset_id.to_string(),
                    review.subject.revision_id.as_str()
                ],
            )?;
        }
    }
    Ok(())
}

/// How commit() obtains the closure it stages into its single transaction.
pub(super) enum CommitStaging {
    /// A fully-built (possibly transformed) snapshot, staged as-is then released.
    /// Every path that transforms the closure in memory (create/revise/import/
    /// coalesce) uses this.
    Resident(LibraryReleaseSnapshot),
    /// Roots whose closure is a pure resolve+stage of retained content (undo/redo).
    /// Staged in bounded batches so residency scales with the batch, not the store
    /// (the measured ~8 GB undo `commit:entry` snapshot). validate_streaming
    /// re-resolves each root's closure and re-pulls contextual owners, so the
    /// validated graph matches the resident snapshot's expanded manifest roots.
    StreamedRoots(Vec<AssetRevisionRef>),
}

/// Working-set-bounded resolve+stage for the undo/redo path (PM071). The restored
/// generation's content/records already exist (DBV2 retains history), so staging
/// is idempotent; resolve each bounded batch of roots and run the same
/// retain_content + projection::retain as the resident path, releasing each batch
/// instead of materialising the whole closure. Runs inside the caller's single
/// transaction.
fn stage_streaming(
    tx: &Connection,
    roots: &[AssetRevisionRef],
    proposed: &BTreeMap<Uuid, AssetRevisionRef>,
    limits: LibraryAssetLimits,
) -> Result<(), EngineError> {
    // closure::stage_streaming resolves each bounded batch with the proposed-aware
    // owner closure and the operation-wide admission account (PM071 cross-batch
    // fixes); per batch it hands us the snapshot to stage, then releases it.
    super::super::closure::stage_streaming(tx, roots, proposed, limits, |snapshot| {
        retain_content(tx, snapshot, limits)?;
        // Per-batch interleave (retain_content, then this batch's identities and
        // relationships) is intentional and safe — NOT Increment 2's stricter
        // all-identities-then-all-relationships order. The only IMMEDIATE FK on
        // dependencies/revision_parents is owner_revision -> records, and
        // owner_revision is each asset's OWN revision, staged by this batch's
        // retain_content before its projection::retain; the
        // target -> revisions FK is DEFERRABLE INITIALLY DEFERRED (checked at
        // commit, when every batch is staged). So the interleave cannot trip an FK
        // mid-transaction, and INSERT OR IGNORE makes the final state
        // order-independent.
        super::super::writer::projection::retain(tx, &snapshot.assets)
    })
}

pub(super) fn commit(
    conn: &mut Connection,
    id: Uuid,
    expected: u64,
    value: &Value,
    staging: CommitStaging,
    after: Heads,
    scope: Option<Vec<Uuid>>,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    phase_rss("commit:entry");
    if let Some(result) = retry(&tx, id, value)? {
        return Ok(result);
    }
    if generation(&tx)? != expected {
        return Err(refusal("SQL generation changed during preparation"));
    }
    let scope: BTreeSet<_> = scope
        .unwrap_or_else(|| after.heads.iter().map(|r| r.asset_id).collect())
        .into_iter()
        .collect();
    let before = before(&tx, &scope)?;
    // The operation's complete proposed-head map: the changed heads this commit
    // installs. Streamed resolution (undo staging + validation) consults it so a
    // contextual owner proposed in another batch is selected instead of the stale
    // installed head — the cross-batch owner fix a single whole-set resolve did not
    // need because every proposed head was present in the one closure (PM071).
    let proposed: BTreeMap<Uuid, AssetRevisionRef> = after
        .heads
        .iter()
        .map(|reference| (reference.asset_id, reference.clone()))
        .collect();
    // Stage the operation's closure content/records/identities into the
    // transaction, then expose the roots the post-commit validation consults.
    // Resident: a fully-built (possibly transformed) snapshot staged as-is, then
    // released (b0a40a13) so a bulk coalesce does not hold the whole-library
    // assets alongside the changed-exact reads and the validation re-resolve.
    // StreamedRoots (PM071): undo/redo is a pure resolve+stage of retained
    // content, so resolve and stage it in bounded batches inside this one
    // transaction rather than materialising the whole closure (the measured
    // ~8 GB undo `commit:entry` snapshot). Both stay within the single Immediate
    // transaction; only residency differs.
    let validation_roots_source: Vec<AssetRevisionRef> = match staging {
        CommitStaging::Resident(mut snapshot) => {
            retain_content(&tx, &snapshot, limits)?;
            // An incoming legacy footprint needs its authenticated courtyard
            // projection before the exact reader can verify it in this destination.
            super::super::writer::projection::retain(&tx, &snapshot.assets)?;
            phase_rss("commit:after-stage");
            snapshot.assets = BTreeMap::new();
            snapshot.objects = BTreeMap::new();
            snapshot.blobs = BTreeMap::new();
            phase_rss("commit:after-snapshot-release");
            snapshot.manifest.roots
        }
        CommitStaging::StreamedRoots(roots) => {
            stage_streaming(&tx, &roots, &proposed, limits)?;
            phase_rss("commit:after-stage");
            phase_rss("commit:after-snapshot-release");
            roots
        }
    };
    // Read and project the changed exact definitions after staging, using the
    // shared verifier. No current global manifest or unrelated payload is needed.
    // Working-set-bounded (PM071): stream the changed heads in bounded batches so
    // residency is one batch, not every changed VerifiedAsset at once (the
    // ~7.75 GB `after-changed-exact` peak for a full-store coalesce). A single
    // retain() ran all identities before any relationship, and a changed asset
    // may reference another changed asset, so preserve that exact global order by
    // streaming identities across all batches first, then relationships. `exact`
    // reads only immutable content/records, so each re-read is byte-identical. The
    // identities pass threads one operation-wide byte counter so the aggregate
    // changed-head payload is admitted against total_bytes once (not per batch);
    // payload residency stays one batch, released before the next.
    const CHANGED_EXACT_BATCH: usize = 16;
    let read_batch = |batch: &[AssetRevisionRef],
                      used: &mut usize|
     -> Result<BTreeMap<AssetRevisionRef, VerifiedAsset>, EngineError> {
        let mut staged = BTreeMap::new();
        for reference in batch {
            staged.insert(
                reference.clone(),
                super::super::closure::exact(&tx, reference, limits, used)?.asset,
            );
        }
        Ok(staged)
    };
    // Identities pass: one operation-wide byte counter across all batches so the
    // aggregate changed-head payload is admitted against total_bytes exactly once.
    let mut used = 0;
    for batch in after.heads.chunks(CHANGED_EXACT_BATCH) {
        super::super::writer::projection::retain_identities(&tx, &read_batch(batch, &mut used)?)?;
    }
    // Relationships re-read the same already-admitted heads; a per-batch counter is
    // sufficient here because admission was enforced by the identities pass.
    for batch in after.heads.chunks(CHANGED_EXACT_BATCH) {
        let mut reread = 0;
        super::super::writer::projection::retain_relationships(
            &tx,
            &read_batch(batch, &mut reread)?,
        )?;
    }
    phase_rss("commit:after-changed-exact");
    if !after.heads.is_empty() {
        // Preserve the existing pool graph/mapping validator after a draft,
        // rather than treating matching SQL foreign keys as engineering proof.
        let mut validation_roots: BTreeMap<_, _> = validation_roots_source
            .iter()
            .filter(|reference| !scope.contains(&reference.asset_id))
            .map(|reference| (reference.asset_id, reference.clone()))
            .collect();
        for reference in &after.heads {
            validation_roots.insert(reference.asset_id, reference.clone());
        }
        // Working-set-bounded validation (PM071): validate the same roots in
        // bounded batches instead of materialising every root's closure into one
        // resident snapshot. Residency scales with the batch, not the store; this
        // is the measured `after-validation-reresolve` OOM for bulk commits.
        super::super::closure::validate_streaming(
            &tx,
            &validation_roots.into_values().collect::<Vec<_>>(),
            &proposed,
            limits,
        )?;
    }
    phase_rss("commit:after-validation-reresolve");
    let next = expected
        .checked_add(1)
        .filter(|v| *v <= i64::MAX as u64)
        .ok_or_else(|| refusal("SQL generation exhausted"))?;
    for asset in &scope {
        tx.execute(
            "DELETE FROM workspace_heads WHERE asset_uuid=?1",
            [asset.to_string()],
        )?;
        tx.execute(
            "DELETE FROM collection_members WHERE asset_uuid=?1",
            [asset.to_string()],
        )?;
        tx.execute(
            "DELETE FROM search_documents WHERE asset_uuid=?1",
            [asset.to_string()],
        )?;
        tx.execute(
            "DELETE FROM properties WHERE asset_uuid=?1",
            [asset.to_string()],
        )?;
    }
    let catalog: String = tx.query_row("SELECT catalog FROM store_metadata", [], |r| r.get(0))?;
    let discovery: crate::library_assets::manifest::LibraryDiscovery =
        crate::library_assets::decode_metadata(catalog.as_bytes(), limits.metadata_bytes)?;
    // Insert the new heads and their projections, streaming the changed heads in
    // bounded batches and re-reading each exact definition from the now-staged
    // transaction (PM071): residency stays at one batch rather than holding every
    // changed VerifiedAsset from staging through head insertion. `exact` reads
    // only the immutable content/records rows, unaffected by the scope head and
    // collection deletes above, so the re-read is byte-identical.
    for batch in after.heads.chunks(CHANGED_EXACT_BATCH) {
        let mut used = 0;
        for reference in batch {
            let asset = super::super::closure::exact(&tx, reference, limits, &mut used)?.asset;
            tx.execute(
                "INSERT INTO workspace_heads VALUES(?1,?2,?3)",
                params![
                    reference.asset_id.to_string(),
                    reference.revision_id.as_str(),
                    next
                ],
            )?;
            super::super::writer::projection::project(&tx, reference, &asset, next)?;
        }
    }
    for root in &after.roots {
        tx.execute(
            "INSERT INTO collection_members VALUES(?1,?2,?3)",
            params![
                discovery.collection_id.to_string(),
                root.asset_id.to_string(),
                root.revision_id.as_str()
            ],
        )?;
    }
    let invalid:i64=tx.query_row("SELECT count(*) FROM dependencies d JOIN workspace_heads owner ON owner.revision_digest=d.owner_revision LEFT JOIN workspace_heads target ON target.asset_uuid=d.target_asset AND target.revision_digest=d.target_revision WHERE target.asset_uuid IS NULL",[],|r|r.get(0))?;
    if invalid != 0 {
        return Err(refusal(
            "SQL update would leave active dependencies unresolved or at conflicting revisions",
        ));
    }
    tx.execute("UPDATE store_metadata SET generation=?1", [next])?;
    schema_v2::seal_heads(&tx, next)?;
    super::history::advance(&tx, id, value)?;
    let mut result = response(&tx)?;
    result["transaction_id"] = json!(id);
    result["outcome"] = json!("committed");
    result["changed_assets"] = json!(after.heads);
    result["commit_source"] = value["commit_source"].clone();
    tx.execute(
        "INSERT INTO workspace_transactions VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        params![
            id.to_string(),
            super::super::writer::request_hash(value)?.as_str(),
            value["action"].as_str().unwrap_or(""),
            expected,
            next,
            canonical_text(&before)?,
            canonical_text(&after)?,
            serde_json::to_string(&result)?,
            serde_json::to_string(value)?
        ],
    )?;
    tx.commit().map_err(|error|EngineError::Operation(format!("SQL library commit outcome uncertain for request {id}; reconcile identical request: {error}")))?;
    Ok(result)
}

pub(super) fn empty_snapshot(conn: &Connection) -> Result<LibraryReleaseSnapshot, EngineError> {
    let text: String = conn.query_row("SELECT catalog FROM store_metadata", [], |r| r.get(0))?;
    let catalog: crate::library_assets::manifest::LibraryDiscovery = serde_json::from_str(&text)?;
    let roots: Vec<AssetRevisionRef> = vec![];
    let manifest = crate::library_assets::manifest::LibraryReleaseManifest {
        schema_version: 1,
        collection_id: catalog.collection_id,
        release_id: catalog.collection_id,
        publisher: crate::library_assets::Actor {
            recorded_id: None,
            display_name: None,
            verification_evidence: vec![],
        },
        profile: crate::library_assets::PROFILE.into(),
        roots: vec![],
        closure_digest: AssetDigest::record(
            crate::library_assets::RecordDomain::Closure,
            &encode_metadata(&roots)?,
        ),
        objects: vec![],
        blobs: vec![],
        publication_record_refs: vec![],
        extensions: None,
    };
    Ok(LibraryReleaseSnapshot {
        manifest_bytes: encode_metadata(&manifest)?,
        manifest,
        assets: BTreeMap::new(),
        objects: BTreeMap::new(),
        blobs: BTreeMap::new(),
        reviews: BTreeMap::new(),
    })
}
