//! Content-addressed padstack identity shared by the Coalesce remap (U1) and the
//! import mint (U2). ONE definition: equal engineering content yields one UUID,
//! so a remap survivor and a later re-import of the same geometry assign the
//! same identity with no coordination — which is what keeps the collapse from
//! silently returning on the next import.
//!
//! Full contract, field table and rationale:
//! `.datum/scratch/dat-dbv2-library-delivery-lyco/content-address-definition.md`
//! and `docs/decisions/PRODUCT_MECHANICS_068_SHARED_PADSTACK_IDENTITY.md` §1–§3.
use serde_json::Value;
use uuid::Uuid;

use crate::error::EngineError;
use crate::ir::serialization::to_json_deterministic;
use crate::substrate::library_asset_operations::refusal;
use crate::substrate::sha256_hex;

/// Address scheme tag. Baked into the UUIDv5 input (not just this file) so a
/// future scheme revision occupies a DISJOINT identity space and cannot collide
/// with a v1 identity even by accident. Any change to the excluded set or to
/// which keys are hashed is a new scheme (`address-v2`, …), never an in-place
/// edit of v1, because such a change re-mints every padstack identity globally.
const ADDRESS_SCHEME: &str = "address-v1";

/// The ONLY payload keys excluded from the address — identity, never engineering
/// content. The set is closed:
/// - `uuid`   — the identity being derived; including it is circular.
/// - `name`   — the composed per-instance string `"<footprint> pad <n> (<i>)"`;
///   dropped per PM068 §2, terminal identity lives on the pad use (§9.C C7).
/// - `schema_version` — serialization era, not content; a future payload-schema
///   bump must not re-mint every identity.
///
/// (A revision digest is a store column, never present in the payload, so it is
/// excluded by construction and not listed here.) Every OTHER key, at every
/// nesting level, known or not, is INSIDE the address — a difference in a
/// preserved opaque field is an engineering difference until a recorded scheme
/// revision says otherwise. That is what makes the error direction provably
/// under-merge only: over-merging two distinct payloads is foreclosed.
const EXCLUDED_TOP_LEVEL_KEYS: [&str; 3] = ["uuid", "name", "schema_version"];

/// Content address of a padstack payload: the raw payload JSON `Value` minus the
/// excluded identity keys, deterministically serialized (keys sorted at every
/// level), SHA-256 hex.
///
/// This is RAW-PAYLOAD, deliberately NOT a struct round-trip: `Padstack` carries
/// no `deny_unknown_fields`, so deserialize-then-reserialize would silently drop
/// any field the struct does not model — including nested ones — and two
/// padstacks differing only in such a preserved opaque field would then hash
/// identical and be merged. Hashing the whole `Value` keeps every key and
/// forecloses that over-merge.
pub(crate) fn content_address(payload: &Value) -> Result<String, EngineError> {
    let mut value = payload.clone();
    let object = value
        .as_object_mut()
        .ok_or_else(|| refusal("padstack payload is not a JSON object"))?;
    for key in EXCLUDED_TOP_LEVEL_KEYS {
        object.remove(key);
    }
    Ok(sha256_hex(to_json_deterministic(&value)?.as_bytes()))
}

/// Deterministic survivor/mint UUID for a content address. Both lanes assign this
/// exact identity for identical content with no coordination, so the remap
/// survivor and a later re-import of the same geometry are idempotent against
/// each other. Matches the documented namespace string
/// `datum:padstack-content:address-v1:{address}` exactly.
pub(crate) fn content_uuid(address: &str) -> Uuid {
    Uuid::new_v5(
        &Uuid::NAMESPACE_URL,
        format!("datum:padstack-content:{ADDRESS_SCHEME}:{address}").as_bytes(),
    )
}

/// Address and derived identity of a payload in one call.
pub(crate) fn content_identity(payload: &Value) -> Result<(String, Uuid), EngineError> {
    let address = content_address(payload)?;
    Ok((address.clone(), content_uuid(&address)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A real head padstack payload's shape, mirrored from an SMD land in the
    /// integrated store: `skip_serializing_if = Option::is_none` fields are
    /// OMITTED when unset (drill, mask_geometry, pad_function,
    /// routing_anchor_offset_nm, zone_connection here), while serde(default)
    /// fields are carried as explicit null (annular_ring_nm, antipad, drill_nm,
    /// thermal). `content_address` is shape-agnostic — it hashes whatever Value
    /// it is given — but the fixture tracks reality so a reader does not mistake
    /// it for the on-disk shape. (The distinct top-level key SET across all
    /// 282,596 heads is the union of present keys; no individual head carries
    /// the omitted ones as null.)
    fn base() -> Value {
        json!({
            "uuid": "00000000-0000-0000-0000-000000000001",
            "name": "R_0805_2012Metric pad 2 (1)",
            "schema_version": 1,
            "annular_ring_nm": Value::Null,
            "antipad": Value::Null,
            "aperture": {"round_rect": {"height_nm": 1_400_000, "rratio_ppm": 243_902, "width_nm": 1_025_000}},
            "drill_nm": Value::Null,
            "layer_span": "front_surface",
            "mask_policy": "inherit",
            "paste_policy": "inherit",
            "plated": false,
            "process_faces": {"mask": "front", "paste": "front"},
            "thermal": Value::Null
        })
    }

    #[test]
    fn identity_fields_never_affect_the_address() {
        let address = content_address(&base()).unwrap();
        let mut other = base();
        other["uuid"] = json!("ffffffff-ffff-ffff-ffff-ffffffffffff");
        other["name"] = json!("C_0402_1005Metric pad 1 (0)");
        other["schema_version"] = json!(9);
        assert_eq!(
            address,
            content_address(&other).unwrap(),
            "uuid/name/schema_version must be outside the address"
        );
        assert_eq!(content_uuid(&address), content_identity(&other).unwrap().1);
    }

    #[test]
    fn a_process_field_difference_changes_the_address() {
        // The ~362 process-only distinctions the geometry-only basis would lose.
        let address = content_address(&base()).unwrap();
        let mut other = base();
        other["mask_policy"] = json!("open");
        assert_ne!(address, content_address(&other).unwrap());
        let mut other = base();
        other["thermal"] = json!({"spoke_count": 4});
        assert_ne!(address, content_address(&other).unwrap());
    }

    #[test]
    fn a_geometry_difference_changes_the_address() {
        let address = content_address(&base()).unwrap();
        let mut other = base();
        other["aperture"]["round_rect"]["width_nm"] = json!(2_000_000);
        assert_ne!(address, content_address(&other).unwrap());
    }

    #[test]
    fn an_unknown_nested_key_is_inside_the_address() {
        // Preservation doctrine: an opaque extension value is engineering content
        // until a recorded scheme revision excludes it. Raw-payload hashing keeps
        // it; a struct round-trip would have dropped it and over-merged.
        let address = content_address(&base()).unwrap();
        let mut other = base();
        other["process_faces"]["vendor_extension"] = json!("opaque");
        assert_ne!(
            address,
            content_address(&other).unwrap(),
            "a nested unknown key must be hashed, not dropped"
        );
    }

    #[test]
    fn key_order_does_not_affect_the_address() {
        // Determinism comes from recursive key sorting, not input order.
        let ordered = content_address(&base()).unwrap();
        let reordered: Value = serde_json::from_str(
            r#"{"plated":false,"process_faces":{"paste":"front","mask":"front"},"name":"R_0805_2012Metric pad 2 (1)","aperture":{"round_rect":{"width_nm":1025000,"rratio_ppm":243902,"height_nm":1400000}},"schema_version":1,"uuid":"00000000-0000-0000-0000-000000000001","annular_ring_nm":null,"antipad":null,"drill_nm":null,"layer_span":"front_surface","mask_policy":"inherit","paste_policy":"inherit","thermal":null}"#,
        )
        .unwrap();
        assert_eq!(ordered, content_address(&reordered).unwrap());
    }

    #[test]
    fn survivor_uuid_is_deterministic_and_scheme_tagged() {
        let address = content_address(&base()).unwrap();
        assert_eq!(content_uuid(&address), content_uuid(&address));
        let expected = Uuid::new_v5(
            &Uuid::NAMESPACE_URL,
            format!("datum:padstack-content:address-v1:{address}").as_bytes(),
        );
        assert_eq!(content_uuid(&address), expected);
    }

    #[test]
    fn a_non_object_payload_is_refused() {
        assert!(content_address(&json!("not-an-object")).is_err());
        assert!(content_address(&json!(42)).is_err());
    }
}
