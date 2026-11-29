//! Coalesce/Remap apply: collapse provenance-keyed padstacks onto content-class
//! survivors in ONE journaled, reversible transaction (PM068 §3). It reuses the
//! shared v2 commit() path — survivors are created, every footprint is
//! retargeted onto its survivor via a single revise group (one closure pass),
//! and the vacated duplicate padstacks retire through the explicit commit scope.
//! The board-pinned aliases are excluded from both the change set and the scope,
//! so their original payload (name intact, owner_value_hash unchanged) and head
//! survive for the placed-board pins. The journal request carries the complete
//! old→survivor mapping; aliases are the retained identities.
//!
//! The remapped store is a VERIFICATION ARTIFACT (PM068): this verb performs the
//! collapse; it is not a cutover, and ordinary editing of a shared padstack is
//! gated separately (the C7-A4 fork-or-refuse guard, unit U7).
use super::definitions::{append_content, create, refresh};
use super::write;
use super::*;
use crate::api::native_write::{
    WriteProvenance,
    library_asset_adoption::{self, CandidateChange, CandidateRequest},
};
use crate::library_assets::AssetKind;
use crate::substrate::library_asset_resolver::LibraryAssetLimits;
use std::collections::BTreeMap;

#[allow(clippy::too_many_arguments)]
pub(super) fn apply(
    conn: &mut Connection,
    request_id: Uuid,
    expected: u64,
    aliases: Vec<Uuid>,
    actor: String,
    purpose: String,
    changed_at: Option<String>,
    value: &Value,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    if actor.trim().is_empty() || purpose.trim().is_empty() {
        return Err(refusal("coalesce requires recorded actor and purpose"));
    }
    let inputs = super::super::coalesce::apply_inputs(conn, &aliases, limits)?;

    let read = conn.transaction()?;
    if generation(&read)? != expected {
        return Err(refusal("library changed before coalesce preparation"));
    }
    let changed_at = super::super::revision_sequence::save_time(&read, changed_at)?;
    let mut snapshot = super::super::closure::resolve(&read, &inputs.dependencies, limits)?;
    write::phase_rss("remap:after-closure-resolve");
    let source = serde_json::from_value(value["commit_source"].clone())?;
    let provenance = WriteProvenance::new(actor, source, purpose);

    let mut changed = BTreeMap::<Uuid, AssetRevisionRef>::new();
    // Survivors first, so the footprint retargets resolve them in the snapshot.
    for payload_json in &inputs.survivor_payloads {
        let reference = create(
            &read,
            value,
            &mut snapshot,
            AssetKind::Padstack,
            payload_json,
            &provenance,
            changed_at.clone(),
            limits,
        )?;
        changed.insert(reference.asset_id, reference);
    }
    write::phase_rss("remap:after-survivor-creates");
    // Every footprint retarget in ONE revise group — a single closure pass, not
    // one per footprint (which would be O(footprints × catalog)).
    let request = CandidateRequest {
        expected_catalog: snapshot.manifest.fingerprint()?,
        change: CandidateChange::revision_group(
            inputs.selected_footprint,
            inputs.footprint_edits,
            limits.blob_bytes,
        )?,
        changed_at: changed_at.clone(),
        provenance_override: None,
    };
    let roots: Vec<_> = snapshot.assets.keys().cloned().collect();
    let draft = library_asset_adoption::capture::revise_inventory(
        &|id| super::super::revision_sequence::next(&read, id, value),
        &roots,
        &snapshot.assets,
        &provenance,
        request,
        limits,
    )?;
    append_content(&mut snapshot, draft.content)?;
    for reference in draft.changed {
        refresh(&mut snapshot, &reference, limits)?;
        changed.insert(reference.asset_id, reference);
    }
    write::phase_rss("remap:after-revise-draft");

    let survivors = inputs.survivor_count;
    let retained_aliases = inputs.retained_alias_count;
    let retired = inputs.retire.len();
    let heads: Vec<_> = changed.into_values().collect();
    let retained_roots = write::roots_for(&read, &heads)?;
    let roots: Vec<_> = heads
        .iter()
        .filter(|r| retained_roots.contains(&r.asset_id))
        .cloned()
        .collect();
    // Scope = vacated padstacks (retire) ∪ every changed head. commit() deletes
    // scope heads then inserts after.heads: duplicates (in scope, not in heads)
    // retire; survivors + retargeted footprints (in both) land; aliases (in
    // neither) are untouched.
    let scope: Vec<Uuid> = inputs
        .retire
        .iter()
        .copied()
        .chain(heads.iter().map(|r| r.asset_id))
        .collect();
    read.commit()?;
    let mut result = write::commit(
        conn,
        request_id,
        expected,
        value,
        write::CommitStaging::Resident(snapshot),
        write::Heads { heads, roots },
        Some(scope),
        limits,
    )?;
    result["coalesce"] = json!({
        "survivors": survivors,
        "retained_aliases": retained_aliases,
        "retired_padstacks": retired,
    });
    Ok(result)
}
