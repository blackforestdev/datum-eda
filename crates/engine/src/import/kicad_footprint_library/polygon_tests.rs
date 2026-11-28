use super::*;
use crate::pool::Primitive;

#[test]
fn semicircles_follow_the_source_middle_point_in_either_direction() {
    let source = r#"(footprint "Clip"
      (fp_arc (start 1 2) (mid 2 3) (end 3 2) (stroke (width 0.12) (type solid)) (layer "F.SilkS"))
      (fp_arc (start 1 2) (mid 2 1) (end 3 2) (stroke (width 0.1) (type solid)) (layer "F.Fab")))"#;
    let parsed = sexpr::parse(source).unwrap();
    let graphics = drawings::convert(&parsed, "fixture", &mut vec![]).unwrap();
    assert_eq!(graphics.drawings.len(), 2);
    for (drawing, y, width) in [
        (&graphics.drawings[0], 3000000, 120000),
        (&graphics.drawings[1], 1000000, 100000),
    ] {
        let crate::pool::FootprintCurve::Arc { midpoint, .. } = drawing.curve else {
            panic!("expected an arc")
        };
        assert_eq!(midpoint, crate::ir::geometry::Point::new(2000000, y));
        assert_eq!(drawing.width, width);
    }
    let open = sexpr::parse(&source.replace("F.SilkS", "F.CrtYd")).unwrap();
    let mut warnings = Vec::new();
    let graphics = drawings::convert(&open, "fixture", &mut warnings).unwrap();
    assert!(graphics.courtyard.vertices.is_empty());
    assert!(
        warnings
            .iter()
            .any(|w| w.starts_with("source-courtyard-open"))
    );
    let invalid = sexpr::parse(&source.replace("(mid 2 3)", "(mid 2 2)")).unwrap();
    assert!(drawings::convert(&invalid, "fixture", &mut Vec::new()).is_err());
}

#[test]
fn polygons_preserve_fill_stroke_and_explicit_closing_segment() {
    let root = sexpr::parse(
        r#"(footprint "Polygons"
        (fp_poly (pts (xy -1 0) (xy 1 0) (xy 0 1))
          (stroke (width 0.12) (type solid)) (fill yes) (layer "F.SilkS"))
        (fp_poly (pts (xy -1 0) (xy 1 0) (xy 0 1) (xy -1 0))
          (stroke (width 0.1) (type solid)) (fill no) (layer "F.Fab")))"#,
    )
    .unwrap();
    let graphics = drawings::convert(&root, "fixture", &mut vec![]).unwrap();
    let Primitive::Polygon {
        polygon: fill,
        width,
    } = &graphics.silkscreen[0]
    else {
        panic!("filled native polygon required")
    };
    assert!(fill.closed);
    assert_eq!(fill.vertices.len(), 3);
    assert_eq!(*width, 120_000);
    assert_eq!(
        fill.vertices[0],
        crate::ir::geometry::Point::new(-1_000_000, 0)
    );
    let Primitive::Polygon {
        polygon: stroke,
        width,
    } = &graphics.fab[0]
    else {
        panic!("native outline required")
    };
    assert!(!stroke.closed);
    assert_eq!(stroke.vertices.len(), 4);
    assert_eq!(stroke.vertices.first(), stroke.vertices.last());
    assert_eq!(*width, 100_000);
}

#[test]
fn unsupported_polygon_inputs_refuse_without_substitution() {
    for (points, fill, layer) in [
        ("(xy 0 0) (xy 0 0) (xy 0 0)", "yes", "F.SilkS"),
        ("(xy 0 0) (xy 1 0) (xy 2 0)", "yes", "F.SilkS"),
        ("(xy 0 0) (xy 1 0) (xy 0 1)", "", "F.SilkS"),
        ("(xy 0 0) (xy 1 0)", "yes", "F.SilkS"),
        (
            "(xy 0 0) (xy 1 0) (arc (mid 1 1) (end 0 1))",
            "yes",
            "F.SilkS",
        ),
        ("(xy 0 0) (xy 1 0) (xy 0 1)", "hatch", "F.SilkS"),
        ("(xy 0 0) (xy 1 0) (xy 0 1)", "yes", "F.CrtYd"),
    ] {
        let source = format!(
            r#"(footprint "Unsafe" (fp_poly (pts {points})
          (stroke (width 0.12) (type solid)) (fill {fill}) (layer "{layer}")))"#
        );
        let root = sexpr::parse(&source).unwrap();
        assert!(
            drawings::convert(&root, "fixture", &mut vec![]).is_err(),
            "{source}"
        );
    }
}

#[test]
#[ignore = "installed SOT-23 source; run explicitly for source proof"]
fn real_sot23_preserves_all_three_pads_and_both_polygon_forms() {
    let result = convert(Path::new(
        "/usr/share/kicad/footprints/Package_TO_SOT_SMD.pretty/SOT-23-3.kicad_mod",
    ))
    .unwrap();
    assert_eq!(result.footprint.name, "SOT-23-3");
    assert_eq!(result.footprint.pads.len(), 3);
    assert_eq!(result.padstacks.len(), 3);
    assert_eq!(result.package.terminals.len(), 3);
    assert!(result.footprint.silkscreen.iter().any(|p| matches!(p,
        Primitive::Polygon { polygon, width: 120_000 } if polygon.closed && polygon.vertices.len() == 3)));
    assert!(result.footprint.fab.iter().any(|p| matches!(p,
        Primitive::Polygon { polygon, width: 100_000 } if !polygon.closed && polygon.vertices.first() == polygon.vertices.last())));
    assert!(
        !result
            .footprint
            .fabrication
            .courtyard
            .courtyard_boundaries
            .is_empty()
    );
}

#[test]
fn filled_rectangle_preserves_area_and_stroke_in_its_drawing_layer() {
    let source = r#"(footprint "Marker"
        (fp_rect (start 2 3) (end -1 -2) (stroke (width 0) (type solid))
            (fill yes) (layer "F.SilkS")))"#;
    let node = sexpr::parse(source).unwrap();
    let graphics = drawings::convert(&node, "fixture", &mut Vec::new()).unwrap();
    let [Primitive::Polygon { polygon, width: 0 }] = graphics.silkscreen.as_slice() else {
        panic!("expected a filled region with no perimeter stroke");
    };
    assert!(polygon.closed);
    assert_eq!(polygon.vertices.len(), 4);
    let bounds = polygon.bounding_box().unwrap();
    assert_eq!(bounds.width(), 3_000_000);
    assert_eq!(bounds.height(), 5_000_000);
    let stroked = sexpr::parse(&source.replace("(width 0)", "(width 0.12)")).unwrap();
    let graphics = drawings::convert(&stroked, "fixture", &mut Vec::new()).unwrap();
    assert!(matches!(&graphics.silkscreen[..], [Primitive::Polygon {
        polygon, width: 120_000
    }] if polygon.closed));
    let courtyard = sexpr::parse(&source.replace("F.SilkS", "F.CrtYd")).unwrap();
    assert!(drawings::convert(&courtyard, "fixture", &mut Vec::new()).is_err());
    let outline = source
        .replace("(width 0)", "(width 0.12)")
        .replace("(fill yes)", "(fill no)");
    let outline =
        drawings::convert(&sexpr::parse(&outline).unwrap(), "fixture", &mut Vec::new()).unwrap();
    assert!(matches!(&outline.silkscreen[..], [Primitive::Polygon {
        polygon, width: 120_000
    }] if !polygon.closed && polygon.vertices.len() == 5 &&
        polygon.vertices.first() == polygon.vertices.last()));
}

#[test]
fn exact_curve_anchors_and_filled_pin_one_mark_survive_conversion() {
    use crate::ir::geometry::Point;
    use crate::pool::{FootprintCurve, FootprintDrawingLayer};
    let node = sexpr::parse(
        r#"(footprint "TO-92"
    (fp_arc (start -0.568478 1.838478) (mid -1.132087 -0.994977) (end 1.27 -2.6)
      (stroke (width 0.12) (type solid)) (layer "F.SilkS"))
    (fp_circle (center -1.85 1.35) (end -1.7 1.35) (stroke (width 0.12) (type solid))
      (fill yes) (layer "F.SilkS")))"#,
    )
    .unwrap();
    let result = drawings::convert(&node, "fixture", &mut vec![]).unwrap();
    assert_eq!(result.drawings.len(), 2);
    assert_ne!(result.drawings[0].uuid, result.drawings[1].uuid);
    assert_eq!(
        result.drawings[0].layer,
        FootprintDrawingLayer::FrontSilkscreen
    );
    assert_eq!(
        result.drawings[0].curve,
        FootprintCurve::Arc {
            from: Point::new(-568478, 1838478),
            midpoint: Point::new(-1132087, -994977),
            to: Point::new(1270000, -2600000)
        }
    );
    assert_eq!(
        result.drawings[1].curve,
        FootprintCurve::FilledCircle {
            center: Point::new(-1850000, 1350000),
            radius: 150000
        }
    );
    assert_eq!(result.drawings[1].width, 120000);
}

#[test]
fn filled_footprint_marker_flashes_once_on_each_placed_face() {
    use crate::board::{PlacedPackage, Stackup, StackupLayer, StackupLayerType as T};
    use crate::export::{append_rs274x_board_graphics, render_rs274x_silkscreen_layer};
    use crate::ir::geometry::Point;
    let node = sexpr::parse(
        r#"(footprint "SOT" (fp_circle (center -1.85 1.35)
        (end -1.7 1.35) (stroke (width 0.12) (type solid)) (fill yes) (layer "F.SilkS")))"#,
    )
    .unwrap();
    let drawings = drawings::convert(&node, "marker", &mut vec![])
        .unwrap()
        .drawings;
    let stackup = Stackup {
        layers: [
            (1, T::Copper, "Top Copper"),
            (3, T::Silkscreen, "Top Silk"),
            (8, T::Copper, "Bottom Copper"),
            (9, T::Silkscreen, "Bottom Silk"),
        ]
        .into_iter()
        .map(|(id, kind, name)| StackupLayer::new(id, name, kind, 0))
        .collect(),
    };
    for (face, silk, y) in [(1, 3, 1_150_000), (8, 9, 4_850_000)] {
        let package = PlacedPackage {
            uuid: uuid::Uuid::from_u128(2),
            part: uuid::Uuid::nil(),
            package: uuid::Uuid::nil(),
            reference: "Q1".into(),
            value: String::new(),
            position: Point::new(4_000_000, 3_000_000),
            rotation: 90,
            layer: face,
            locked: false,
        };
        let graphics = crate::pool::placed_footprint_drawings(&drawings, &package, &stackup)
            .unwrap()
            .graphics;
        assert_eq!(graphics.len(), 1);
        assert_eq!(graphics[0].layer, silk);
        let gerber = append_rs274x_board_graphics(
            &render_rs274x_silkscreen_layer(silk, &[], &[]).unwrap(),
            silk,
            &graphics,
        )
        .unwrap();
        assert!(gerber.contains("C,0.420000*%"));
        assert_eq!(gerber.matches(&format!("X2650000Y{y}D03*")).count(), 1);
    }
}

#[test]
fn separate_wire_lands_retain_two_closed_courtyards_without_a_bridge() {
    let source = r#"(footprint "Wire"
      (fp_rect (start -1.35 -1.35) (end 1.35 1.35) (stroke (width 0.05)) (layer "F.CrtYd"))
      (fp_rect (start 2.35 -1.35) (end 5.05 1.35) (stroke (width 0.05)) (layer "F.CrtYd")))"#;
    let convert = |text: &str| drawings::convert(&sexpr::parse(text).unwrap(), "wire", &mut vec![]);
    let graphics = convert(source).unwrap();
    assert_eq!(graphics.courtyard.bounding_box().unwrap().max.x, 1_350_000);
    assert_eq!(graphics.additional_courtyards.len(), 1);
    let second = &graphics.additional_courtyards[0];
    assert_eq!(second.bounding_box().unwrap().min.x, 2_350_000);
    assert!(graphics.courtyard.closed && second.closed);
    assert_eq!(second.vertices.len(), 4);
    assert!(convert(&source.replace("2.35 -1.35", "0.35 -1.35")).is_err());
}

#[test]
fn placed_courtyards_and_rear_silk_have_opposite_faces_and_courtyard_stays_stroked() {
    use crate::board::{
        PlacedPackage, Stackup, StackupLayer, StackupLayerType as T, graphics::GraphicGeometry,
    };
    use crate::ir::geometry::Point;
    let source = sexpr::parse(
        r#"(footprint "Reversible"
        (fp_rect (start 1 2) (end 3 4) (stroke (width 0.05)) (fill no) (layer "F.CrtYd"))
        (fp_rect (start 6 2) (end 7 4) (stroke (width 0.05)) (fill no) (layer "F.CrtYd"))
        (fp_line (start 1 2) (end 3 4) (stroke (width 0.12)) (layer "B.SilkS"))
        (fp_line (start 1 2) (end 3 4) (stroke (width 0.1)) (layer "Dwgs.User"))
        (fp_circle (center 0 0) (end 1 0) (stroke (width 0.05)) (fill no) (layer "Cmts.User")))"#,
    )
    .unwrap();
    let graphics = drawings::convert(&source, "Reversible", &mut vec![]).unwrap();
    let stackup = Stackup {
        layers: [
            (1, "F.Cu", T::Copper),
            (8, "B.Cu", T::Copper),
            (21, "F.SilkS", T::Silkscreen),
            (22, "B.SilkS", T::Silkscreen),
            (41, "F.CrtYd", T::Mechanical),
            (48, "B.CrtYd", T::Mechanical),
            (52, "User.Drawings", T::Mechanical),
            (53, "Cmts.User", T::Mechanical),
        ]
        .into_iter()
        .map(|(id, name, kind)| StackupLayer::new(id, name, kind, 0))
        .collect(),
    };
    for (layer, courtyard, silk, sign) in [(1, 41, 22, 1), (8, 48, 21, -1)] {
        let package = PlacedPackage {
            uuid: uuid::Uuid::from_u128(2),
            part: uuid::Uuid::nil(),
            package: uuid::Uuid::nil(),
            reference: "J1".into(),
            value: String::new(),
            position: Point::new(10_000_000, 20_000_000),
            rotation: 90,
            layer,
            locked: false,
        };
        let projection =
            crate::pool::placed_footprint_drawings(&graphics.drawings, &package, &stackup).unwrap();
        assert!(projection.unassigned_mechanical.is_empty());
        let [line, user_line, comment_circle] = projection.graphics.as_slice() else {
            panic!("expected both courtyards and rear artwork")
        };
        assert_eq!((user_line.layer, user_line.width), (52, 100_000));
        assert_eq!((comment_circle.layer, comment_circle.width), (53, 50_000));
        assert_eq!(user_line.geometry, line.geometry);
        let selected: Vec<_> = graphics
            .fabrication
            .courtyard
            .courtyard_boundaries
            .iter()
            .flat_map(|b| b.strokes())
            .collect();
        assert_eq!(selected.len(), 2);
        for (item, x) in selected.into_iter().zip([1, 6]) {
            let back = layer == 8;
            assert_eq!(
                stackup
                    .layers
                    .iter()
                    .find(|l| l.artwork_function()
                        == Some(crate::board::ArtworkFunction::boundary(back)))
                    .unwrap()
                    .id,
                courtyard
            );
            assert_eq!(item.width_nm, 50000);
            let geometry = item
                .curve
                .projected_geometry(|p| {
                    crate::substrate::component_pad_source::place_cardinal_point(p, &package, back)
                })
                .unwrap()
                .remove(0);
            assert!(
                matches!(geometry,GraphicGeometry::Rectangle{from,filled:false,..}
                if from==Point::new(8_000_000,20_000_000+sign*x*1_000_000))
            );
        }
        assert_eq!((line.layer, line.width), (silk, 120_000));
        assert!(matches!(line.geometry,GraphicGeometry::Line{from,..}
            if from==Point::new(8_000_000,20_000_000+sign*1_000_000)));
    }
}

#[test]
fn circular_courtyard_preserves_the_buzzer_boundary_and_pen_independently() {
    use crate::ir::geometry::Point;
    let source = r#"(footprint "Buzzer_12x9.5RM7.6"
        (fp_circle (center 3.8 0) (end 10.05 0) (stroke (width 0.05)) (fill no) (layer "F.CrtYd")))"#;
    let graphics =
        drawings::convert(&sexpr::parse(source).unwrap(), "buzzer", &mut vec![]).unwrap();
    assert!(graphics.courtyard.vertices.is_empty());
    let [boundary] = graphics
        .fabrication
        .courtyard
        .courtyard_boundaries
        .as_slice()
    else {
        panic!("expected a single exact courtyard");
    };
    assert_eq!(boundary.face, crate::pool::FootprintFace::Front);
    let d = &boundary.outer[0];
    assert_eq!(
        d.curve,
        crate::pool::FootprintCurve::Circle {
            center: Point::new(3_800_000, 0),
            radius: 6_250_000
        }
    );
    assert_eq!(d.width_nm, 50_000);
}

#[test]
fn diagonal_rim_circle_preserves_source_center_and_exact_gerber_offsets() {
    use crate::board::graphics::BoardGraphic;
    use crate::export::{append_rs274x_board_graphics, render_rs274x_silkscreen_layer};
    use crate::ir::geometry::Point;
    let node = sexpr::parse(
        r#"(footprint "PJ320E" (fp_circle (center 0.9 0)
        (end 1.2 0.15) (stroke (width 0.12)) (fill no) (layer "F.Fab")))"#,
    )
    .unwrap();
    let source = drawings::convert(&node, "PJ320E", &mut vec![]).unwrap();
    let drawing = &source.drawings[0];
    assert_eq!(
        drawing.curve,
        crate::pool::FootprintCurve::CircleThrough {
            center: Point::new(900000, 0),
            rim: Point::new(1200000, 150000)
        }
    );
    let graphics: Vec<_> = drawing
        .curve
        .projected_geometry(Ok)
        .unwrap()
        .into_iter()
        .enumerate()
        .map(|(i, geometry)| BoardGraphic {
            artwork_origin: None,
            uuid: uuid::Uuid::from_u128(1 + i as u128),
            layer: 42,
            width: drawing.width,
            import_key: None,
            geometry,
        })
        .collect();
    let gerber = append_rs274x_board_graphics(
        &render_rs274x_silkscreen_layer(42, &[], &[]).unwrap(),
        42,
        &graphics,
    )
    .unwrap();
    assert_eq!(gerber.matches("G03*").count(), 2);
    assert!(gerber.contains("X600000Y-150000I-300000J-150000D01*"));
    assert!(gerber.contains("X1200000Y150000I300000J150000D01*"));
}

#[test]
fn source_comment_fills_retain_layer_stroke_and_region_on_placement() {
    use crate::{
        board::graphics::GraphicGeometry, ir::geometry::Point, pool::FootprintDrawingLayer,
    };
    let node = sexpr::parse(
        r#"(footprint "Comments"
        (fp_rect (start -0.1 0.45) (end 0.1 1) (stroke (width 0.1) (type solid))
          (fill yes) (layer "Cmts.User") (uuid "2ce3f91c-84a5-44ef-a7ea-8e5bc487a5c0"))
        (fp_poly (pts (xy 3.175 -2.54) (xy 2.54 -2.29) (xy 2.54 -2.79) (xy 3.175 -2.54))
          (stroke (width 0.12) (type solid)) (fill yes) (layer "Cmts.User")))"#,
    )
    .unwrap();
    let result = drawings::convert(&node, "fixture", &mut Vec::new()).unwrap();
    assert_eq!(result.drawings.len(), 2);
    for (drawing, width, corners) in [
        (
            &result.drawings[0],
            100_000,
            vec![
                Point::new(-100_000, 450_000),
                Point::new(100_000, 450_000),
                Point::new(100_000, 1_000_000),
                Point::new(-100_000, 1_000_000),
            ],
        ),
        (
            &result.drawings[1],
            120_000,
            vec![
                Point::new(3_175_000, -2_540_000),
                Point::new(2_540_000, -2_290_000),
                Point::new(2_540_000, -2_790_000),
            ],
        ),
    ] {
        assert_eq!(drawing.layer, FootprintDrawingLayer::UserComments);
        assert_eq!(drawing.width, width);
        let geometry = drawing
            .curve
            .projected_geometry(|p| Ok(Point::new(-p.y, p.x)))
            .unwrap();
        let rotated: Vec<_> = corners.iter().map(|p| Point::new(-p.y, p.x)).collect();
        assert!(
            matches!(&geometry[..], [GraphicGeometry::Polygon { outer, holes, filled: true }] if outer == &rotated && holes.is_empty())
        );
    }
}

#[test]
#[ignore = "installed source files; run explicitly for catalog qualification"]
fn original_open_courtyards_retain_authored_strokes_and_clearance_finding() {
    use crate::{ir::geometry::Point, pool::FootprintFace};
    let path = "Converter_DCDC.pretty/Converter_DCDC_Cincon_EC5BExx_Single_THT.kicad_mod";
    let file = Path::new("/usr/share/kicad/footprints").join(path);
    let converted = convert(&file).unwrap();
    let boundary = converted.footprint.open_source_courtyards().next().unwrap();
    assert_eq!(boundary.face, FootprintFace::Front);
    assert_eq!(
        boundary.ends,
        [
            Point::new(-10_410_000, 35_800_000),
            Point::new(-10_410_000, 35_810_000)
        ]
    );
    assert!(converted.footprint.courtyard.vertices.is_empty());
    assert!(!boundary.end_strokes.iter().any(uuid::Uuid::is_nil));
    assert!(
        converted
            .warnings
            .iter()
            .any(|w| w.starts_with("source-courtyard-open"))
    );
}

#[test]
fn wide_buzzer_arcs_require_an_explicit_output_refusal() {
    use crate::board::nominal_geometry::{CertifiedArc, GeometryError};
    use crate::ir::geometry::Point;
    // The two reduced squared-radius numerators need 137 and 129 bits, respectively.
    for (a, b, c) in [
        ((2750000, -1880000), (6009, 6755719), (-2759797, -1873038)),
        ((2500000, -1740000), (3084, 6498621), (-2505126, -1736568)),
    ] {
        assert_eq!(
            CertifiedArc::new(
                Point::new(a.0, a.1),
                Point::new(b.0, b.1),
                Point::new(c.0, c.1)
            ),
            Err(GeometryError::ArithmeticRange)
        );
    }
}

#[test]
fn open_courtyard_arc_rejects_a_crossing_and_tracks_back_face_placement() {
    use crate::{
        board::{PlacedPackage, Stackup, StackupLayer, StackupLayerType},
        ir::geometry::Point,
        pool::{FootprintFace, open_source_courtyard},
    };
    let source = r#"(footprint "OpenCap"
        (fp_arc (start -1 0) (mid 0 1) (end 1 0)
          (stroke (width 0.05)) (layer "F.CrtYd"))
        (fp_line (start 1 0) (end 1 -1)
          (stroke (width 0.05)) (layer "F.CrtYd"))
        (fp_line (start 1 -1) (end 0 -1)
          (stroke (width 0.05)) (layer "F.CrtYd")))"#;
    let convert = |s: &str| drawings::convert(&sexpr::parse(s).unwrap(), "OpenCap", &mut vec![]);
    let graphics = convert(source).unwrap();
    let open = open_source_courtyard(
        &graphics.fabrication.courtyard.courtyard_boundaries[0].outer,
        FootprintFace::Front,
    )
    .unwrap();
    let package = PlacedPackage {
        uuid: uuid::Uuid::new_v4(),
        part: uuid::Uuid::new_v4(),
        package: uuid::Uuid::new_v4(),
        reference: "U3".into(),
        value: String::new(),
        position: Point::new(5_000_000, 7_000_000),
        rotation: 90,
        layer: 31,
        locked: false,
    };
    let stackup = Stackup {
        layers: [1, 31]
            .map(|id| StackupLayer::new(id, "copper", StackupLayerType::Copper, 1))
            .to_vec(),
    };
    let back = open.placed(&package, &stackup).unwrap();
    assert_eq!(back.face, FootprintFace::Back);
    assert_eq!(back.end_strokes, open.end_strokes);
    assert_eq!(
        back.ends,
        [
            Point::new(5_000_000, 8_000_000),
            Point::new(6_000_000, 7_000_000)
        ]
    );
    // The last straight stroke now crosses the circular arc before its endpoint.
    assert!(convert(&source.replace("(end 0 -1)", "(end 0 2)")).is_err());
    // Crossing an arc end in the interior of another stroke is ambiguous too.
    assert!(
        convert(
            &source
                .replace("(end 1 -1)", "(end -2 0)")
                .replace("(start 1 -1)", "(start -2 0)")
        )
        .is_err()
    );
}

#[test]
#[ignore = "requires the installed original CUI buzzer"]
fn real_buzzer_retains_unavailable_artwork_with_source_identity() {
    let source = std::path::Path::new(
        "/usr/share/kicad/footprints/Buzzer_Beeper.pretty/MagneticBuzzer_CUI_CST-931RP-A.kicad_mod",
    );
    let converted = super::convert(source).unwrap();
    let footprint = &converted.footprint;
    let findings: Vec<_> = footprint
        .drawings
        .iter()
        .filter_map(|d| d.range_finding(false))
        .chain(
            footprint
                .fabrication
                .courtyard
                .courtyard_boundaries
                .iter()
                .flat_map(|boundary| {
                    boundary
                        .strokes()
                        .filter_map(|stroke| stroke.range_finding(boundary.face))
                }),
        )
        .collect();
    assert_eq!(findings.len(), 2);
    for role in [
        crate::board::ArtworkFunction::BoundaryTop,
        crate::board::ArtworkFunction::AssemblyTop,
    ] {
        let f = findings.iter().find(|f| f.role == role).unwrap();
        assert!(converted.warnings.contains(&f.message()));
        assert_ne!(f.anchors[0], f.anchors[1]);
        assert!(!f.source.is_nil());
    }
    assert!(converted.footprint.courtyard.vertices.is_empty());
}
