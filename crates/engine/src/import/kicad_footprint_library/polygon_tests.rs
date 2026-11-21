use super::*;
use crate::pool::Primitive;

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
    let graphics = drawings::convert(&root, &mut vec![]).unwrap();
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
        assert!(drawings::convert(&root, &mut vec![]).is_err(), "{source}");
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
    assert!(!result.footprint.courtyard.vertices.is_empty());
}
