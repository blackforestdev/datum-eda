use super::*;
use serde_json::json;

#[test]
fn minimelf_uses_source_grid_only_for_its_explicit_corner() {
    let mut raw = json!({"uuid": Uuid::new_v4(), "name": "MiniMELF",
        "aperture": {"source_round_rect": {"width_nm": 1300000, "height_nm": 1700000,
            "corner": {"ratio_decimal": "0.1923076923", "copper_radius_nm": 250000}}},
        "mask_policy": {"expansion_nm":50000},
        "paste_policy":{"per_edge_overrides":{"margin_nm":0,"ratio_ppm":-50000}}});
    let process = resolve_padstack_process(&raw, &json!({}), None).unwrap();
    for (geometry, width, radius) in [
        (&process.mask, 1400000, 269231),
        (&process.paste, 1170000, 225000),
    ] {
        let EffectiveProcessAperture::RoundRect {
            width_nm,
            radius_nm,
            ..
        } = geometry
        else {
            panic!("expected a rounded process opening")
        };
        assert_eq!(width_nm.integer_nm(), Ok(width));
        assert_eq!(radius_nm.integer_nm(), Ok(radius));
    }
    // A fractional long axis cannot produce a source-grid opening even if the
    // short axis and its calculated corner are both integral.
    let mut fractional = raw.clone();
    fractional["aperture"]["source_round_rect"]["height_nm"] = json!(1_700_001);
    fractional["paste_policy"] = json!("inherit");
    let mut inherited = basis();
    inherited["process_basis"]["basis"]["paste"] = json!("aperture");
    inherited["process_basis"]["basis"]["paste_ratio_ppm"] = json!(-100000);
    assert!(resolve_padstack_process(&fractional, &inherited, None).is_err());
    raw["aperture"]["source_round_rect"]["corner"]["copper_radius_nm"] = json!(249999);
    assert!(resolve_padstack_process(&raw, &json!({}), None).is_err());
}

#[test]
fn roundrect_process_preserves_corner_ratio_as_opening_dimensions_change() {
    let mut raw = json!({"uuid": Uuid::new_v4(), "name": "rounded",
        "aperture": {"round_rect": {"width_nm": 801, "height_nm": 950,
            "rratio_ppm": 250000}}, "mask_policy": "exposed", "paste_policy": "aperture"});
    let result = resolve_padstack_process(&raw, &json!({}), None).unwrap();
    let EffectiveProcessAperture::RoundRect {
        width_nm,
        height_nm,
        radius_nm,
    } = &result.mask
    else {
        panic!("rounded source must remain rounded")
    };
    assert_eq!(width_nm.integer_nm().unwrap(), 801);
    assert_eq!(height_nm.integer_nm().unwrap(), 950);
    assert_eq!(
        *radius_nm,
        Quadratic3::rational(Rational::new(801, 4).unwrap())
    );
    assert_eq!(
        serde_json::from_value::<EffectivePadstackProcess>(serde_json::to_value(&result).unwrap())
            .unwrap(),
        result
    );
    for margin in [-1, 1] {
        raw["mask_policy"] = json!({"expansion_nm": margin});
        let result = resolve_padstack_process(&raw, &json!({}), None).unwrap();
        let EffectiveProcessAperture::RoundRect { radius_nm, .. } = result.mask else {
            panic!("expected rounded mask");
        };
        assert_eq!(
            radius_nm,
            Quadratic3::rational(Rational::new(i128::from(801 + 2 * margin), 4).unwrap())
        );
    }
    raw["paste_policy"] = json!("aperture");
    raw["aperture"]["round_rect"]["rratio_ppm"] = json!(500001);
    assert!(
        resolve_padstack_process(&raw, &json!({}), None)
            .unwrap_err()
            .to_string()
            .contains("roundrect ratio")
    );
}

#[test]
fn offset_rectangle_mask_matches_source_and_preserves_native_rectangle() {
    let mut raw = json!({"uuid":Uuid::new_v4(),"name":"source rect",
        "aperture":{"rect":{"width_nm":1000000,"height_nm":500000}},
        "mask_geometry":"offset_rectangle","mask_policy":"inherit","paste_policy":"aperture"});
    let mut selected = basis();
    selected["process_basis"]["basis"]["mask"] = json!({"expansion_nm":75000});
    for (policy, margin) in [
        (json!("inherit"), 75000),
        (json!({"expansion_nm":100000}), 100000),
        (json!({"expansion_nm":-50000}), -50000),
        (json!("exposed"), 0),
    ] {
        raw["mask_policy"] = policy;
        let result = resolve_padstack_process(&raw, &selected, None).unwrap();
        let dimension = |nm: i64| Quadratic3::rational(Rational::integer(i128::from(nm)));
        let width_nm = dimension(1000000 + 2 * margin);
        let height_nm = dimension(500000 + 2 * margin);
        let expected = if margin > 0 {
            EffectiveProcessAperture::RoundRect {
                width_nm,
                height_nm,
                radius_nm: dimension(margin),
            }
        } else {
            EffectiveProcessAperture::Rect {
                width_nm,
                height_nm,
            }
        };
        assert_eq!(result.mask, expected);
        assert_eq!(
            result.paste,
            EffectiveProcessAperture::Rect {
                width_nm: dimension(1000000),
                height_nm: dimension(500000)
            }
        );
    }
    raw["mask_policy"] = json!("inherit");
    raw.as_object_mut().unwrap().remove("mask_geometry");
    assert!(matches!(
        resolve_padstack_process(&raw, &selected, None)
            .unwrap()
            .mask,
        EffectiveProcessAperture::Rect { .. }
    ));
}

fn pad(mask: Option<Value>, paste: Option<Value>, diameter: i64) -> Value {
    let mut value = json!({"uuid": Uuid::new_v4(), "name": "process pad",
        "aperture": {"circle": {"diameter_nm": diameter}}});
    if let Some(mask) = mask {
        value["mask_policy"] = mask;
    }
    if let Some(paste) = paste {
        value["paste_policy"] = paste;
    }
    value
}

#[test]
fn manual_mask_and_paste_margins_match_source_gerber_bounds_and_corner_radii() {
    // DOA2526 S-MINI_TOS pad 1, checked against KiCad 9.0.8 Gerbers.
    let raw = json!({"uuid":Uuid::new_v4(),"name":"1",
        "aperture":{"round_rect":{"width_nm":550800,"height_nm":1336200,"rratio_ppm":150000}},
        "mask_policy":{"expansion_nm":50000},
        "paste_policy":{"per_edge_overrides":{"margin_nm":-50000,"ratio_ppm":null}}});
    assert!(resolve_padstack_process(&raw, &json!({}), None).is_err());
    let mut profile = basis();
    profile["process_basis"]["basis"]["paste_ratio_ppm"] = json!(0);
    let result = resolve_padstack_process(&raw, &profile, None).unwrap();
    for (opening, expected) in [
        (result.mask, [650800, 1436200, 97620]),
        (result.paste, [450800, 1236200, 67620]),
    ] {
        let EffectiveProcessAperture::RoundRect {
            width_nm,
            height_nm,
            radius_nm,
        } = opening
        else {
            panic!("expected rounded opening");
        };
        assert_eq!(
            [width_nm, height_nm, radius_nm].map(|v| v.integer_nm().unwrap()),
            expected
        );
    }
}

#[test]
fn authored_per_edge_paste_ratio_rounds_the_source_clearance_on_each_axis() {
    let mut raw = json!({"uuid":Uuid::new_v4(),"name":"1",
        "aperture":{"rect":{"width_nm":1000005,"height_nm":500005}},
        "mask_policy":"tented","paste_policy":{"per_edge_overrides":{"margin_nm":-10000,"ratio_ppm":-100000}}});
    let result = resolve_padstack_process(&raw, &json!({}), None).unwrap();
    let EffectiveProcessAperture::Rect {
        width_nm,
        height_nm,
    } = result.paste
    else {
        panic!("expected stencil rectangle");
    };
    assert_eq!(width_nm.integer_nm().unwrap(), 780003);
    assert_eq!(height_nm.integer_nm().unwrap(), 380003);

    // KiCad clips both axes at half-size here. Preserve the preimage and
    // refuse the effective aperture rather than emitting different geometry.
    for ratio in [-500_000, -600_000] {
        raw["paste_policy"] = json!({"per_edge_overrides":{"margin_nm":0,"ratio_ppm":ratio}});
        assert!(
            resolve_padstack_process(&raw, &json!({}), None)
                .unwrap_err()
                .to_string()
                .contains("collapsed aperture")
        );
    }
}

fn basis() -> Value {
    json!({"process_basis": {"kind": "inline", "basis": {
        "mask": {"expansion_nm": 10}, "paste": {"expansion_nm": -2},
        "paste_ratio_ppm": 100000, "declared_basis": "authored",
        "provenance": {"actor": "designer", "reason": "declared process"}
    }}})
}

#[test]
fn process_explicit_policies_keep_selected_profile_identity_revision_and_hash_binding() {
    let id = Uuid::new_v4();
    let profile = ProcessProfile {
        uuid: id,
        name: "Authored".into(),
        basis: serde_json::from_value(basis()["process_basis"]["basis"].clone()).unwrap(),
    };
    let selector = json!({"process_basis": {"kind": "project_profile", "profile_id": id,
        "expected_object_revision": 7, "expected_value_hash": "current-hash"}});
    let raw = pad(Some(json!("exposed")), Some(json!("aperture")), 101);
    let pin = |revision, hash| PinnedProcessProfile {
        profile: &profile,
        object_revision: revision,
        value_hash: hash,
    };
    let result = resolve_padstack_process(&raw, &selector, Some(pin(7, "current-hash"))).unwrap();
    assert!(result.resolved_basis.is_none());
    assert_eq!(
        result.paste,
        EffectiveProcessAperture::Circle {
            diameter_nm: Quadratic3::rational(Rational::integer(101))
        }
    );
    for selected in [Some(pin(8, "current-hash")), Some(pin(7, "old-hash")), None] {
        assert!(resolve_padstack_process(&raw, &selector, selected).is_err());
    }
    let other = ProcessProfile {
        uuid: Uuid::new_v4(),
        ..profile.clone()
    };
    assert!(
        resolve_padstack_process(
            &raw,
            &selector,
            Some(PinnedProcessProfile {
                profile: &other,
                object_revision: 7,
                value_hash: "current-hash"
            })
        )
        .is_err()
    );
    assert!(resolve_padstack_process(&raw, &json!({}), None).is_ok());
}

#[test]
fn process_exact_ratio_presence_override_and_suppression() {
    let absent = resolve_padstack_process(&pad(None, None, 101), &basis(), None).unwrap();
    let EffectiveProcessAperture::Circle { diameter_nm } = absent.paste else {
        panic!()
    };
    assert_eq!(diameter_nm.a, Rational::new(1071, 10).unwrap());
    assert!(diameter_nm.integer_nm().is_err());
    assert!(absent.raw_mask_policy.is_none());
    let explicit = resolve_padstack_process(
        &pad(Some(json!("inherit")), Some(json!("aperture")), 101),
        &basis(),
        None,
    )
    .unwrap();
    assert_eq!(explicit.raw_mask_policy, Some(json!("inherit")));
    let EffectiveProcessAperture::Circle { diameter_nm } = explicit.paste else {
        panic!()
    };
    assert_eq!(diameter_nm.integer_nm().unwrap(), 101);
    let suppressed = resolve_padstack_process(
        &pad(Some(json!("tented")), Some(json!("none")), 101),
        &json!({}),
        None,
    )
    .unwrap();
    assert_eq!(suppressed.mask, EffectiveProcessAperture::Suppressed);
    assert_eq!(suppressed.paste, EffectiveProcessAperture::Suppressed);
}

#[test]
fn process_no_metadata_fallback_collapse_or_overflow_repair() {
    assert!(
        resolve_padstack_process(
            &pad(None, None, 101),
            &json!({"process_aperture_policy": "ipc_derived"}),
            None
        )
        .is_err()
    );
    assert!(
        resolve_padstack_process(
            &pad(Some(json!({"expansion_nm": -51})), Some(json!("none")), 101),
            &json!({}),
            None
        )
        .is_err()
    );
    assert!(
        resolve_padstack_process(
            &pad(
                Some(json!({"expansion_nm": 1})),
                Some(json!("none")),
                i64::MAX
            ),
            &json!({}),
            None
        )
        .is_err()
    );
}

#[test]
fn process_faces_use_physical_sequence_and_distinct_single_copper_faces() {
    use crate::board::{Stackup, StackupLayer, StackupLayerType as T};
    let stackup = Stackup {
        layers: vec![
            StackupLayer::new(30, "front copper", T::Copper, 1),
            StackupLayer::new(2, "front mask", T::SolderMask, 1),
            StackupLayer::new(8, "back mask", T::SolderMask, 1),
        ],
    };
    let capability = ProcessSourceCapability {
        version: 1,
        front: ProcessFace {
            copper_layer: 30,
            mask_layer: Some(2),
            paste_layer: None,
        },
        back: ProcessFace {
            copper_layer: 30,
            mask_layer: Some(8),
            paste_layer: None,
        },
    };
    let process = resolve_padstack_process(
        &pad(Some(json!("exposed")), Some(json!("none")), 101),
        &json!({}),
        None,
    )
    .unwrap();
    let membership = capability.membership(&stackup, &[30], &process).unwrap();
    assert_eq!(membership.mask_layers, vec![2, 8]);
    assert!(membership.paste_layers.is_empty());
    use crate::pool::PadstackLayerSpan;
    let front = capability
        .membership_for_span(
            &stackup,
            &[30],
            &process,
            &PadstackLayerSpan::FrontSurface,
            None,
        )
        .unwrap();
    assert_eq!(front.mask_layers, vec![2]);
    assert!(
        capability
            .membership_for_span(
                &stackup,
                &[30],
                &process,
                &PadstackLayerSpan::BackSurface,
                None
            )
            .is_err()
    );
    let sides = crate::pool::PadstackProcessFaces {
        mask: Some(crate::pool::FootprintFace::Front),
        paste: None,
    };
    for (flipped, mask) in [(false, 2), (true, 8)] {
        let projected = capability
            .membership_for_span(
                &stackup,
                &[30],
                &process,
                &PadstackLayerSpan::Through,
                Some((sides, flipped)),
            )
            .unwrap();
        assert_eq!(projected.mask_layers, vec![mask]);
    }
    let mut ambiguous = capability;
    ambiguous.back.mask_layer = Some(2);
    assert!(ambiguous.validate(&stackup).is_err());
}
