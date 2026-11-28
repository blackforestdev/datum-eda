//! Read-only Coalesce PLAN: groups every head padstack by its content address
//! (`crate::substrate::padstack_content_address`) and reports the collapse the
//! Coalesce/Remap mutation will perform — the survivor-per-content-class count
//! (PM068 acceptance A1), how many heads still carry an embedded parent-footprint
//! name (the D2(b) drop surface), and the largest classes.
//!
//! This is the diagnostic/preview half of the verb (mirrors PreviewDefinition vs
//! CommitDefinition). It never writes. The mutating apply — which also retains
//! board-pinned identities as provenance aliases per the zero-boards gate ruling
//! — lands as a follow-up and consumes the same content-address primitive, so
//! plan and apply agree on survivors by construction.
use super::*;
use crate::substrate::library_asset_resolver::LibraryAssetLimits;
use crate::substrate::padstack_content_address::content_identity;
use std::collections::BTreeMap;

struct ContentClass {
    survivor: Uuid,
    members: u64,
    named_members: u64,
    sample_member: String,
}

/// Pure grouping: collapse `(asset_uuid, payload)` head padstacks into content
/// classes and render the plan. DB-free so the collapse arithmetic is tested
/// without fixturing a store.
fn summarize(
    rows: impl Iterator<Item = Result<(String, Value), EngineError>>,
) -> Result<Value, EngineError> {
    let mut classes: BTreeMap<String, ContentClass> = BTreeMap::new();
    let mut head_padstacks: u64 = 0;
    let mut heads_with_name: u64 = 0;
    for row in rows {
        let (asset_uuid, payload) = row?;
        let (address, survivor) = content_identity(&payload)?;
        let has_embedded_name = payload
            .get("name")
            .and_then(Value::as_str)
            .is_some_and(|name| !name.is_empty());

        head_padstacks += 1;
        if has_embedded_name {
            heads_with_name += 1;
        }
        let class = classes
            .entry(address.clone())
            .or_insert_with(|| ContentClass {
                survivor,
                members: 0,
                named_members: 0,
                sample_member: asset_uuid.clone(),
            });
        class.members += 1;
        if has_embedded_name {
            class.named_members += 1;
        }
    }

    let content_classes = classes.len() as u64;
    let mut ordered: Vec<(&String, &ContentClass)> = classes.iter().collect();
    ordered.sort_by(|a, b| b.1.members.cmp(&a.1.members).then_with(|| a.0.cmp(b.0)));
    let largest_classes: Vec<Value> = ordered
        .iter()
        .take(10)
        .map(|(address, class)| {
            json!({
                "content_address": address,
                "survivor_uuid": class.survivor.to_string(),
                "members": class.members,
                "named_members": class.named_members,
                "sample_member": class.sample_member,
            })
        })
        .collect();

    let redundancy_ppm = if head_padstacks > 0 {
        (head_padstacks - content_classes) * 1_000_000 / head_padstacks
    } else {
        0
    };
    Ok(json!({
        "outcome": "planned",
        "head_padstacks": head_padstacks,
        "content_classes": content_classes,
        "heads_with_embedded_name": heads_with_name,
        "redundancy_ppm": redundancy_ppm,
        "largest_classes": largest_classes,
    }))
}

/// Read every head padstack payload and report the planned collapse. Read-only.
pub(super) fn plan(conn: &Connection, limits: LibraryAssetLimits) -> Result<Value, EngineError> {
    let mut statement = conn.prepare(
        "SELECT h.asset_uuid, r.payload_digest \
         FROM workspace_heads h \
         JOIN assets a ON a.asset_uuid=h.asset_uuid \
         JOIN revisions r ON r.asset_uuid=h.asset_uuid AND r.revision_digest=h.revision_digest \
         WHERE a.kind='padstack' ORDER BY h.asset_uuid",
    )?;
    let digests: Vec<(String, String)> = statement
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<Result<_, _>>()?;
    summarize(digests.into_iter().map(|(asset_uuid, payload_digest)| {
        // One payload held at a time; a fresh counter bounds each read to the
        // per-blob policy without accumulating across the whole catalog.
        let mut used = 0usize;
        let bytes = super::reader::read(
            conn,
            "content",
            &payload_digest,
            limits.blob_bytes,
            &mut used,
            limits.total_bytes,
        )?;
        let payload: Value = serde_json::from_slice(&bytes)?;
        Ok((asset_uuid, payload))
    }))
}

/// The store-read inputs the Coalesce apply feeds to the commit path: survivor
/// create payloads, per-footprint retargeted payloads, the retire set, and the
/// closure roots. Grouping and retargeting live here (next to the plan) so both
/// halves of the verb agree on survivors by the shared content address.
pub(super) struct ApplyInputs {
    /// New survivor padstack payloads (de-embedded name, uuid = content UUID),
    /// one per content class — the create changes.
    pub(super) survivor_payloads: Vec<String>,
    /// (current footprint head, retargeted payload) — the revise group.
    pub(super) footprint_edits: Vec<(AssetRevisionRef, String)>,
    /// Old padstack asset ids to retire (every head padstack minus the aliases).
    pub(super) retire: Vec<Uuid>,
    /// Current footprint + padstack heads — the closure the commit resolves over.
    pub(super) dependencies: Vec<AssetRevisionRef>,
    /// A representative footprint id for the revise group's `selected`.
    pub(super) selected_footprint: Uuid,
    pub(super) survivor_count: usize,
    pub(super) retained_alias_count: usize,
}

/// Stream every head of `kind`, handing each payload Value to `visit` and
/// dropping it before the next — so the whole-corpus pass never holds more than
/// one payload resident (the apply over 282,596 padstacks must not materialize
/// them all as Value trees at once; that alone reaches the memory-kill range).
fn for_each_head(
    conn: &Connection,
    kind: &str,
    limits: LibraryAssetLimits,
    mut visit: impl FnMut(AssetRevisionRef, Value) -> Result<(), EngineError>,
) -> Result<(), EngineError> {
    let mut statement = conn.prepare(
        "SELECT h.asset_uuid, h.revision_digest, r.payload_digest \
         FROM workspace_heads h \
         JOIN assets a ON a.asset_uuid=h.asset_uuid \
         JOIN revisions r ON r.asset_uuid=h.asset_uuid AND r.revision_digest=h.revision_digest \
         WHERE a.kind=?1 ORDER BY h.asset_uuid",
    )?;
    // Digest triples only (cheap strings), so the row set is not Value-expanded.
    let rows: Vec<(String, String, String)> = statement
        .query_map([kind], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?
        .collect::<Result<_, _>>()?;
    for (asset_uuid, revision_digest, payload_digest) in rows {
        let mut used = 0usize;
        let bytes = super::reader::read(
            conn,
            "content",
            &payload_digest,
            limits.blob_bytes,
            &mut used,
            limits.total_bytes,
        )?;
        let reference = AssetRevisionRef {
            asset_id: asset_uuid
                .parse()
                .map_err(|_| refusal("invalid head asset uuid"))?,
            revision_id: AssetDigest::parse(revision_digest)?,
        };
        visit(reference, serde_json::from_slice(&bytes)?)?;
    }
    Ok(())
}

pub(super) fn apply_inputs(
    conn: &Connection,
    aliases: &[Uuid],
    limits: LibraryAssetLimits,
) -> Result<ApplyInputs, EngineError> {
    use std::collections::{BTreeMap, HashMap, HashSet};
    let alias_set: HashSet<Uuid> = aliases.iter().copied().collect();

    // Group head padstacks by content address → survivor id per old id, and one
    // de-embedded survivor payload per class.
    let mut survivor_of: HashMap<Uuid, Uuid> = HashMap::new();
    let mut survivor_payload: BTreeMap<Uuid, String> = BTreeMap::new();
    let mut retire = Vec::new();
    let mut dependencies = Vec::new();
    // Pass 1: group padstacks. Keep only the compact outputs (uuid→survivor map,
    // one de-embedded payload String per class, retire list, head refs); each
    // payload Value is dropped as the closure returns.
    for_each_head(conn, "padstack", limits, |reference, payload| {
        let (_address, survivor) = content_identity(&payload)?;
        survivor_of.insert(reference.asset_id, survivor);
        if !alias_set.contains(&reference.asset_id) {
            retire.push(reference.asset_id);
        }
        if let std::collections::btree_map::Entry::Vacant(slot) = survivor_payload.entry(survivor) {
            // Mutate the owned payload in place (no clone) into the survivor:
            // EMPTY name (not absent — `Padstack.name` is a required String and
            // library_gui authoring mints `"name":""`; the content address strips
            // `name` either way so the survivor's address is unchanged — terminal
            // identity lives on the pad use, C7/D2(b)) and the content UUID.
            let mut payload = payload;
            let object = payload
                .as_object_mut()
                .ok_or_else(|| refusal("padstack payload is not a JSON object"))?;
            object.insert("name".into(), json!(""));
            object.insert("uuid".into(), json!(survivor.to_string()));
            slot.insert(serde_json::to_string(&payload)?);
        }
        dependencies.push(reference);
        Ok(())
    })?;

    // Pass 2: retarget every footprint pad.padstack edge onto its class survivor,
    // serializing each new payload to its compact String and dropping the Value.
    let mut footprint_edits = Vec::new();
    let mut selected_footprint = None;
    for_each_head(conn, "footprint", limits, |reference, mut payload| {
        if let Some(pads) = payload.get_mut("pads").and_then(Value::as_object_mut) {
            for pad in pads.values_mut() {
                let Some(old) = pad
                    .get("padstack")
                    .and_then(Value::as_str)
                    .and_then(|s| s.parse::<Uuid>().ok())
                else {
                    continue;
                };
                let survivor = survivor_of
                    .get(&old)
                    .ok_or_else(|| refusal("footprint references a padstack with no survivor"))?;
                pad["padstack"] = json!(survivor.to_string());
            }
        }
        selected_footprint.get_or_insert(reference.asset_id);
        dependencies.push(reference.clone());
        footprint_edits.push((reference, serde_json::to_string(&payload)?));
        Ok(())
    })?;

    let selected_footprint =
        selected_footprint.ok_or_else(|| refusal("coalesce found no footprints to retarget"))?;
    Ok(ApplyInputs {
        survivor_count: survivor_payload.len(),
        retained_alias_count: alias_set.len(),
        survivor_payloads: survivor_payload.into_values().collect(),
        footprint_edits,
        retire,
        dependencies,
        selected_footprint,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::substrate::padstack_content_address::content_uuid;
    use serde_json::{Value, json};

    // Mirrors a real head padstack's shape (an SMD land in the integrated
    // store): serde(default) fields carried as null, skip_serializing_if=None
    // fields omitted. `mask` varies the process field so collapse tests can hold
    // geometry constant and change only process.
    fn padstack(uuid: &str, name: &str, mask: &str) -> Value {
        json!({
            "uuid": uuid,
            "name": name,
            "schema_version": 1,
            "annular_ring_nm": Value::Null,
            "antipad": Value::Null,
            "aperture": {"round_rect": {"height_nm": 1_400_000, "rratio_ppm": 243_902, "width_nm": 1_025_000}},
            "drill_nm": Value::Null,
            "layer_span": "front_surface",
            "mask_policy": mask,
            "paste_policy": "inherit",
            "plated": false,
            "process_faces": {"mask": "front", "paste": "front"},
            "thermal": Value::Null
        })
    }

    fn run(rows: Vec<(String, Value)>) -> Value {
        summarize(rows.into_iter().map(Ok)).unwrap()
    }

    #[test]
    fn identical_content_under_different_identity_collapses_to_one_class() {
        // Same geometry+process, different footprint-embedded name and uuid:
        // exactly the 282k->3,929 redundancy shape, one class.
        let report = run(vec![
            (
                "a".into(),
                padstack(
                    "00000000-0000-0000-0000-00000000000a",
                    "R_0805 pad 1 (0)",
                    "inherit",
                ),
            ),
            (
                "b".into(),
                padstack(
                    "00000000-0000-0000-0000-00000000000b",
                    "C_0402 pad 2 (7)",
                    "inherit",
                ),
            ),
            (
                "c".into(),
                padstack(
                    "00000000-0000-0000-0000-00000000000c",
                    "D_SOD123 pad 1 (0)",
                    "inherit",
                ),
            ),
        ]);
        assert_eq!(report["head_padstacks"], json!(3));
        assert_eq!(report["content_classes"], json!(1));
        assert_eq!(report["heads_with_embedded_name"], json!(3));
        assert_eq!(report["largest_classes"][0]["members"], json!(3));
    }

    #[test]
    fn a_process_only_difference_stays_a_distinct_class() {
        // The ~362 process-only lands a geometry-only basis would wrongly merge.
        let report = run(vec![
            (
                "a".into(),
                padstack(
                    "00000000-0000-0000-0000-00000000000a",
                    "x pad 1 (0)",
                    "inherit",
                ),
            ),
            (
                "b".into(),
                padstack(
                    "00000000-0000-0000-0000-00000000000b",
                    "y pad 1 (0)",
                    "open",
                ),
            ),
        ]);
        assert_eq!(report["content_classes"], json!(2));
    }

    #[test]
    fn survivor_is_the_content_identity_not_a_member_uuid() {
        let report = run(vec![(
            "member-uuid".into(),
            padstack("11111111-1111-1111-1111-111111111111", "n", "inherit"),
        )]);
        let survivor = report["largest_classes"][0]["survivor_uuid"]
            .as_str()
            .unwrap();
        let address = report["largest_classes"][0]["content_address"]
            .as_str()
            .unwrap();
        assert_eq!(survivor, content_uuid(address).to_string());
        assert_ne!(survivor, "11111111-1111-1111-1111-111111111111");
    }

    #[test]
    fn redundancy_ppm_matches_the_collapse() {
        // 4 heads, 2 classes -> 50% redundant.
        let report = run(vec![
            (
                "a".into(),
                padstack("00000000-0000-0000-0000-00000000000a", "a", "inherit"),
            ),
            (
                "b".into(),
                padstack("00000000-0000-0000-0000-00000000000b", "b", "inherit"),
            ),
            (
                "c".into(),
                padstack("00000000-0000-0000-0000-00000000000c", "c", "open"),
            ),
            (
                "d".into(),
                padstack("00000000-0000-0000-0000-00000000000d", "d", "open"),
            ),
        ]);
        assert_eq!(report["redundancy_ppm"], json!(500_000));
    }
}
