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
    let digests = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    summarize(digests.map(|row| {
        let (asset_uuid, payload_digest) = row?;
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
        let payload = verified_padstack_value(&bytes)?;
        Ok((asset_uuid, payload))
    }))
}

/// Address V1 operates on a JSON Value. A lossy projection would merge
/// distinct engineering numbers into one UUID, so check the retained tokens first.
pub(super) fn verified_padstack_value(bytes: &[u8]) -> Result<Value, EngineError> {
    let value = serde_json::from_slice(bytes)?;
    crate::library_assets::verify_native_snapshot(bytes, &value)?;
    Ok(value)
}

/// Stream indexed head identities. The caller reads payload bytes only when its
/// pass consumes them (footprint identity collection requires no payload).
pub(super) fn for_each_head(
    conn: &Connection,
    kind: &str,
    mut visit: impl FnMut(AssetRevisionRef, String) -> Result<(), EngineError>,
) -> Result<(), EngineError> {
    let mut stmt = conn.prepare(
        "SELECT h.asset_uuid,h.revision_digest,r.payload_digest FROM workspace_heads h
        JOIN assets a ON a.asset_uuid=h.asset_uuid
        JOIN revisions r ON r.asset_uuid=h.asset_uuid AND r.revision_digest=h.revision_digest
        WHERE a.kind=?1 ORDER BY h.asset_uuid",
    )?;
    let mut rows = stmt.query([kind])?;
    while let Some(row) = rows.next()? {
        let id: String = row.get(0)?;
        visit(
            AssetRevisionRef {
                asset_id: id.parse().map_err(|_| refusal("invalid head UUID"))?,
                revision_id: AssetDigest::parse(row.get(1)?)?,
            },
            row.get(2)?,
        )?;
    }
    Ok(())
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
