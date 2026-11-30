//! Forward coalesce stages one new survivor or revised definition at a time.
//! The original generation, candidate and history transition share one transaction.
use super::*;
use crate::api::native_write::{WriteProvenance, library_asset_adoption::capture};
use crate::library_assets::AssetKind;
use std::collections::{BTreeMap, BTreeSet};
mod inventory;
use inventory::Inventory;

#[allow(clippy::too_many_arguments)]
pub(super) fn apply(
    conn: &mut Connection,
    id: Uuid,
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
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    if let Some(prior) = write::retry(&tx, id, value)? {
        return Ok(prior);
    }
    if generation(&tx)? != expected {
        return Err(refusal("library changed before coalesce preparation"));
    }
    let changed_at = super::super::revision_sequence::save_time(&tx, changed_at)?;
    let provenance = WriteProvenance::new(
        actor,
        serde_json::from_value(value["commit_source"].clone())?,
        purpose,
    );
    let aliases: BTreeSet<_> = aliases.into_iter().collect();

    let inventory = Inventory::new(&tx, limits)?;
    let mut source_roots = Vec::new();
    let mut retired = Vec::new();
    let mut alias_heads = Vec::new();
    super::super::coalesce::for_each_padstack(&tx, limits, |reference, payload, class| {
        inventory.group(&reference, &payload, class.survivor)?;
        if aliases.contains(&reference.asset_id) {
            alias_heads.push(reference.clone());
        } else {
            retired.push(reference.asset_id);
        }
        source_roots.push(reference);
        Ok(())
    })?;
    if alias_heads.len() != aliases.len() {
        return Err(refusal(
            "each retained alias must be an active padstack head before coalesce",
        ));
    }
    let mut selected = None;
    super::super::coalesce::for_each_head(&tx, "footprint", |reference, _| {
        selected.get_or_insert(reference.asset_id);
        source_roots.push(reference);
        Ok(())
    })?;
    let selected = selected.ok_or_else(|| refusal("coalesce found no footprints to retarget"))?;
    super::super::closure::validated_basis(&tx, &source_roots, limits, |reference, kind| {
        inventory.set_base(&reference, kind)
    })?;
    write::phase_rss("remap:after-closure-resolve");

    let mut changed = BTreeMap::new();
    let mut survivors = 0;
    inventory.for_each_survivor(|id, payload| {
        survivors += 1;
        if aliases.contains(&id) {
            inventory.verify_pinned_survivor(id)?;
            return Ok(());
        }
        let mut item = write::empty_snapshot(&tx)?;
        let reference = super::definitions::create(
            &tx,
            value,
            &mut item,
            AssetKind::Padstack,
            &payload,
            &provenance,
            changed_at.clone(),
            limits,
        )?;
        write::retain_content(&tx, &item, limits)?;
        inventory.set_base(&reference, AssetKind::Padstack)?;
        changed.insert(id, reference);
        Ok(())
    })?;
    write::phase_rss("remap:after-survivor-creates");

    // The revision-group builder seals each ID once, including dependencies
    // reached before their own root. Ordinals derive from the preimage because
    // new revision projections are installed only in the common commit path.
    let roots = inventory.check_basis()?;
    super::super::courtyard_migration::upgrade_writable_projection(&tx)?;
    for reference in capture::revise_staged(
        &inventory,
        &|asset| super::super::revision_sequence::next(&tx, asset, value),
        selected,
        &roots,
        &provenance,
        changed_at,
        limits,
    )? {
        changed.insert(reference.asset_id, reference);
    }
    inventory.retain_unchanged()?;
    drop(roots);
    drop(inventory);
    write::phase_rss("remap:after-revise-draft");

    let heads: Vec<_> = changed.into_values().collect();
    let retained_roots = write::roots_for(&tx, &heads)?;
    let roots = heads
        .iter()
        .filter(|r| retained_roots.contains(&r.asset_id))
        .cloned()
        .collect();
    let retired_count = retired.len();
    retired.extend(heads.iter().map(|r| r.asset_id));
    let summary = json!({"survivors":survivors,"retained_aliases":aliases.len(),"retired_padstacks":retired_count});
    write::commit_in_transaction(
        tx,
        id,
        expected,
        value,
        write::CommitStaging::Coalesced {
            roots: source_roots,
            summary,
            alias_heads,
        },
        write::Heads { heads, roots },
        Some(retired),
        limits,
    )
}
