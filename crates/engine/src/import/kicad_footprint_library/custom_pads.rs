//! Resolve a custom pad whose filled copper boundary also contains its anchor.
use super::{Node, Result, length, point, refusal};
use crate::{
    ir::geometry::{Point, Polygon},
    pool::PolygonLand,
};

pub(super) fn polygon_land(pad: &Node) -> Result<PolygonLand> {
    let single = |tag: &'static str| {
        let mut fields = pad.children(tag);
        let field = fields
            .next()
            .ok_or_else(|| refusal(format!("custom pad lacks {tag}")))?;
        if fields.next().is_some() {
            return Err(refusal(format!("repeated custom pad {tag}")));
        }
        Ok(field)
    };
    let options = single("options")?;
    if options.items().len() != 3
        || !options
            .child("clearance")
            .is_some_and(|c| c.items().len() == 2 && c.atom(1) == Some("outline"))
        || !options
            .child("anchor")
            .is_some_and(|a| a.items().len() == 2)
    {
        return Err(refusal(
            "custom pad requires its authored clearance geometry",
        ));
    }
    let size = single("size")?;
    if size.items().len() != 3 {
        return Err(refusal("invalid custom pad anchor size"));
    }
    let (w, h) = (length(size, 1)?, length(size, 2)?);
    let angle = super::pads::pad_angle(single("at")?)?;
    let (anchor_diameter_nm, anchor) = match options.required_child("anchor")?.required_atom(1)? {
        "circle" if w == h => (Some(w), None),
        "rect" => {
            let size_nm = match angle {
                0 | 180 => Point::new(w, h),
                90 | 270 => Point::new(h, w),
                _ => return Err(refusal("noncardinal rectangular custom land")),
            };
            (None, Some(crate::pool::LandAnchor::Rect { size_nm }))
        }
        _ => return Err(refusal("unsupported custom anchor geometry")),
    };
    let primitives = single("primitives")?;
    let poly = primitives
        .child("gr_poly")
        .ok_or_else(|| refusal("custom pad requires a compound or curved copper primitive"))?;
    if primitives.items().len() != 2
        || poly.items().len() != 4
        || !poly
            .child("width")
            .is_some_and(|w| w.items().len() == 2 && length(w, 1).is_ok_and(|v| v >= 0))
        || !poly
            .child("fill")
            .is_some_and(|f| f.items().len() == 2 && f.atom(1) == Some("yes"))
    {
        return Err(refusal(
            "custom pad requires a compound or stroked copper boundary",
        ));
    }
    let pts = poly.required_child("pts")?;
    let width = length(poly.required_child("width")?, 1)?;
    let vertices = pts
        .items()
        .iter()
        .skip(1)
        .map(|p| {
            if p.tag() != Some("xy") || p.items().len() != 3 {
                return Err(refusal("invalid custom pad polygon vertex"));
            }
            let (x, y) = super::pads::pad_vector(point(p)?, angle)?;
            let coordinate = |n| {
                i64::try_from(n)
                    .map_err(|_| refusal("rotated custom vertex outside coordinate range"))
            };
            Ok(Point::new(coordinate(x)?, coordinate(y)?))
        })
        .collect::<Result<Vec<_>>>()?;
    let land = PolygonLand {
        boundary: Polygon::new(vertices),
        anchor_diameter_nm,
        anchor,
        stroke_width_nm: (width > 0).then_some(width),
    };
    land.validate()
        .map_err(|reason| refusal(format!("custom pad polygon and anchor union: {reason:?}")))?;
    Ok(land)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::geometry::Point;

    #[test]
    fn custom_pad_rotates_vertices_about_its_electrical_anchor() {
        let source = r#"(pad "1" smd custom (at 4 5 90) (size 1 1)
            (options (clearance outline) (anchor circle))
            (primitives (gr_poly (pts (xy -1 -1) (xy 2 -1) (xy 2 1) (xy -1 1))
                                 (width 0) (fill yes))))"#;
        let pad = super::super::sexpr::parse(source).unwrap();
        let land = polygon_land(&pad).unwrap();
        assert_eq!(
            land.boundary.vertices,
            [
                Point::new(-1_000_000, 1_000_000),
                Point::new(-1_000_000, -2_000_000),
                Point::new(1_000_000, -2_000_000),
                Point::new(1_000_000, 1_000_000),
            ]
        );
        assert_eq!(land.anchor_diameter_nm, Some(1_000_000));
    }

    #[test]
    #[ignore = "requires the installed Amphenol connector"]
    fn placed_amphenol_boundaries_and_notch_match_fabrication_contours() {
        use crate::board::{
            PlacedPackage, Track,
            nominal_geometry::DistanceBoundary,
            occupied_copper::{polygon_contains_point, track_polygon_within},
        };
        use uuid::Uuid;
        let path = "/usr/share/kicad/footprints/Connector_FFC-FPC.pretty/Amphenol_F32Q-1A7x1-11059_1x59-1MP_P0.5mm_Horizontal.kicad_mod";
        let source = std::fs::read_to_string(path).unwrap();
        let doc = super::super::sexpr::parse(&source).unwrap();
        let pads: Vec<_> = doc
            .children("pad")
            .filter(|p| p.atom(1) == Some("MP"))
            .collect();
        assert_eq!(pads.len(), 2);
        // Absolute coordinates from the independent KiCad front/rear Gerber exports.
        let reference = [
            [
                [
                    [24300000, 49200000],
                    [23000000, 49200000],
                    [23000000, 48850000],
                    [22200000, 48850000],
                    [22200000, 47250000],
                    [24300000, 47250000],
                ],
                [
                    [57800000, 48850000],
                    [57000000, 48850000],
                    [57000000, 49200000],
                    [55700000, 49200000],
                    [55700000, 47250000],
                    [57800000, 47250000],
                ],
            ],
            [
                [
                    [112750000, 95700000],
                    [112750000, 97800000],
                    [111150000, 97800000],
                    [111150000, 97000000],
                    [110800000, 97000000],
                    [110800000, 95700000],
                ],
                [
                    [111150000, 63000000],
                    [111150000, 62200000],
                    [112750000, 62200000],
                    [112750000, 64300000],
                    [110800000, 64300000],
                    [110800000, 63000000],
                ],
            ],
        ];
        for (side, (x, y, rotation, back)) in [
            (40_000_000, 50_000_000, 0, false),
            (110_000_000, 80_000_000, 90, true),
        ]
        .into_iter()
        .enumerate()
        {
            let package = PlacedPackage {
                uuid: Uuid::nil(),
                part: Uuid::nil(),
                package: Uuid::nil(),
                reference: "J1".into(),
                value: "F32Q".into(),
                position: Point::new(x, y),
                rotation,
                layer: if back { 31 } else { 1 },
                locked: false,
            };
            for (index, pad) in pads.iter().enumerate() {
                let anchor = point(pad.required_child("at").unwrap()).unwrap();
                let boundary = polygon_land(pad)
                    .unwrap()
                    .placed_boundary(anchor, &package, back)
                    .unwrap();
                let actual: Vec<_> = boundary.vertices.iter().map(|p| [p.x, p.y]).collect();
                let expected = reference[side][index];
                assert_eq!(actual.len(), expected.len());
                assert!(
                    (0..expected.len()).any(|start| [false, true].iter().any(|reverse| actual
                        .iter()
                        .enumerate()
                        .all(|(i, p)| {
                            let delta = if *reverse { expected.len() - i } else { i };
                            *p == expected[(start + delta) % expected.len()]
                        })))
                );
                if !back && index == 0 {
                    assert!(
                        !polygon_contains_point(&boundary, Point::new(22_600_000, 49_000_000))
                            .unwrap()
                    );
                    assert!(
                        polygon_contains_point(&boundary, Point::new(23_500_000, 49_000_000))
                            .unwrap()
                    );
                    let track = Track::straight(
                        Uuid::nil(),
                        Uuid::nil(),
                        Point::new(22_600_000, 49_000_000),
                        Point::new(22_700_000, 49_000_000),
                        100_000,
                        1,
                    );
                    assert!(
                        !track_polygon_within(&track, &boundary, 100_000, DistanceBoundary::Strict)
                            .unwrap()
                    );
                    assert!(
                        track_polygon_within(
                            &track,
                            &boundary,
                            100_000,
                            DistanceBoundary::Inclusive
                        )
                        .unwrap()
                    );
                }
            }
        }
    }

    #[test]
    #[ignore = "requires the installed Amphenol connector"]
    fn real_amphenol_mounting_pads_keep_their_stepped_copper() {
        let path = "/usr/share/kicad/footprints/Connector_FFC-FPC.pretty/Amphenol_F32Q-1A7x1-11059_1x59-1MP_P0.5mm_Horizontal.kicad_mod";
        let source = std::fs::read_to_string(path).unwrap();
        let doc = super::super::sexpr::parse(&source).unwrap();
        let pads: Vec<_> = doc
            .children("pad")
            .filter(|p| p.atom(1) == Some("MP"))
            .collect();
        assert_eq!(pads.len(), 2);
        for pad in pads {
            let land = polygon_land(pad).unwrap();
            assert_eq!(land.anchor_diameter_nm, Some(1_000_000));
            assert_eq!(land.boundary.vertices.len(), 6);
            let twice_area: i128 = land
                .boundary
                .vertices
                .iter()
                .zip(land.boundary.vertices.iter().cycle().skip(1))
                .map(|(p, q)| i128::from(p.x) * i128::from(q.y) - i128::from(q.x) * i128::from(p.y))
                .sum();
            assert_eq!(twice_area.abs(), 7_630_000_000_000);
            let mut crossing = land.clone();
            crossing.anchor_diameter_nm = Some(2_500_000);
            assert!(crossing.validate().is_err());
            let mut outside = land;
            for p in &mut outside.boundary.vertices {
                *p = Point::new(p.x + 5_000_000, p.y);
            }
            assert!(outside.validate().is_err());
        }
    }
}
