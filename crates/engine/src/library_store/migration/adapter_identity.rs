//! A resumed migration must not mix outputs from changed conversion/sealing code.
//! These are first-party adapters and the existing frozen footprint converter;
//! source files are hashed at compile time, never read from a deployed worktree.
pub(super) fn fingerprint() -> String {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    hash.update(b"datum-library-migration-adapters-v1\n");
    for source in [
        include_str!("inventory.rs"),
        include_str!("input.rs"),
        include_str!("job.rs"),
        include_str!("cutover.rs"),
        include_str!("history_job.rs"),
        include_str!("adapter_identity.rs"),
        include_str!("../migration.rs"),
        include_str!("manifest_measure.rs"),
        include_str!("history/measure.rs"),
        include_str!("history/measure/facts.rs"),
        include_str!("../closure.rs"),
        include_str!("../schema_v2.rs"),
        include_str!("../writer/projection.rs"),
        include_str!("../v2/context.rs"),
        include_str!("payload.rs"),
        include_str!("preflight.rs"),
        include_str!("ingest.rs"),
        include_str!("sealing.rs"),
        include_str!("history.rs"),
        include_str!("history/verify.rs"),
        include_str!("history/inventory.rs"),
        include_str!("../../import/library_bundle.rs"),
        include_str!("../../import/kicad_footprint_library.rs"),
        include_str!("../../import/kicad_footprint_library/convert.rs"),
        include_str!("../../import/kicad_footprint_library/text.rs"),
        include_str!("../../import/kicad_footprint_library/pads.rs"),
        include_str!("../../import/kicad_footprint_library/custom_pads.rs"),
        include_str!("../../pool/source_corner.rs"),
        include_str!("../../pool/polygon_land.rs"),
        include_str!("../../pool/slot_bore.rs"),
        include_str!("../../import/kicad_footprint_library/drawings.rs"),
        include_str!("../../import/kicad_footprint_library/curved_courtyard.rs"),
        include_str!("../../import/kicad_footprint_library/layer_outlines.rs"),
        include_str!("../../import/kicad_library/sexpr.rs"),
        include_str!("../../import/ids_sidecar.rs"),
        include_str!("../../pool/mod.rs"),
        include_str!("../../pool/pin.rs"),
        include_str!("../../pool/symbol.rs"),
        include_str!("../../pool/package.rs"),
        include_str!("../../pool/footprint.rs"),
        include_str!("../../pool/footprint_drawing.rs"),
        include_str!("../../pool/footprint_courtyard.rs"),
        include_str!("../../pool/footprint_artwork_limit.rs"),
        include_str!("../../board/nominal_geometry.rs"),
        include_str!("../../board/graphics.rs"),
        include_str!("../../ir/units.rs"),
        include_str!("../../ir/units/angle.rs"),
        include_str!("../../pool/mounting_hole.rs"),
        include_str!("../../pool/footprint_keepout.rs"),
        include_str!("../../substrate/zone_fill_source_keepout.rs"),
        include_str!("../../import/kicad_footprint_library/keepouts.rs"),
        include_str!("../../import/kicad_footprint_library/mounting_holes.rs"),
        include_str!("../../import/kicad_footprint_library/slots.rs"),
        include_str!("../../pool/padstack.rs"),
        include_str!("../../library_assets/records.rs"),
        include_str!("../../library_assets/codec.rs"),
        include_str!("../../library_assets/exact_json.rs"),
        include_str!("../../library_assets/provenance.rs"),
        include_str!("../../library_assets/projection.rs"),
        include_str!("../../library_assets/slots.rs"),
    ] {
        hash.update((source.len() as u64).to_be_bytes());
        hash.update(source.as_bytes());
    }
    format!("sha256:{:x}", hash.finalize())
}
