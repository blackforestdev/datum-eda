//! Read-only Coalesce PLAN: groups every head padstack by its content address
//! (`crate::substrate::padstack_content_address`) and reports the collapse the
//! Coalesce/Remap mutation will perform — the survivor-per-content-class count
//! (PM068 acceptance A1), how many heads still carry an embedded parent-footprint
//! name (the D2(b) drop surface), and the largest classes.
//!
//! Preview and apply classify their own head snapshot. Only apply decides which
//! provenance identities to retain and stages the resulting head changes.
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

pub(super) struct PadstackClass {
    address: String,
    pub(super) survivor: Uuid,
    has_embedded_name: bool,
}

impl PadstackClass {
    fn from_bytes(bytes: &[u8]) -> Result<Self, EngineError> {
        let value: Value = serde_json::from_slice(bytes)?;
        // Address V1 uses Value; a lossy numeric projection must never merge heads.
        crate::library_assets::verify_native_snapshot(bytes, &value)?;
        let (address, survivor) = content_identity(&value)?;
        let has_embedded_name = value
            .get("name")
            .and_then(Value::as_str)
            .is_some_and(|name| !name.is_empty());
        Ok(Self {
            address,
            survivor,
            has_embedded_name,
        })
    }
}

/// Read one policy-bounded payload at a time on the caller's own connection.
pub(super) fn for_each_padstack(
    conn: &Connection,
    limits: LibraryAssetLimits,
    mut visit: impl FnMut(AssetRevisionRef, String, PadstackClass) -> Result<(), EngineError>,
) -> Result<(), EngineError> {
    for_each_head(conn, "padstack", |head, digest| {
        let bytes = super::reader::read(
            conn,
            "content",
            &digest,
            limits.blob_bytes,
            &mut 0,
            limits.total_bytes,
        )?;
        visit(head, digest, PadstackClass::from_bytes(&bytes)?)
    })
}

#[derive(Default)]
struct Summary {
    classes: BTreeMap<String, ContentClass>,
    head_padstacks: u64,
    heads_with_name: u64,
}

impl Summary {
    fn add(&mut self, asset_uuid: String, class: PadstackClass) {
        let PadstackClass {
            address,
            survivor,
            has_embedded_name,
        } = class;
        self.head_padstacks += 1;
        if has_embedded_name {
            self.heads_with_name += 1;
        }
        let class = self.classes.entry(address).or_insert_with(|| ContentClass {
            survivor,
            members: 0,
            named_members: 0,
            sample_member: asset_uuid,
        });
        class.members += 1;
        if has_embedded_name {
            class.named_members += 1;
        }
    }

    fn report(self) -> Value {
        let Self {
            classes,
            head_padstacks,
            heads_with_name,
        } = self;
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
        json!({
            "outcome": "planned",
            "head_padstacks": head_padstacks,
            "content_classes": content_classes,
            "heads_with_embedded_name": heads_with_name,
            "redundancy_ppm": redundancy_ppm,
            "largest_classes": largest_classes,
        })
    }
}

/// Read every head padstack payload and report the planned collapse. Read-only.
pub(super) fn plan(conn: &Connection, limits: LibraryAssetLimits) -> Result<Value, EngineError> {
    let mut summary = Summary::default();
    for_each_padstack(conn, limits, |head, _, class| {
        summary.add(head.asset_id.to_string(), class);
        Ok(())
    })?;
    Ok(summary.report())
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
        let mut summary = Summary::default();
        for (id, value) in rows {
            summary.add(
                id,
                PadstackClass::from_bytes(&serde_json::to_vec(&value).unwrap()).unwrap(),
            );
        }
        summary.report()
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
