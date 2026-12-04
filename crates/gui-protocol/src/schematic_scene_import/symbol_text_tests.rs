use super::*;
use eda_engine::ir::geometry::Point;
use eda_engine::schematic::SymbolPin;
use serde_json::json;

fn resistor() -> PlacedSymbol {
    serde_json::from_value(json!({
        "uuid":Uuid::new_v4(), "reference":"R2", "value":"10k", "fields":[], "pins":[],
        "position":{"x":0,"y":0}, "rotation":0,"mirrored":false,
        "display_mode":"LibraryDefault","pin_overrides":[],"hidden_power_behavior":"SourceDefinedImplicit"
    })).unwrap()
}

#[test]
fn passive_field_ink_clears_body_and_pins_and_keeps_independent_identity() {
    let mut symbol = resistor();
    let render = |symbol: &PlacedSymbol| {
        let mut sink = SchematicTextSink::default();
        push_fields(
            &mut sink,
            &mut Vec::new(),
            symbol,
            BodyBounds {
                right: 1_000_000,
                top: -2_000_000,
                bottom: 2_000_000,
            },
        );
        sink.into_parts()
    };
    for vertical in [true, false] {
        symbol.field_presentation = Default::default();
        symbol.pins = [-3_000_000, 3_000_000]
            .map(|v| SymbolPin {
                uuid: Uuid::new_v4(),
                library_pin: None,
                number: "1".into(),
                name: String::new(),
                electrical_type: eda_engine::schematic::PinElectricalType::Passive,
                position: if vertical {
                    Point::new(0, v)
                } else {
                    Point::new(v, 0)
                },
            })
            .into();
        let (original, geometries, _) = render(&symbol);
        assert_eq!(original.len(), 2);
        for (i, field) in ["reference", "value"].into_iter().enumerate() {
            assert_eq!(
                original[i].schematic_symbol_text_field(),
                Some((symbol.uuid, field))
            );
            assert_eq!(original[i].height_nm, 1_270_000);
            let ink = crate::selection_geometry_catalog::layout_polygon(&geometries[i]).unwrap();
            for [x, y] in ink {
                if vertical {
                    assert!(x.numerator > 1_000_000 * x.denominator);
                } else if field == "reference" {
                    assert!(y.numerator < -2_000_000 * y.denominator);
                } else {
                    assert!(y.numerator > 2_000_000 * y.denominator);
                }
            }
        }
        symbol.field_presentation.reference.position = Some(Point::new(-8_000_000, 2_000_000));
        symbol.field_presentation.reference.height_nm = Some(2_500_000);
        let (changed, new_geo, _) = render(&symbol);
        assert_eq!(
            changed[0].position,
            PointNm {
                x: -8_000_000,
                y: 2_000_000
            }
        );
        assert_eq!(changed[0].height_nm, 2_500_000);
        assert_eq!(changed[0].text_uuid, original[0].text_uuid);
        assert_eq!(changed[1], original[1]);
        assert_eq!(new_geo[1], geometries[1]);
    }
}
#[test]
fn fit_includes_complete_moved_and_resized_field_ink_in_native_and_fallback_projection() {
    let mut symbol = resistor();
    symbol.field_presentation.value.position = Some(Point::new(90_000_000, 70_000_000));
    symbol.field_presentation.value.height_nm = Some(10_000_000);
    symbol.value = "long user value".into();
    let mut graphics = Vec::new();
    let mut points = Vec::new();
    let mut text = SchematicTextSink::default();
    super::super::symbols::push_symbol_graphics(&mut graphics, &mut points, &mut text, &symbol);
    let mut scene = ReviewWorkspaceState::unopened().scene;
    scene.bounds = schematic_bounds(&points);
    scene.board_graphics = graphics;
    text.append_to(&mut scene);
    let check = |scene: &BoardReviewSceneV1| {
        let field: Vec<_> = scene
            .board_texts
            .iter()
            .filter(|text| text.schematic_symbol_text_field() == Some((symbol.uuid, "value")))
            .collect();
        assert_eq!(field.len(), 1);
        let geometry = scene
            .board_text_geometries
            .iter()
            .find(|g| g.text_uuid == field[0].text_uuid)
            .unwrap();
        let ink = super::super::text_bounds::ink_bounds(geometry).unwrap();
        assert!(ink.max[0] > 100_000_000);
        assert!(i128::from(scene.bounds.max_x) >= ink.max[0]);
        assert!(i128::from(scene.bounds.max_y) >= ink.max[1]);
    };
    check(&scene);
    let mut body = ResolvedFields::default();
    let mut bounds = BodyBounds::at(point_nm(symbol.position));
    bounds.include_graphics(&scene.board_graphics, schematic_stroke::SYMBOL_OUTLINE_NM);
    body.add(&symbol, bounds);
    scene.bounds = SceneBounds {
        min_x: 0,
        min_y: 0,
        max_x: 0,
        max_y: 0,
    };
    body.install(&mut scene);
    check(&scene);
}

#[test]
fn native_fields_clear_the_resolved_pin_stub_and_clock_decoration() {
    use eda_engine::pool::Symbol;
    let mut source = resistor();
    let pin = Uuid::new_v4();
    source.pins.push(SymbolPin {
        uuid: Uuid::new_v4(),
        library_pin: Some(pin),
        number: "1".into(),
        name: String::new(),
        electrical_type: eda_engine::schematic::PinElectricalType::Passive,
        position: Point::new(0, 0),
    });
    let symbol: Symbol = serde_json::from_value(json!({
        "uuid":Uuid::new_v4(),"name":"clock", "unit":Uuid::new_v4(),
        "pin_anchors":[{"pin":pin,"position":{"x":0,"y":0},
          "style":{"orientation":"Down","length_nm":4_000_000,"decoration":"clock"}}]
    }))
    .unwrap();
    let mut scene = ReviewWorkspaceState::unopened().scene;
    let mut sink = SchematicTextSink::default();
    super::super::symbols::push_symbol_graphics(
        &mut scene.board_graphics,
        &mut Vec::new(),
        &mut sink,
        &source,
    );
    sink.append_to(&mut scene);
    super::super::native_library::replace_body(&mut scene, &source, &symbol).unwrap();
    let clock = scene
        .board_graphics
        .iter()
        .find(|g| g.object_id.ends_with(":clock"))
        .unwrap();
    let far = clock.path.iter().map(|p| p.y).max().unwrap();
    assert!(far > 4_000_000, "Clock wedge must overhang the stub");
    let id = text_uuid(source.uuid, "value").to_string();
    let field = scene
        .board_text_geometries
        .iter()
        .find(|g| g.text_uuid == id)
        .unwrap();
    let ink = super::super::text_bounds::ink_bounds(field).unwrap();
    assert!(
        ink.min[1] >= i128::from(far + schematic_stroke::PIN_LINE_NM / 2 + FIELD_HEIGHT_NM / 2)
    );
}

#[test]
fn field_turns_keep_ink_center_and_sibling_fixed() {
    let mut symbol = resistor();
    symbol.value = "100 kOhm".into();
    for role in 0..2 {
        symbol.field_presentation = Default::default();
        let mut baseline = None;
        for angle in [0, 90, 180, 270, 0] {
            if role == 0 {
                symbol.field_presentation.reference.rotation_deg = Some(angle);
            } else {
                symbol.field_presentation.value.rotation_deg = Some(angle);
            }
            let mut sink = SchematicTextSink::default();
            push_fields(
                &mut sink,
                &mut Vec::new(),
                &symbol,
                BodyBounds::at(point_nm(symbol.position)),
            );
            let (_, geometry, _) = sink.into_parts();
            let b = super::super::text_bounds::ink_bounds(&geometry[role]).unwrap();
            let center = [b.min[0] + b.max[0], b.min[1] + b.max[1]];
            let size = [b.max[0] - b.min[0], b.max[1] - b.min[1]];
            let (first, dims, sibling) =
                baseline.get_or_insert_with(|| (center, size, geometry[1 - role].clone()));
            assert_eq!(*sibling, geometry[1 - role]);
            for i in 0..2 {
                assert!((center[i] - first[i]).abs() <= 2);
                assert_eq!(size[i], dims[if angle % 180 == 0 { i } else { 1 - i }]);
            }
        }
    }
}
