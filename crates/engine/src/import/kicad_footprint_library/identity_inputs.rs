//! Build-time converter source boundary. Pool/IR trees own serialized engineering
//! fields; copper geometry is limited to the predicates used in footprint validation.
pub const INPUTS: &[&str] = &[
    "src/import/kicad_footprint_library.rs",
    "src/import/kicad_footprint_library",
    "src/import/kicad_library.rs",
    "src/import/kicad_library/sexpr.rs",
    "src/import/ids_sidecar.rs",
    "src/pool",
    "src/ir",
    "src/text/geometry.rs",
    "src/board/mod.rs",
    "src/board/graphics.rs",
    "src/board/nominal_geometry.rs",
    "src/board/nominal_predicates.rs",
    "src/board/occupied_copper.rs",
    "src/board/occupied_copper",
    "src/board/quadratic3.rs",
    "src/board/radical_sign.rs",
    "src/substrate/zone_fill_source_keepout.rs",
    "src/substrate/padstack_content_address.rs",
    "src/substrate/mod.rs",
];
