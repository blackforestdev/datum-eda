use super::*;
use serde_json::json;

#[test]
fn preserved_roundrect_process_requires_explicit_ratio_and_keeps_radius() {
    let mut raw = preserved();
    raw["shape"] = json!("round_rect");
    raw["width"] = json!(800000);
    raw["height"] = json!(950000);
    raw["solder_mask_margin_nm"] = json!(0);
    raw["solder_paste_margin_nm"] = json!(0);
    raw["solder_paste_margin_ratio_ppm"] = json!(0);
    assert!(
        preserved_placed_process(&raw)
            .unwrap_err()
            .to_string()
            .contains("roundrect_rratio_ppm")
    );
    raw["roundrect_rratio_ppm"] = json!(200000);
    let result = preserved_placed_process(&raw).unwrap();
    let crate::pool::process::EffectiveProcessAperture::RoundRect { radius_nm, .. } =
        result.effective.paste
    else {
        panic!("rounded paste source must remain rounded")
    };
    assert_eq!(radius_nm.integer_nm().unwrap(), 160000);
    raw["solder_paste_margin_nm"] = json!(1);
    let result = preserved_placed_process(&raw).unwrap();
    let crate::pool::process::EffectiveProcessAperture::RoundRect {
        width_nm,
        height_nm,
        ..
    } = result.effective.paste
    else {
        panic!("expected rounded paste aperture");
    };
    assert_eq!(width_nm.integer_nm().unwrap(), 800002);
    assert_eq!(height_nm.integer_nm().unwrap(), 950002);
}

fn preserved() -> Value {
    json!({"uuid": Uuid::new_v4(), "package": Uuid::new_v4(), "name": "preserved",
        "net": null, "position": {"x": 7, "y": 11}, "layer": 30,
        "shape": "circle", "diameter": 101, "mask_layers": [2], "paste_layers": [3],
        "solder_mask_margin_nm": 10, "solder_paste_margin_nm": -2,
        "solder_paste_margin_ratio_ppm": 100000})
}

#[test]
fn manual_rounded_pad_exports_distinct_mask_and_stencil_gerber_apertures() {
    let mut raw = preserved();
    raw["shape"] = json!("round_rect");
    raw["width"] = json!(550800);
    raw["height"] = json!(1336200);
    raw["roundrect_rratio_ppm"] = json!(150000);
    raw["solder_mask_margin_nm"] = json!(50000);
    raw["solder_paste_margin_nm"] = json!(-50000);
    raw["solder_paste_margin_ratio_ppm"] = json!(0);
    let copper = serde_json::from_value(raw.clone()).unwrap();
    let geometry = preserved_placed_process(&raw).unwrap();
    for (layer, paste, definition) in [
        (
            2,
            false,
            "%ADD10DatumRoundRect,0.650800X1.436200X0.097620*%",
        ),
        (3, true, "%ADD10DatumRoundRect,0.450800X1.236200X0.067620*%"),
    ] {
        let pad = crate::export::process_pad_for_layer(&geometry, &copper, layer, paste)
            .unwrap()
            .unwrap();
        let render = if paste {
            crate::export::render_rs274x_paste_layer
        } else {
            crate::export::render_rs274x_soldermask_layer
        };
        let gerber = render(layer, &[pad]).unwrap();
        assert!(gerber.contains(crate::export::ROUNDRECT_MACRO));
        assert!(gerber.contains(definition));
        assert_eq!(gerber.matches("D03*").count(), 1);
    }
}

#[test]
fn process_preserved_requires_used_raw_inputs_but_empty_membership_suppresses() {
    let original = preserved();
    let resolved = preserved_placed_process(&original).unwrap();
    let crate::pool::process::EffectiveProcessAperture::Circle { diameter_nm } =
        resolved.effective.paste
    else {
        panic!()
    };
    assert_eq!(
        diameter_nm.a,
        crate::board::nominal_geometry::Rational::new(1071, 10).unwrap()
    );
    for field in [
        "shape",
        "diameter",
        "mask_layers",
        "paste_layers",
        "solder_mask_margin_nm",
        "solder_paste_margin_nm",
        "solder_paste_margin_ratio_ppm",
    ] {
        let mut missing = original.clone();
        missing.as_object_mut().unwrap().remove(field);
        let error = preserved_placed_process(&missing).unwrap_err().to_string();
        assert!(error.contains(field), "{field}: {error}");
    }
    let mut suppressed = original;
    suppressed["mask_layers"] = json!([]);
    suppressed["paste_layers"] = json!([]);
    for field in [
        "shape",
        "diameter",
        "solder_mask_margin_nm",
        "solder_paste_margin_nm",
        "solder_paste_margin_ratio_ppm",
    ] {
        suppressed.as_object_mut().unwrap().remove(field);
    }
    let resolved = preserved_placed_process(&suppressed).unwrap();
    assert_eq!(
        resolved.effective.mask,
        crate::pool::process::EffectiveProcessAperture::Suppressed
    );
    assert_eq!(
        resolved.effective.paste,
        crate::pool::process::EffectiveProcessAperture::Suppressed
    );
}

#[test]
fn source_offset_mask_renders_absolute_radius_on_the_selected_face() {
    let mut raw = preserved();
    raw["shape"] = json!("rect");
    raw["width"] = json!(1000000);
    raw["height"] = json!(500000);
    let copper = serde_json::from_value(raw.clone()).unwrap();
    let mut placed = preserved_placed_process(&raw).unwrap();
    placed.effective = crate::pool::process::resolve_padstack_process(
        &json!({"uuid":placed.pad_id,"name":"rect","mask_geometry":"offset_rectangle",
            "aperture":{"rect":{"width_nm":1000000,"height_nm":500000}},
            "mask_policy":{"expansion_nm":75000},"paste_policy":"aperture"}),
        &json!({}),
        None,
    )
    .unwrap();
    placed.rotation = 90;
    use crate::export::{ProcessFlashKind, offset_mask_flash_for_layer, render_mask_with_openings};
    assert!(
        offset_mask_flash_for_layer(&placed, &copper, 3)
            .unwrap()
            .is_none()
    );
    let flash = offset_mask_flash_for_layer(&placed, &copper, 2)
        .unwrap()
        .unwrap();
    assert_eq!(flash.kind, ProcessFlashKind::Pad);
    assert_eq!(flash.position, copper.position);
    let gerber = render_mask_with_openings(2, &[], &[flash]).unwrap();
    assert!(gerber.contains("DatumRoundRect,0.650000X1.150000X0.075000*%"));
    assert_eq!(gerber.matches("D03*").count(), 1);
    placed.rotation = 45;
    assert!(offset_mask_flash_for_layer(&placed, &copper, 2).is_err());
}
