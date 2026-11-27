//! Exact closure for courtyard boundaries formed by a cap and its chord,
//! or by two outward-facing caps connected across a strip.
use crate::{
    ir::geometry::Point,
    pool::{FootprintCurve, courtyard::BoundaryStroke},
};

type ArcAnchors = (Point, Point, Point);

fn connects(edge: (Point, Point), a: Point, b: Point) -> bool {
    edge == (a, b) || edge == (b, a)
}

pub(super) fn closed_caps(drawings: &[BoundaryStroke], edges: &[(Point, Point)]) -> bool {
    let mut arcs = Vec::new();
    for drawing in drawings {
        match drawing.curve {
            FootprintCurve::Arc { from, midpoint, to } => arcs.push((from, midpoint, to)),
            FootprintCurve::Line { .. } => (),
            _ => return false,
        }
    }
    match (&arcs[..], edges) {
        ([a], [line]) => connects(*line, a.0, a.2),
        ([a, b], [first, second]) => {
            let swap = |p: Point| Point::new(p.y, p.x);
            let across_y = |(p, m, q): ArcAnchors| (swap(p), swap(m), swap(q));
            capped_strip(*a, *b, *first, *second)
                || capped_strip(
                    across_y(*a),
                    across_y(*b),
                    (swap(first.0), swap(first.1)),
                    (swap(second.0), swap(second.1)),
                )
        }
        _ => false,
    }
}

fn capped_strip(
    a: ArcAnchors,
    b: ArcAnchors,
    first: (Point, Point),
    second: (Point, Point),
) -> bool {
    let (left, right) = if a.0.x < b.0.x { (a, b) } else { (b, a) };
    if left.0.x >= right.0.x
        || left.0.x != left.2.x
        || right.0.x != right.2.x
        || left.1.x >= left.0.x
        || right.1.x <= right.0.x
    {
        return false;
    }
    // A certified circular arc stays on its midpoint's side of its chord.
    // Both straight edges run inside the strip and cannot cross when they
    // connect corresponding ends in the same order on its two boundaries.
    let ends = |(p, _, q): ArcAnchors| if p.y < q.y { (p, q) } else { (q, p) };
    let (l0, l1) = ends(left);
    let (r0, r1) = ends(right);
    (connects(first, l0, r0) && connects(second, l1, r1))
        || (connects(second, l0, r0) && connects(first, l1, r1))
}

/// Bound the authored centreline rather than its pen. For a diagonal rim use
/// an outward integer bound for separation only; the drawing keeps its exact rim.
pub(super) fn validate_separate_circles(
    drawings: &[BoundaryStroke],
    polygons: &[crate::ir::geometry::Polygon],
) -> super::Result<()> {
    use crate::ir::geometry::Rect;
    let mut bounds: Vec<Rect> = polygons.iter().filter_map(|p| p.bounding_box()).collect();
    for drawing in drawings {
        let (center, radius) = match drawing.curve {
            FootprintCurve::Circle { center, radius } => (center, radius),
            FootprintCurve::CircleThrough { center, rim } => {
                let dx = u128::from(center.x.abs_diff(rim.x));
                let dy = u128::from(center.y.abs_diff(rim.y));
                let square = (dx * dx)
                    .checked_add(dy * dy)
                    .ok_or_else(|| super::refusal("courtyard circle extent overflow"))?;
                let floor = square.isqrt();
                let ceiling = floor + u128::from(floor * floor != square);
                (
                    center,
                    i64::try_from(ceiling)
                        .map_err(|_| super::refusal("courtyard circle extent overflow"))?,
                )
            }
            _ => continue,
        };
        let extent = || super::refusal("courtyard circle extent overflow");
        let min = Point::new(
            center.x.checked_sub(radius).ok_or_else(extent)?,
            center.y.checked_sub(radius).ok_or_else(extent)?,
        );
        let max = Point::new(
            center.x.checked_add(radius).ok_or_else(extent)?,
            center.y.checked_add(radius).ok_or_else(extent)?,
        );
        let circle_bound = Rect::new(min, max);
        if bounds.iter().any(|prior| circle_bound.intersects(prior)) {
            return Err(super::refusal(
                "interacting circular courtyard contours require topology validation",
            ));
        }
        bounds.push(circle_bound);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::{drawings, sexpr};

    #[test]
    fn separated_mounting_courtyards_keep_their_own_face_and_radius() {
        let fixture = r#"(footprint "Phoenix_MC"
          (fp_circle (center -4.3 0.9) (end -1.7 0.9) (stroke (width 0.05)) (layer "B.CrtYd"))
          (fp_circle (center 18.3 0.9) (end 20.9 0.9) (stroke (width 0.05)) (layer "B.CrtYd"))
          (fp_rect (start -8 -5) (end 22 5) (stroke (width 0.05)) (layer "F.CrtYd")))"#;
        let convert =
            |s: &str| drawings::convert(&sexpr::parse(s).unwrap(), "fixture", &mut Vec::new());
        let graphics = convert(fixture).unwrap();
        assert_eq!(graphics.fabrication.courtyard.courtyard_boundaries.len(), 3);
        assert_eq!(graphics.courtyard.vertices.len(), 4);
        let touching = fixture
            .replace("18.3 0.9", "0.9 0.9")
            .replace("20.9 0.9", "3.5 0.9");
        assert!(convert(&touching).is_err());
        assert!(convert(&fixture.replace("F.CrtYd", "B.CrtYd")).is_err());
    }

    #[test]
    fn closed_caps_keep_placed_source_arcs_and_reject_crossed_or_open_boundaries() {
        let valve = r#"(footprint "Valve_Glimm"
          (fp_line (start 0.02 2.75) (end 5.02 2.75) (stroke (width 0.05)) (layer "F.CrtYd"))
          (fp_line (start 5.02 -2.75) (end 0.02 -2.75) (stroke (width 0.05)) (layer "F.CrtYd"))
          (fp_arc (start 0.02 2.75) (mid -2.73 0) (end 0.02 -2.75) (stroke (width 0.05)) (layer "F.CrtYd"))
          (fp_arc (start 5.02 -2.75) (mid 7.77 0) (end 5.02 2.75) (stroke (width 0.05)) (layer "F.CrtYd")))"#;
        let convert = |input: &str| {
            drawings::convert(&sexpr::parse(input).unwrap(), "fixture", &mut Vec::new())
        };
        let out = convert(valve).unwrap();
        assert_eq!(
            out.fabrication.courtyard.courtyard_boundaries[0]
                .outer
                .len(),
            4
        );
        assert!(out.courtyard.vertices.is_empty());
        assert!(
            convert(&valve.replacen("end 5.02 2.75) (stroke", "end 5.03 2.75) (stroke", 1))
                .is_err()
        );
        assert!(convert(&valve.replace("mid 7.77 0", "mid 2.27 0")).is_err());
        let crossed = valve
            .replacen("end 5.02 2.75) (stroke", "end 5.02 -2.75) (stroke", 1)
            .replacen("start 5.02 -2.75", "start 5.02 2.75", 1);
        assert!(convert(&crossed).is_err());
        let cap = r#"(footprint "M2"
          (fp_line (start -3 -38) (end 3 -38) (stroke (width 0.05)) (layer "B.CrtYd"))
          (fp_arc (start 3 -38) (mid 0 -35) (end -3 -38) (stroke (width 0.05)) (layer "B.CrtYd")))"#;
        assert_eq!(
            convert(cap)
                .unwrap()
                .fabrication
                .courtyard
                .courtyard_boundaries[0]
                .outer
                .len(),
            2
        );
    }
}
