#[path = "copper_tests.rs"]
mod copper_tests;

use super::*;
use crate::board::{BoardText, PadShape, PlacedPad, Track, Via, Zone};
use crate::ir::geometry::{Point, Polygon};

#[test]
fn render_rs274x_outline_closed_polygon() {
    let polygon = Polygon {
        vertices: vec![
            Point { x: 0, y: 0 },
            Point { x: 1_000_000, y: 0 },
            Point {
                x: 1_000_000,
                y: 500_000,
            },
        ],
        closed: true,
    };

    let gerber = render_rs274x_outline_default(&polygon).expect("outline should render");
    assert!(gerber.contains("%FSLAX46Y46*%"));
    assert!(gerber.contains("%MOMM*%"));
    assert!(gerber.contains("%ADD10C,0.100000*%"));
    assert!(gerber.contains("X0Y0D02*"));
    assert!(gerber.contains("X1000000Y0D01*"));
    assert!(gerber.contains("X1000000Y500000D01*"));
    assert!(gerber.contains("X0Y0D01*"));
    assert!(gerber.ends_with("M02*\n"));
}

#[test]
fn render_rs274x_outline_open_polygon_does_not_close() {
    let polygon = Polygon {
        vertices: vec![
            Point { x: 0, y: 0 },
            Point {
                x: 500_000,
                y: 500_000,
            },
        ],
        closed: false,
    };

    let gerber = render_rs274x_outline_default(&polygon).expect("outline should render");
    let occurrences = gerber.matches("X0Y0").count();
    assert_eq!(occurrences, 1);
}

#[test]
fn render_rs274x_outline_requires_two_vertices() {
    let polygon = Polygon {
        vertices: vec![Point { x: 0, y: 0 }],
        closed: true,
    };

    let err = render_rs274x_outline_default(&polygon).expect_err("outline should fail");
    assert!(matches!(err, ExportError::OutlineTooShort));
}

#[test]
fn render_rs274x_soldermask_layer_emits_pad_flashes() {
    let pads = vec![
        PlacedPad {
            layer_connection: Default::default(),
            uuid: uuid::Uuid::nil(),
            package: uuid::Uuid::from_u128(42),
            name: "1".to_string(),
            net: None,
            position: Point {
                x: 500_000,
                y: 250_000,
            },
            layer: 1,
            copper_layers: Vec::new(),
            shape: PadShape::Circle,
            diameter: 450_000,
            width: 0,
            height: 0,
            drill: 0,
            rotation: 0,
            mask_layers: Vec::new(),
            paste_layers: Vec::new(),
            solder_mask_margin_nm: 0,
            solder_paste_margin_nm: 0,
            solder_paste_margin_ratio_ppm: 0,
            roundrect_rratio_ppm: 250_000,
        },
        PlacedPad {
            layer_connection: Default::default(),
            uuid: uuid::Uuid::from_u128(1),
            package: uuid::Uuid::from_u128(42),
            name: "2".to_string(),
            net: None,
            position: Point {
                x: 900_000,
                y: 250_000,
            },
            layer: 1,
            copper_layers: Vec::new(),
            shape: PadShape::Rect,
            diameter: 0,
            width: 800_000,
            height: 400_000,
            drill: 0,
            rotation: 0,
            mask_layers: Vec::new(),
            paste_layers: Vec::new(),
            solder_mask_margin_nm: 0,
            solder_paste_margin_nm: 0,
            solder_paste_margin_ratio_ppm: 0,
            roundrect_rratio_ppm: 250_000,
        },
    ];

    let gerber = render_rs274x_soldermask_layer(2, &pads).expect("mask should render");
    assert!(gerber.contains("G04 datum-eda native soldermask layer 2*"));
    assert!(gerber.contains("%ADD10C,0.450000*%"));
    assert!(gerber.contains("%ADD11R,0.800000X0.400000*%"));
    assert!(gerber.contains("X500000Y250000D03*"));
    assert!(gerber.contains("X900000Y250000D03*"));
}

#[test]
fn render_rs274x_soldermask_layer_rejects_non_positive_rectangular_pad_width() {
    let pads = vec![PlacedPad {
        layer_connection: Default::default(),
        uuid: uuid::Uuid::nil(),
        package: uuid::Uuid::from_u128(42),
        name: "1".to_string(),
        net: None,
        position: Point { x: 0, y: 0 },
        layer: 1,
        copper_layers: Vec::new(),
        shape: PadShape::Rect,
        diameter: 0,
        width: 0,
        height: 400_000,
        drill: 0,
        rotation: 0,
        mask_layers: Vec::new(),
        paste_layers: Vec::new(),
        solder_mask_margin_nm: 0,
        solder_paste_margin_nm: 0,
        solder_paste_margin_ratio_ppm: 0,
        roundrect_rratio_ppm: 250_000,
    }];

    let err =
        render_rs274x_soldermask_layer(2, &pads).expect_err("mask rectangle width should fail");
    assert!(matches!(err, ExportError::InvalidPadWidth));
}

#[test]
fn render_rs274x_paste_layer_emits_pad_flashes() {
    let pads = vec![
        PlacedPad {
            layer_connection: Default::default(),
            uuid: uuid::Uuid::nil(),
            package: uuid::Uuid::from_u128(42),
            name: "1".to_string(),
            net: None,
            position: Point {
                x: 500_000,
                y: 250_000,
            },
            layer: 1,
            copper_layers: Vec::new(),
            shape: PadShape::Circle,
            diameter: 450_000,
            width: 0,
            height: 0,
            drill: 0,
            rotation: 0,
            mask_layers: Vec::new(),
            paste_layers: Vec::new(),
            solder_mask_margin_nm: 0,
            solder_paste_margin_nm: 0,
            solder_paste_margin_ratio_ppm: 0,
            roundrect_rratio_ppm: 250_000,
        },
        PlacedPad {
            layer_connection: Default::default(),
            uuid: uuid::Uuid::from_u128(1),
            package: uuid::Uuid::from_u128(42),
            name: "2".to_string(),
            net: None,
            position: Point {
                x: 900_000,
                y: 250_000,
            },
            layer: 1,
            copper_layers: Vec::new(),
            shape: PadShape::Rect,
            diameter: 0,
            width: 800_000,
            height: 400_000,
            drill: 0,
            rotation: 0,
            mask_layers: Vec::new(),
            paste_layers: Vec::new(),
            solder_mask_margin_nm: 0,
            solder_paste_margin_nm: 0,
            solder_paste_margin_ratio_ppm: 0,
            roundrect_rratio_ppm: 250_000,
        },
    ];

    let gerber = render_rs274x_paste_layer(3, &pads).expect("paste should render");
    assert!(gerber.contains("G04 datum-eda native paste layer 3*"));
    assert!(gerber.contains("%ADD10C,0.450000*%"));
    assert!(gerber.contains("%ADD11R,0.800000X0.400000*%"));
    assert!(gerber.contains("X500000Y250000D03*"));
    assert!(gerber.contains("X900000Y250000D03*"));
}

#[test]
fn legacy_flash_order_survives_exact_rounded_apertures() {
    let make = |shape: PadShape, width: i64, x: i64, rotation: i32| -> PlacedPad {
        serde_json::from_value(serde_json::json!({
            "uuid": uuid::Uuid::from_u128(x as u128), "package": uuid::Uuid::nil(),
            "name": "test", "position": {"x":x,"y":0}, "layer":1, "shape":shape,
            "width":width, "height":400_000, "rotation":rotation
        }))
        .unwrap()
    };
    let rect = make(PadShape::Rect, 2_000_000, 2, 0);
    let oval = make(PadShape::Oval, 1_000_000, 1, 90);
    let pads = [oval, rect];
    let legacy = super::render_legacy_process_layer(3, &pads, true).unwrap();
    assert!(legacy.contains("D11*\nX2Y0D03*\nD10*\nX1Y0D03*"));
    assert!(legacy.contains("%ADD10R,1.000000X0.400000*%"));
    let exact = render_rs274x_paste_layer(3, &pads).unwrap();
    assert!(exact.contains("O,0.400000X1.000000"));
    let angled = make(PadShape::RoundRect, 1_000_000, 3, 45);
    assert!(render_rs274x_paste_layer(3, &[angled]).is_err());
}

#[test]
fn render_rs274x_paste_layer_rejects_non_positive_rectangular_pad_width() {
    let pads = vec![PlacedPad {
        layer_connection: Default::default(),
        uuid: uuid::Uuid::nil(),
        package: uuid::Uuid::from_u128(42),
        name: "1".to_string(),
        net: None,
        position: Point { x: 0, y: 0 },
        layer: 1,
        copper_layers: Vec::new(),
        shape: PadShape::Rect,
        diameter: 0,
        width: 0,
        height: 400_000,
        drill: 0,
        rotation: 0,
        mask_layers: Vec::new(),
        paste_layers: Vec::new(),
        solder_mask_margin_nm: 0,
        solder_paste_margin_nm: 0,
        solder_paste_margin_ratio_ppm: 0,
        roundrect_rratio_ppm: 250_000,
    }];

    let err = render_rs274x_paste_layer(3, &pads).expect_err("paste rectangle width should fail");
    assert!(matches!(err, ExportError::InvalidPadWidth));
}

#[test]
fn render_rs274x_mechanical_layer_emits_closed_keepout_regions() {
    let polygons = vec![Polygon {
        vertices: vec![
            Point { x: 0, y: 0 },
            Point { x: 1_000_000, y: 0 },
            Point {
                x: 1_000_000,
                y: 500_000,
            },
        ],
        closed: true,
    }];

    let gerber =
        render_rs274x_mechanical_layer(41, &polygons, &[]).expect("mechanical should render");
    assert!(gerber.contains("G04 datum-eda native mechanical layer 41*"));
    assert!(gerber.contains("%ADD10C,0.100000*%"));
    assert!(gerber.contains("G36*"));
    assert!(gerber.contains("G37*"));
    assert!(gerber.contains("X0Y0D02*"));
    assert!(gerber.contains("X1000000Y0D01*"));
    assert!(gerber.contains("X1000000Y500000D01*"));
}

#[test]
fn render_rs274x_mechanical_layer_emits_component_strokes() {
    let strokes = vec![MechanicalStroke {
        from: Point {
            x: 100_000,
            y: 200_000,
        },
        to: Point {
            x: 900_000,
            y: 200_000,
        },
        width_nm: 150_000,
    }];

    let gerber =
        render_rs274x_mechanical_layer(41, &[], &strokes).expect("mechanical should render");
    assert!(gerber.contains("%ADD10C,0.100000*%"));
    assert!(gerber.contains("%ADD11C,0.150000*%"));
    assert!(gerber.contains("D11*"));
    assert!(gerber.contains("X100000Y200000D02*"));
    assert!(gerber.contains("X900000Y200000D01*"));
}

#[test]
fn render_rs274x_mechanical_layer_rejects_non_positive_stroke_width() {
    let strokes = vec![MechanicalStroke {
        from: Point { x: 0, y: 0 },
        to: Point { x: 1, y: 1 },
        width_nm: 0,
    }];

    let err = render_rs274x_mechanical_layer(41, &[], &strokes)
        .expect_err("mechanical stroke width should fail");
    assert!(matches!(err, ExportError::InvalidTrackWidth));
}

#[test]
fn render_rs274x_silkscreen_layer_emits_text_strokes() {
    let texts = vec![BoardText {
        uuid: uuid::Uuid::nil(),
        text: "TOP".to_string(),
        position: Point {
            x: 1_000_000,
            y: 2_000_000,
        },
        rotation: 0,
        layer: 3,
        render_intent: crate::text::TextRenderIntent::Manufacturing,
        family: crate::text::TextFamilyId::default(),
        family_source: crate::text::TextFamilySource::ImplicitDefault,
        style: crate::text::TextStyleId::default(),
        height_nm: 1_000_000,
        stroke_width_nm: 120_000,
        h_align: crate::text::TextHAlign::Left,
        v_align: crate::text::TextVAlign::Bottom,
        mirrored: false,
        keep_upright: false,
        line_spacing_ratio_ppm: 1_000_000,
        italic: false,
        bold: false,
        style_class: None,
    }];

    let gerber = render_rs274x_silkscreen_layer(3, &texts, &[]).expect("silkscreen should render");
    assert!(gerber.contains("G04 datum-eda native silkscreen layer 3*"));
    assert!(gerber.contains("%ADD10C,0.120000*%"));
    assert!(gerber.contains("D10*"));
    assert!(gerber.contains("D02*"));
    assert!(gerber.contains("D01*"));
}

#[test]
fn render_rs274x_silkscreen_layer_emits_component_strokes() {
    let strokes = vec![SilkscreenStroke {
        from: Point { x: 0, y: 0 },
        to: Point { x: 1_000_000, y: 0 },
        width_nm: 150_000,
    }];

    let gerber =
        render_rs274x_silkscreen_layer(3, &[], &strokes).expect("silkscreen should render");
    assert!(gerber.contains("G04 datum-eda native silkscreen layer 3*"));
    assert!(gerber.contains("%ADD10C,0.150000*%"));
    assert!(gerber.contains("X0Y0D02*"));
    assert!(gerber.contains("X1000000Y0D01*"));
}

#[test]
fn render_rs274x_silkscreen_layer_rejects_unsupported_character() {
    let texts = vec![BoardText {
        uuid: uuid::Uuid::nil(),
        text: "🦀".to_string(),
        position: Point { x: 0, y: 0 },
        rotation: 0,
        layer: 3,
        render_intent: crate::text::TextRenderIntent::Manufacturing,
        family: crate::text::TextFamilyId::default(),
        family_source: crate::text::TextFamilySource::ImplicitDefault,
        style: crate::text::TextStyleId::default(),
        height_nm: 1_000_000,
        stroke_width_nm: 120_000,
        h_align: crate::text::TextHAlign::Left,
        v_align: crate::text::TextVAlign::Bottom,
        mirrored: false,
        keep_upright: false,
        line_spacing_ratio_ppm: 1_000_000,
        italic: false,
        bold: false,
        style_class: None,
    }];

    let err = render_rs274x_silkscreen_layer(3, &texts, &[]).expect_err("unsupported character");
    assert!(matches!(
        err,
        ExportError::UnsupportedSilkscreenTextCharacter('🦀')
    ));
}

#[test]
fn render_excellon_drill_assigns_tools_by_drill() {
    let vias = vec![
        Via {
            uuid: uuid::Uuid::nil(),
            net: uuid::Uuid::nil(),
            position: Point {
                x: 1_000_000,
                y: 1_500_000,
            },
            drill: 300_000,
            diameter: 600_000,
            from_layer: 1,
            to_layer: 2,
        },
        Via {
            uuid: uuid::Uuid::from_u128(1),
            net: uuid::Uuid::nil(),
            position: Point {
                x: 2_000_000,
                y: 3_000_000,
            },
            drill: 350_000,
            diameter: 700_000,
            from_layer: 1,
            to_layer: 2,
        },
    ];

    let excellon = render_excellon_drill(&vias).expect("drill should render");
    assert!(excellon.contains("M48"));
    assert!(excellon.contains("METRIC,TZ"));
    assert!(excellon.contains("T01C0.300000"));
    assert!(excellon.contains("T02C0.350000"));
    assert!(excellon.contains("T01\nX1.000000Y1.500000"));
    assert!(excellon.contains("T02\nX2.000000Y3.000000"));
    assert!(excellon.ends_with("M30\n"));
}

#[test]
fn render_excellon_drill_rejects_non_positive_drill() {
    let vias = vec![Via {
        uuid: uuid::Uuid::nil(),
        net: uuid::Uuid::nil(),
        position: Point { x: 0, y: 0 },
        drill: 0,
        diameter: 600_000,
        from_layer: 1,
        to_layer: 2,
    }];

    let err = render_excellon_drill(&vias).expect_err("drill should fail");
    assert!(matches!(err, ExportError::InvalidViaDrill));
}

#[test]
fn process_stencil_window_follows_placement_and_declared_face_without_copper() {
    use crate::pool::process::{ProcessFace, ProcessSourceCapability};
    use crate::pool::{PadstackAperture, StencilFace, StencilWindow};
    let capability = ProcessSourceCapability {
        version: 1,
        front: ProcessFace {
            copper_layer: 30,
            mask_layer: Some(2),
            paste_layer: Some(4),
        },
        back: ProcessFace {
            copper_layer: 1,
            mask_layer: Some(8),
            paste_layer: Some(9),
        },
    };
    let window = StencilWindow {
        uuid: uuid::Uuid::from_u128(3),
        face: StencilFace::Front,
        center: Point::new(-387500, -620000),
        rotation: 0,
        aperture: PadstackAperture::Rect {
            width_nm: 600000,
            height_nm: 1050000,
        },
    };
    let mut placement = crate::board::PlacedPackage {
        uuid: uuid::Uuid::from_u128(2),
        part: uuid::Uuid::nil(),
        package: uuid::Uuid::nil(),
        reference: "U1".into(),
        value: String::new(),
        position: Point::new(4000000, 3000000),
        rotation: 90,
        layer: 30,
        locked: false,
    };
    for (copper, layer, other, y) in [(30, 4, 9, 2612500), (1, 9, 4, 3387500)] {
        placement.layer = copper;
        assert!(
            stencil_window_for_layer(&window, &placement, &capability, other)
                .unwrap()
                .is_none()
        );
        let flash = stencil_window_for_layer(&window, &placement, &capability, layer)
            .unwrap()
            .unwrap();
        assert_eq!(flash.source, window.uuid);
        assert_eq!(flash.position, Point::new(4620000, y));
        let gerber = render_paste_with_windows(layer, &[], &[flash]).unwrap();
        assert!(gerber.contains("%ADD10R,1.050000X0.600000*%"));
        assert!(gerber.contains(&format!("X4620000Y{y}D03*")));
    }
    let mut missing = capability;
    missing.back.paste_layer = None;
    assert!(stencil_window_for_layer(&window, &placement, &missing, 9).is_err());
}
