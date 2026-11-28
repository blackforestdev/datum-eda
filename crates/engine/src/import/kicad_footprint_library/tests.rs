use super::*;
use crate::pool::{PadstackAperture, PadstackMaskPolicy};

const RESISTOR: &str =
    "/usr/share/kicad/footprints/Resistor_SMD.pretty/R_0603_1608Metric.kicad_mod";

#[test]
#[ignore = "installed KiCad library and independently measured Gerber corners"]
fn real_minimelf_preserves_fractional_source_ratio_and_physical_corner() {
    let path = Path::new("/usr/share/kicad/footprints/Diode_SMD.pretty/D_MiniMELF.kicad_mod");
    let footprint = convert(path).unwrap();
    assert_eq!(footprint.padstacks.len(), 2);
    for stack in &footprint.padstacks {
        let Some(PadstackAperture::SourceRoundRect {
            width_nm,
            height_nm,
            corner,
        }) = &stack.aperture
        else {
            panic!("MiniMELF must retain its source corner")
        };
        assert_eq!((*width_nm, *height_nm), (1_300_000, 1_700_000));
        assert_eq!(corner.ratio_decimal, "0.1923076923");
        assert_eq!(corner.copper_radius_nm, 250_000);
        let encoded = serde_json::to_vec(&stack.aperture).unwrap();
        assert_eq!(stack.aperture, serde_json::from_slice(&encoded).unwrap());
    }
}

#[test]
#[ignore = "real installed KiCad footprint source; run explicitly for source proof"]
fn real_resistor_preserves_rounded_copper_and_exact_courtyard() {
    let converted = convert(Path::new(RESISTOR)).unwrap();
    assert_eq!(converted.footprint.name, "R_0603_1608Metric");
    assert_eq!(converted.footprint.pads.len(), 2);
    for stack in &converted.padstacks {
        assert_eq!(
            stack.aperture,
            Some(PadstackAperture::RoundRect {
                width_nm: 800_000,
                height_nm: 950_000,
                rratio_ppm: 250_000,
                chamfer: Default::default(),
            })
        );
        assert_eq!(stack.mask_policy, PadstackMaskPolicy::Inherit);
    }
    let [boundary] = converted
        .footprint
        .fabrication
        .courtyard
        .courtyard_boundaries
        .as_slice()
    else {
        panic!("expected the original front courtyard");
    };
    assert_eq!(boundary.face, crate::pool::FootprintFace::Front);
    assert!(boundary.holes.is_empty());
    let [stroke] = boundary.outer.as_slice() else {
        panic!("expected one rectangular courtyard stroke");
    };
    assert_eq!(stroke.width_nm, 50_000);
    assert_eq!(
        stroke.curve,
        crate::pool::FootprintCurve::Rectangle {
            from: crate::ir::geometry::Point::new(-1_480_000, -730_000),
            to: crate::ir::geometry::Point::new(1_480_000, 730_000),
        }
    );
    assert!(!converted.footprint.fab.is_empty());
    assert!(converted.footprint.ipc_basis.is_none());
    assert!(converted.warnings.iter().any(|w| w.contains("not loaded")));
    assert_eq!(
        convert(Path::new(RESISTOR)).unwrap().footprint,
        converted.footprint
    );
}

#[test]
fn mounting_footprint_keeps_the_bore_without_electrical_pads() {
    let source = r#"(footprint "Mount" (layer "F.Cu")
        (pad "" np_thru_hole circle (at 1 2) (size 3 3) (drill 3) (layers "*.Cu" "*.Mask")))"#;
    let part = convert_retained(
        Path::new("MountingHole.pretty/Mount.kicad_mod"),
        source.into(),
    )
    .unwrap();
    assert!(part.package.terminals.is_empty());
    assert!(part.footprint.pads.is_empty());
    assert_eq!(part.footprint.mounting_holes.len(), 1);
    assert_eq!(part.footprint.mounting_holes[0].diameter_nm, 3_000_000);
}

#[test]
fn unsupported_physical_features_refuse_instead_of_silent_replacement() {
    let root =
        std::env::temp_dir().join(format!("datum-footprint-refusal-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("unsafe.kicad_mod");
    for feature in [
        r#"(pad "1" smd custom (at 0 0) (size 1 1) (layers "F.Cu" "F.Mask"))"#,
        r#"(pad "1" smd rect (at 0 0 45) (size 1 2) (layers "F.Cu" "F.Mask"))"#,
        r#"(pad "" np_thru_hole circle (at 0 0) (size 3 3) (drill 2) (layers "*.Cu" "*.Mask"))"#,
        r#"(zone (net 0))"#,
    ] {
        std::fs::write(
            &path,
            format!("(footprint \"Unsafe\" (layer \"F.Cu\") {feature})"),
        )
        .unwrap();
        assert!(convert(&path).is_err(), "feature {feature} must refuse");
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn identical_lands_share_one_padstack_while_pad_uses_stay_distinct() {
    let root = std::env::temp_dir().join(format!(
        "datum-footprint-identities-{}",
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("repeated.kicad_mod");

    // Two physically identical lands differing ONLY in position (a pad-use
    // property, not a padstack property). Under content-addressed identity
    // (PM068) they collapse to one shared padstack — the redundancy the DBV2
    // migration removes — while the two pad USES keep distinct provenance
    // identities.
    std::fs::write(
        &path,
        r#"(footprint "Repeated" (layer "F.Cu")
      (pad "1" smd rect (at -1 0) (size 1 1) (layers "F.Cu"))
      (pad "1" smd rect (at 1 0) (size 1 1) (layers "F.Cu")))"#,
    )
    .unwrap();
    let converted = convert(&path).unwrap();
    assert_eq!(converted.footprint.pads.len(), 2);
    let pad_use_ids: std::collections::BTreeSet<_> =
        converted.footprint.pads.keys().copied().collect();
    assert_eq!(
        pad_use_ids.len(),
        2,
        "pad uses keep distinct provenance identities"
    );
    let padstack_ids: std::collections::BTreeSet<_> =
        converted.padstacks.iter().map(|s| s.uuid).collect();
    assert_eq!(
        padstack_ids.len(),
        1,
        "physically identical lands collapse to one content-addressed padstack"
    );
    assert_eq!(converted.package.terminals.len(), 1);

    // Over-merge guard: physically DIFFERENT lands must keep DISTINCT padstack
    // identities (content-addressing never fuses functionally-different lands).
    std::fs::write(
        &path,
        r#"(footprint "Differing" (layer "F.Cu")
      (pad "1" smd rect (at -1 0) (size 1 1) (layers "F.Cu"))
      (pad "2" smd rect (at 1 0) (size 2 1) (layers "F.Cu")))"#,
    )
    .unwrap();
    let converted = convert(&path).unwrap();
    let padstack_ids: std::collections::BTreeSet<_> =
        converted.padstacks.iter().map(|s| s.uuid).collect();
    assert_eq!(
        padstack_ids.len(),
        2,
        "physically distinct lands keep distinct padstack identities"
    );

    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn footprint_process_overrides_preserve_zero_and_independent_inheritance() {
    use crate::pool::PadstackPastePolicy as P;
    let root =
        std::env::temp_dir().join(format!("datum-footprint-process-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("process.kicad_mod");
    let source = |version: &str, global: &str, local: &str| {
        std::fs::write(
            &path,
            format!(
                r#"(footprint "Process" {version} (layer "F.Cu") {global}
          (pad "1" smd rect (at 0 0) (size 1 1) (layers "F.Cu" "F.Mask" "F.Paste") {local}))"#
            ),
        )
        .unwrap();
        convert(&path)
    };
    let version = "(version 20241229)";
    let absent = source(version, "", "").unwrap();
    assert_eq!(absent.padstacks[0].mask_policy, PadstackMaskPolicy::Inherit);
    assert_eq!(absent.padstacks[0].paste_policy, P::Inherit);
    let zero = source(
        version,
        "",
        "(solder_mask_margin 0) (solder_paste_margin 0) (solder_paste_margin_ratio 0)",
    )
    .unwrap();
    assert_eq!(
        zero.padstacks[0].mask_policy,
        PadstackMaskPolicy::ExpansionNm(0)
    );
    assert_eq!(zero.padstacks[0].paste_policy, P::ExpansionNm(0));
    let inherited = source(
        version,
        "(solder_mask_margin 0.2) (solder_paste_margin 0.1) (solder_paste_ratio 0)",
        "(solder_mask_margin 0)",
    )
    .unwrap();
    assert_eq!(
        inherited.padstacks[0].mask_policy,
        PadstackMaskPolicy::ExpansionNm(0)
    );
    assert_eq!(inherited.padstacks[0].paste_policy, P::ExpansionNm(100_000));
    for (global, local, margin_nm, ratio_ppm) in [
        ("", "(solder_paste_margin 0)", Some(0), None),
        ("", "(solder_paste_margin_ratio 0)", None, Some(0)),
        ("(solder_paste_ratio 0)", "", None, Some(0)),
        ("(solder_paste_margin_ratio -0.05)", "", None, Some(-50_000)),
        (
            "(solder_paste_margin_ratio -0.05)",
            "(solder_paste_margin_ratio 0)",
            None,
            Some(0),
        ),
        ("(solder_paste_margin 0)", "", Some(0), None),
        (
            "(solder_paste_margin 0) (solder_paste_ratio 0.1)",
            "",
            Some(0),
            Some(100_000),
        ),
    ] {
        let converted = source(version, global, local).unwrap();
        assert_eq!(
            converted.padstacks[0].paste_policy,
            P::PerEdgeOverrides {
                margin_nm,
                ratio_ppm
            }
        );
    }
    assert!(
        source(
            version,
            "(solder_paste_ratio 0) (solder_paste_margin_ratio -0.05)",
            ""
        )
        .is_err()
    );
    for invalid in ["0.1mm", "1e-7", "0.2 0.3"] {
        assert!(
            source(
                version,
                "",
                &format!("(solder_paste_margin_ratio {invalid})")
            )
            .is_err()
        );
    }
    assert_eq!(
        source(version, "", "(solder_paste_margin_ratio -5e-2)")
            .unwrap()
            .padstacks[0]
            .paste_policy,
        P::PerEdgeOverrides {
            margin_nm: None,
            ratio_ppm: Some(-50_000)
        }
    );
    for legacy in ["", "(version 20221018)", "(version 20990101)"] {
        assert!(
            source(legacy, "", "(solder_mask_margin 0)").is_err(),
            "ambiguous source version {legacy}"
        );
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn footprint_text_rotation_preserves_normal_angles_and_refuses_narrowing_overflow() {
    let root = std::env::temp_dir().join(format!("datum-footprint-angle-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("angle.kicad_mod");
    let write = |angle: i64| {
        std::fs::write(
            &path,
            format!(
                r#"(footprint "Angle" (layer "F.Cu")
          (property "Reference" "REF**" (at 0 0 {angle}) (layer "F.SilkS"))
          (pad "1" smd circle (at 0 0) (size 1 1) (layers "F.Cu")))"#
            ),
        )
        .unwrap();
    };
    for angle in [-90, 0, 90, 180, 270] {
        write(angle);
        let native = convert(&path).unwrap();
        let rotations: Vec<_> = native
            .footprint
            .silkscreen
            .iter()
            .filter_map(|p| match p {
                crate::pool::Primitive::Text { rotation, .. } => Some(i64::from(*rotation)),
                _ => None,
            })
            .collect();
        assert_eq!(rotations, [angle]);
    }
    for angle in [
        i64::from(i32::MAX) + 1,
        4_294_967_296,
        i64::from(i32::MIN) - 1,
    ] {
        write(angle);
        assert!(
            convert(&path)
                .unwrap_err()
                .to_string()
                .contains("native angle range")
        );
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn explicit_retention_of_unused_through_layers_preserves_full_padstack() {
    let pad = |flag: &str| {
        let source = format!(
            r#"(footprint "Through" (pad "1" thru_hole circle (at 0 0) (size 2 2)
                (drill 1) (layers "*.Cu" "*.Mask") {flag}))"#
        );
        let node = sexpr::parse(&source).unwrap();
        pads::convert(&node, "through")
    };
    assert_eq!(pad("(remove_unused_layers no)").unwrap(), pad("").unwrap());
    for flag in ["yes", "", "no yes"] {
        assert!(pad(&format!("(remove_unused_layers {flag})")).is_err());
    }
}

#[test]
fn independent_stencil_windows_preserve_source_geometry_without_electrical_terminals() {
    let root = sexpr::parse(
        r#"(footprint "DFN" (layer "F.Cu")
        (pad "" smd rect (at -0.3875 -0.62 90) (size 0.6 1.05) (layers "F.Paste")
            (uuid "f950b55f-b5ee-447a-89da-a84a3333319b"))
        (pad "11" smd rect (at 0 0) (size 1.55 2.48) (layers "F.Cu" "F.Mask")))"#,
    )
    .unwrap();
    let pads::ConvertedPads {
        pads,
        padstacks: stacks,
        stencil_windows: windows,
        ..
    } = pads::convert(&root, "sample").unwrap();
    assert_eq!(pads.len(), 1);
    assert!(pads.contains_key(&identity("sample", "pad:1")));
    assert_eq!(stacks.len(), 1);
    assert_eq!(
        stacks[0].paste_policy,
        crate::pool::PadstackPastePolicy::None
    );
    assert_eq!(windows.len(), 1);
    let window = &windows[0];
    assert_eq!(
        window.uuid.to_string(),
        "f950b55f-b5ee-447a-89da-a84a3333319b"
    );
    assert_eq!(window.face, crate::pool::StencilFace::Front);
    assert_eq!(window.rotation, 90);
    assert_eq!(
        window.center,
        crate::ir::geometry::Point::new(-387500, -620000)
    );
    assert_eq!(
        window.aperture,
        crate::pool::PadstackAperture::Rect {
            width_nm: 600000,
            height_nm: 1050000
        }
    );
}

#[test]
fn authored_electrical_land_function_survives_native_serialization() {
    let convert = |role: &str| {
        let source = format!(
            r#"(footprint "BGA" (layer "F.Cu")
            (pad "A1" smd circle (at 0 0) (size 0.4 0.4)
                (layers "F.Cu" "F.Mask" "F.Paste") {role}))"#
        );
        pads::convert(&sexpr::parse(&source).unwrap(), "sample")
    };
    for (token, expected) in [("pad_prop_bga", "bga"), ("pad_prop_heatsink", "heatsink")] {
        let pads::ConvertedPads {
            pads,
            padstacks: stacks,
            ..
        } = convert(&format!("(property {token})")).unwrap();
        assert_eq!(pads.len(), 1);
        let payload = serde_json::to_value(&stacks[0]).unwrap();
        assert_eq!(payload["pad_function"], expected);
        let decoded: crate::pool::Padstack = serde_json::from_value(payload).unwrap();
        assert_eq!(decoded, stacks[0]);
    }
    let legacy = convert("").unwrap().padstacks;
    assert!(
        serde_json::to_value(&legacy[0])
            .unwrap()
            .get("pad_function")
            .is_none()
    );
    assert!(convert("(property unknown)").is_err());
    assert!(convert("(property pad_prop_bga)(property pad_prop_heatsink)").is_err());
    assert!(convert("(property pad_prop_fiducial_loc)").is_err());
}

#[test]
fn equal_diameter_plated_and_nonplated_bores_keep_distinct_identities_and_mask() {
    let root = sexpr::parse(r#"(footprint "Connector" (version 20241229)
      (pad "2" thru_hole circle (at 0 3.81) (size 2.9 2.9) (drill 1.2) (layers "*.Cu" "*.Mask"))
      (pad "" np_thru_hole circle (at 10.78 3.81) (size 1.2 1.2) (drill 1.2) (layers "*.Cu" "*.Mask"))
      (pad "" np_thru_hole circle (at 20 0) (size 1.152 1.152) (drill 1.152) (layers "F&B.Cu" "*.Mask") (solder_mask_margin 0.074)))"#).unwrap();
    let result = pads::convert(&root, "Connector").unwrap();
    assert_eq!(result.pads.len(), 1);
    assert_eq!(result.padstacks[0].plated, Some(true));
    assert_eq!(result.padstacks[0].drill_nm, Some(1_200_000));
    assert_eq!(result.mounting_holes.len(), 2);
    assert_eq!(result.mounting_holes[0].diameter_nm, 1_200_000);
    assert_eq!(result.mounting_holes[0].center.x, 10_780_000);
    assert!(result.mounting_holes[0].mask_diameter(None).is_err());
    assert_eq!(
        result.mounting_holes[1].mask_diameter(None).unwrap(),
        Some(1_300_000)
    );
    for hole in result.mounting_holes {
        assert!(!result.pads.contains_key(&hole.uuid));
    }
}

#[test]
fn zone_connections_inherit_from_footprint_and_override_per_land() {
    use crate::pool::PadZoneConnection as Z;
    let base = r#"(footprint "SOIC" (zone_connect 1)
      (pad "1" smd rect (at 0 0) (size 1 1) (layers "F.Cu"))
      (pad "EP" smd rect (at 2 0) (size 1 1) (layers "F.Cu") (zone_connect 2))
      (pad "3" smd rect (at 3 0) (size 1 1) (layers "F.Cu") (zone_connect 0)))"#;
    let pads = pads::convert(&sexpr::parse(base).unwrap(), "SOIC").unwrap();
    assert_eq!(
        pads.padstacks
            .iter()
            .map(|p| p.zone_connection)
            .collect::<Vec<_>>(),
        [Some(Z::Thermal), Some(Z::Solid), Some(Z::Isolated)]
    );
    for invalid in ["(zone_connect 9)", "(zone_connect 2)(zone_connect 1)"] {
        assert!(
            pads::convert(
                &sexpr::parse(&base.replace("(zone_connect 2)", invalid)).unwrap(),
                "bad"
            )
            .is_err()
        );
    }
}

#[test]
fn rear_surface_land_keeps_its_face_and_process_membership() {
    use crate::pool::PadstackPastePolicy;
    let source = r#"(footprint "Thermal" (version 20241229)
        (pad "EP" smd rect (at 0 0) (size 2 1)
            (layers "B.Mask" "B.Cu" "B.Paste") (solder_mask_margin 0.05)))"#;
    let convert = |s: &str| pads::convert(&sexpr::parse(s).unwrap(), "Thermal");
    let actual = convert(source).unwrap();
    assert_eq!(actual.pads.values().next().unwrap().layer, 31);
    assert_eq!(
        actual.padstacks[0].mask_policy,
        PadstackMaskPolicy::ExpansionNm(50_000)
    );
    assert_eq!(
        actual.padstacks[0].paste_policy,
        PadstackPastePolicy::Inherit
    );
    let covered = convert(&source.replace("\"B.Mask\"", "").replace("\"B.Paste\"", "")).unwrap();
    assert_eq!(covered.padstacks[0].mask_policy, PadstackMaskPolicy::Tented);
    assert_eq!(covered.padstacks[0].paste_policy, PadstackPastePolicy::None);
    assert!(convert(&source.replace("B.Mask", "F.Mask")).is_err());
}

#[test]
fn opposite_connector_contacts_preserve_source_face_mask_and_absent_paste() {
    let input = r#"(footprint "Edge" (layer "F.Cu")
        (pad "1" connect rect (at 1 2) (size 1 3) (layers "F.Cu" "F.Mask"))
        (pad "2" connect rect (at 1 2) (size 1 3) (layers "B.Cu" "B.Mask")))"#;
    let converted =
        convert_retained(Path::new("Edge.pretty/Edge.kicad_mod"), input.into()).unwrap();
    use crate::pool::{PadFunction, PadstackLayerSpan as Span, PadstackPastePolicy};
    assert_eq!(converted.padstacks.len(), 2);
    for (stack, face) in converted
        .padstacks
        .iter()
        .zip([Span::FrontSurface, Span::BackSurface])
    {
        assert_eq!(stack.pad_function, Some(PadFunction::ConnectorContact));
        assert_eq!(stack.layer_span, face);
        assert_eq!(stack.paste_policy, PadstackPastePolicy::None);
        assert_eq!(stack.mask_policy, PadstackMaskPolicy::Inherit);
        assert_eq!(stack.drill_nm, None);
    }
}

#[test]
fn through_pad_mask_and_paste_keep_independent_package_faces() {
    let input = r#"(footprint "PinInPaste" (layer "F.Cu")
        (pad "1" thru_hole rect (at 1 2) (size 2 3) (drill 1) (layers "*.Cu" "B.Mask" "F.Paste")))"#;
    let converted =
        convert_retained(Path::new("QA.pretty/PinInPaste.kicad_mod"), input.into()).unwrap();
    let stack = &converted.padstacks[0];
    use crate::pool::{FootprintFace as Face, PadstackPastePolicy, PadstackProcessFaces};
    assert_eq!(
        stack.process_faces,
        Some(PadstackProcessFaces {
            mask: Some(Face::Back),
            paste: Some(Face::Front)
        })
    );
    assert_eq!(stack.paste_policy, PadstackPastePolicy::Inherit);
    assert_eq!(stack.mask_policy, PadstackMaskPolicy::Inherit);
}

#[test]
fn copper_free_mask_and_paste_use_authored_opening_under_nonzero_margins() {
    let input = r#"(footprint "MaskPaste" (version 20241229)(layer "F.Cu")
        (solder_paste_ratio -0.08)(solder_mask_margin 0.13)
        (pad "1" smd circle (at 1 2) (size 1 1) (layers "F.Cu"))
        (pad "" smd rect (at 0 2) (size 0.71 0.28) (layers "F.Mask" "F.Paste")
             (solder_mask_margin 0.02)(solder_paste_margin -0.01))
        (pad "" smd rect (at 1 4) (size 4.31 8.26) (layers "B.Mask")))"#;
    let part = convert_retained(Path::new("QA.pretty/MaskPaste.kicad_mod"), input.into()).unwrap();
    assert_eq!(part.footprint.pads.len(), 1);
    assert_eq!(part.footprint.mask_openings.len(), 2);
    assert_eq!(
        part.footprint.stencil_windows,
        part.footprint.mask_openings[..1]
    );
    assert_eq!(
        part.footprint.mask_openings[0].aperture,
        PadstackAperture::Rect {
            width_nm: 710000,
            height_nm: 280000
        }
    );
    assert_eq!(
        part.footprint.mask_openings[1].face,
        crate::pool::FootprintFace::Back
    );
}

#[test]
fn nonplated_slot_keeps_cutter_path_and_mask_lands_are_independent() {
    use crate::board::{PlacedPackage, Stackup, StackupLayer, StackupLayerType};
    use crate::ir::geometry::Point;
    use crate::pool::PadstackAperture;
    let root=sexpr::parse(r#"(footprint "JST" (version 20241229) (layer "F.Cu")
        (pad "" np_thru_hole oval (at 6.25 6.5) (size 2.8 2) (drill oval 2.8 2) (layers "*.Cu" "*.Mask") (solder_mask_margin 0.075))
        (pad "1" thru_hole circle (at 0 0) (size 1.3 1.3) (drill 0.95) (layers "*.Cu" "*.Mask")))"#).unwrap();
    let data = pads::convert(&root, "jst").unwrap();
    assert_eq!(data.pads.len(), 1);
    let hole = &data.mounting_holes[0];
    let stackup = Stackup {
        layers: vec![
            StackupLayer::new(1, "F.Cu", StackupLayerType::Copper, 0),
            StackupLayer::new(31, "B.Cu", StackupLayerType::Copper, 0),
        ],
    };
    let package = PlacedPackage {
        uuid: uuid::Uuid::from_u128(1),
        package: uuid::Uuid::nil(),
        part: uuid::Uuid::nil(),
        reference: "J1".into(),
        value: String::new(),
        position: Point::new(20000000, 20000000),
        rotation: 0,
        layer: 1,
        locked: false,
    };
    let (a, b) = hole.placed_bore(&package, &stackup).unwrap();
    assert_eq!(
        (a, b),
        (
            Point::new(25850000, 26500000),
            Some(Point::new(26650000, 26500000))
        )
    );
    let nc = crate::export::render_excellon_hits([crate::export::DrillHit {
        id: hole.uuid,
        position: a,
        slot_end: b,
        diameter: hole.diameter_nm,
    }])
    .unwrap();
    assert!(nc.contains("T01C2.000000"));
    assert!(nc.contains("X25.850000Y26.500000G85X26.650000Y26.500000\nG05"));
    assert_eq!(
        hole.aperture(hole.mask_diameter(None).unwrap().unwrap())
            .unwrap(),
        PadstackAperture::RoundRect {
            width_nm: 2950000,
            height_nm: 2150000,
            rratio_ppm: 500000,
            chamfer: Default::default(),
        }
    );
}

#[test]
fn smd_offset_moves_only_the_land_and_keeps_the_routing_anchor() {
    use crate::ir::geometry::Point;
    for (angle, expected) in [
        (0, (0, 1250000)),
        (90, (1250000, 0)),
        (180, (0, -1250000)),
        (270, (-1250000, 0)),
    ] {
        let parse = |drill: &str| {
            sexpr::parse(&format!(
                r#"(footprint "Abracon" (layer "F.Cu")
           (pad "1" smd rect (at -2.9 -2.54 {angle}) (size 1.5 2.5)
               {drill} (layers "F.Cu" "F.Mask" "F.Paste")))"#
            ))
            .unwrap()
        };
        let result = pads::convert(&parse("(drill (offset 0 1.25))"), "A").unwrap();
        let pad = result.pads.values().next().unwrap();
        let stack = &result.padstacks[0];
        assert_eq!(
            pad.position,
            Point::new(-2900000 + expected.0, -2540000 + expected.1)
        );
        assert_eq!(
            stack.routing_anchor_offset_nm,
            Some(Point::new(-expected.0, -expected.1))
        );
        assert_eq!(stack.drill_nm, None);
        assert!(result.mounting_holes.is_empty());
        assert_eq!(stack.plated, Some(false));
        for invalid in [
            "(drill)",
            "(drill 0.5)",
            "(drill 0.5 (offset 0 1.25))",
            "(drill (offset 0 1.25) (offset 0 0))",
        ] {
            assert!(pads::convert(&parse(invalid), "A").is_err());
        }
    }
}

#[test]
#[ignore = "requires the installed KiCad original footprints"]
fn installed_surface_offsets_match_kicad_flashes_without_a_bore() {
    use crate::ir::geometry::Point;
    for (name, land, delta) in [
        (
            "Oscillator.pretty/Oscillator_SMD_Abracon_ABLNO.kicad_mod",
            (-4150000, -2540000),
            (1250000, 0),
        ),
        (
            "Package_DIP.pretty/Fairchild_LSOP-8.kicad_mod",
            (-4350000, -3544000),
            (0, -266000),
        ),
    ] {
        let result = convert(&Path::new("/usr/share/kicad/footprints").join(name)).unwrap();
        let pin = result
            .footprint
            .pads
            .values()
            .find(|p| p.name == "1")
            .unwrap();
        let stack = result
            .padstacks
            .iter()
            .find(|s| s.uuid == pin.padstack)
            .unwrap();
        assert_eq!(pin.position, Point::new(land.0, land.1));
        assert_eq!(
            stack.routing_anchor_offset_nm,
            Some(Point::new(delta.0, delta.1))
        );
        assert!(result.padstacks.iter().all(|s| s.drill_nm.is_none()));
    }
}

#[test]
#[ignore = "requires the installed OriginGPS footprint"]
fn installed_origin_gps_pour_cutout_honours_foreign_copper_clearance() {
    use crate::board::{Keepout, Zone, occupied_copper::polygon_contains_point};
    use crate::ir::geometry::{Point, Polygon};
    use crate::substrate::{ZoneFillCopperContext, ZoneFillState, compute_bounded_zone_fill};
    let source = std::fs::read_to_string(
        "/usr/share/kicad/footprints/RF_GPS.pretty/OriginGPS_ORG1510.kicad_mod",
    )
    .unwrap();
    let (areas, rules) =
        keepouts::convert(&sexpr::parse(&source).unwrap(), "RF_GPS:OriginGPS_ORG1510").unwrap();
    assert!(rules.is_empty());
    assert_eq!(areas.len(), 1);
    let area = &areas[0];
    assert_eq!(area.boundary.vertices.len(), 31);
    let mut context = ZoneFillCopperContext::default();
    context.add_footprint_pour_keepouts(vec![Keepout {
        uuid: area.uuid,
        layers: vec![1],
        kind: "copper".into(),
        polygon: area.boundary.clone(),
    }]);
    let net = uuid::Uuid::from_u128(9);
    let zone = Zone {
        uuid: uuid::Uuid::from_u128(10),
        net,
        polygon: Polygon::new(vec![
            Point::new(-3_000_000, -3_000_000),
            Point::new(3_000_000, -3_000_000),
            Point::new(3_000_000, 3_000_000),
            Point::new(-3_000_000, 3_000_000),
        ]),
        layer: 1,
        priority: 0,
        thermal_relief: false,
        thermal_gap: 0,
        thermal_spoke_width: 0,
    };
    let (state, islands, reason) = compute_bounded_zone_fill(&zone, &context);
    assert_eq!(state, ZoneFillState::Filled, "{reason}");
    assert_eq!(islands.len(), 2);
    for (point, filled) in [
        (Point::new(0, 700_000), false),
        (Point::new(850_000, 1_500_000), true),
    ] {
        assert_eq!(
            islands
                .iter()
                .any(|p| polygon_contains_point(p, point).unwrap()),
            filled
        );
    }
    context.net_clearance_nm.insert(net, 200_000);
    let pad = serde_json::from_value(serde_json::json!({
        "uuid":uuid::Uuid::from_u128(11),"package":uuid::Uuid::from_u128(12),"name":"1",
        "position":{"x":3_050_001,"y":0},"layer":1,"diameter":100_000
    }))
    .unwrap();
    context.pads.push(pad);
    let (state, islands, _) = compute_bounded_zone_fill(&zone, &context);
    assert_eq!(state, ZoneFillState::Unsupported);
    assert!(islands.is_empty());
    context.pads[0].position.x += 200_000;
    assert_eq!(
        compute_bounded_zone_fill(&zone, &context).0,
        ZoneFillState::Filled
    );
}

#[test]
#[ignore = "real installed KiCad footprint source; U2 A4 identity proof, run explicitly"]
fn real_resistor_padstack_identity_is_content_addressed_shared_and_deembedded() {
    use crate::substrate::padstack_content_address::{
        content_address, content_identity, content_uuid,
    };

    let converted = convert(Path::new(RESISTOR)).unwrap();

    // The two identical SMD lands collapse to ONE shared padstack identity — the
    // cross-footprint redundancy the DBV2 migration removes — and the composed
    // per-instance name is de-embedded (PM068 D2(b)).
    let ids: std::collections::BTreeSet<_> = converted.padstacks.iter().map(|s| s.uuid).collect();
    assert_eq!(converted.footprint.pads.len(), 2);
    assert_eq!(
        ids.len(),
        1,
        "identical lands must share exactly one padstack identity"
    );

    for stack in &converted.padstacks {
        assert!(
            stack.name.is_empty(),
            "the composed padstack name must be de-embedded (D2(b))"
        );

        // A4: the importer's minted identity equals the shared content-address
        // primitive, computed the import (struct -> Value) way.
        let value = serde_json::to_value(stack).unwrap();
        let (address, survivor) = content_identity(&value).unwrap();
        assert_eq!(
            stack.uuid, survivor,
            "the import mint must equal the shared content identity"
        );
        assert_eq!(content_uuid(&address), stack.uuid);

        // A4 across the two lanes: a stored payload the Coalesce remap reads
        // carries a schema_version sibling that this fresh mint's Value does not.
        // Both hash the SAME address because schema_version is excluded, so the
        // remap survivor and this re-import assign the identical identity.
        let mut stored = value.clone();
        stored["schema_version"] = serde_json::json!(1);
        assert_eq!(address, content_address(&stored).unwrap());
    }

    // Every pad use references the single shared padstack.
    let shared = *ids.iter().next().unwrap();
    for pad in converted.footprint.pads.values() {
        assert_eq!(
            pad.padstack, shared,
            "a pad use must reference the shared padstack"
        );
    }
}
