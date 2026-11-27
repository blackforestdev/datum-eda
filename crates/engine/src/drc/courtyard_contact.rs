//! Test a polygon restriction against the retained outer and inner boundaries.
use crate::{
    board::{
        graphics::GraphicGeometry as G,
        nominal_geometry::{CertifiedArc, DistanceBoundary, GeometryError, Rational},
        nominal_predicates::arc_line_within,
        occupied_copper::CertifiedPolygon,
        track_contact::segments_within,
    },
    ir::geometry::Point,
    pool::courtyard::{PlacedBoundary, PlacedStroke},
};

type Result<T> = std::result::Result<T, GeometryError>;

#[derive(Clone, Copy)]
struct Edge {
    from: Point,
    to: Point,
    arc: Option<CertifiedArc>,
}
fn edges(ring: &[PlacedStroke]) -> Result<Vec<Edge>> {
    let mut edges = Vec::new();
    let line = |from, to| Edge {
        from,
        to,
        arc: None,
    };
    for g in ring.iter().flat_map(|s| &s.geometry) {
        match g {
            G::Line { from, to } => edges.push(line(*from, *to)),
            G::Arc { from, midpoint, to } => edges.push(Edge {
                from: *from,
                to: *to,
                arc: Some(CertifiedArc::new(*from, *midpoint, *to)?),
            }),
            G::Polygon { outer, holes, .. } if holes.is_empty() => edges.extend(
                outer
                    .iter()
                    .copied()
                    .zip(outer.iter().copied().cycle().skip(1))
                    .map(|(p, q)| line(p, q)),
            ),
            G::Rectangle { from, to, .. } => {
                let b = Point::new(to.x, from.y);
                let d = Point::new(from.x, to.y);
                edges.extend([line(*from, b), line(b, *to), line(*to, d), line(d, *from)]);
            }
            G::Circle { center, radius, .. } => {
                let add = |a: i64, b: i64| a.checked_add(b).ok_or(GeometryError::ArithmeticRange);
                let east = Point::new(add(center.x, *radius)?, center.y);
                let west = Point::new(add(center.x, -*radius)?, center.y);
                for (from, to, y) in [(east, west, *radius), (west, east, -*radius)] {
                    edges.push(Edge {
                        from,
                        to,
                        arc: Some(CertifiedArc::new(
                            from,
                            Point::new(center.x, add(center.y, y)?),
                            to,
                        )?),
                    });
                }
            }
            _ => return Err(GeometryError::UnresolvedPredicate),
        }
    }
    if edges.is_empty() {
        return Err(GeometryError::UnresolvedPredicate);
    }
    Ok(edges)
}

fn sides(a: Point, b: Point, p: Point) -> Result<i128> {
    let dx = i128::from(b.x) - i128::from(a.x);
    let dy = i128::from(b.y) - i128::from(a.y);
    dx.checked_mul(i128::from(p.y) - i128::from(a.y))
        .and_then(|v| v.checked_sub(dy.checked_mul(i128::from(p.x) - i128::from(a.x))?))
        .ok_or(GeometryError::ArithmeticRange)
}

fn contains(edges: &[Edge], probe: Point) -> Result<bool> {
    let mut inside = false;
    for e in edges {
        let (a, b) = (e.from, e.to);
        // Half-open chord crossing. The circular segment between chord and arc
        // toggles parity on the through-point side of the chord.
        let mut side = sides(a, b, probe)?;
        // Evaluate a point on an artificial chord with a symbolic positive x,
        // then positive y displacement. True perimeter contact is checked above.
        if side == 0 {
            side = if a.y != b.y {
                i128::from(a.y) - i128::from(b.y)
            } else {
                i128::from(b.x) - i128::from(a.x)
            };
        }
        if (a.y > probe.y) != (b.y > probe.y) && ((side > 0) == (b.y > a.y)) {
            inside = !inside
        }
        if let Some(arc) = e.arc {
            let [x, y] = arc.radial_vector(probe)?;
            let distance = x.checked_mul(x)?.checked_add(y.checked_mul(y)?)?;
            let middle = sides(a, b, arc.midpoint)?;
            if side.signum() == middle.signum()
                && distance.checked_sub(arc.radius_squared)?.numerator < 0
            {
                inside = !inside
            }
        }
    }
    Ok(inside)
}

fn cross(e: &Edge, f: &Edge) -> Result<bool> {
    let zero = Rational::integer(0);
    match (e.arc, f.arc) {
        (Some(a), Some(b)) => crate::board::nominal_predicates::arc_arc_within(a, b, zero),
        (Some(a), None) => arc_line_within(a, f.from, f.to, zero),
        (None, Some(a)) => arc_line_within(a, e.from, e.to, zero),
        (None, None) => segments_within(
            e.from,
            e.to,
            f.from,
            f.to,
            zero,
            DistanceBoundary::Inclusive,
        ),
    }
}

fn simple(edges: &[Edge]) -> Result<()> {
    use std::collections::{BTreeMap, BTreeSet};
    let invalid = GeometryError::InvalidPolygon;
    let mut graph = BTreeMap::<_, Vec<_>>::new();
    for e in edges {
        let a = (e.from.x, e.from.y);
        let b = (e.to.x, e.to.y);
        graph.entry(a).or_default().push(b);
        graph.entry(b).or_default().push(a);
    }
    if graph.values().any(|v| v.len() != 2) {
        return Err(invalid);
    }
    let mut pending = vec![*graph.keys().next().ok_or(invalid)?];
    let mut seen = BTreeSet::new();
    while let Some(v) = pending.pop() {
        if seen.insert(v) {
            pending.extend(&graph[&v]);
        }
    }
    if seen.len() != graph.len() {
        return Err(invalid);
    }
    for (i, e) in edges.iter().enumerate() {
        for f in &edges[i + 1..] {
            let shared = [e.from, e.to]
                .into_iter()
                .filter(|p| *p == f.from || *p == f.to)
                .count();
            if shared == 0 {
                if cross(e, f)? {
                    return Err(invalid);
                }
                continue;
            }
            match (e.arc, f.arc) {
                (None, None) => {
                    let beyond = |e: &Edge, p| {
                        if p == e.from || p == e.to {
                            return Ok(false);
                        }
                        crate::board::nominal_predicates::point_segment_within(
                            p,
                            e.from,
                            e.to,
                            Rational::integer(0),
                        )
                    };
                    if shared == 2
                        || beyond(e, f.from)?
                        || beyond(e, f.to)?
                        || beyond(f, e.from)?
                        || beyond(f, e.to)?
                    {
                        return Err(invalid);
                    }
                }
                (Some(arc), None) | (None, Some(arc)) => {
                    let line = if e.arc.is_some() { f } else { e };
                    // A chord and its cap share only their ends. Otherwise an
                    // adjacent line entirely outside the cap cannot cross it.
                    let cap = sides(arc.from, arc.to, arc.midpoint)?.signum();
                    if [line.from, line.to]
                        .into_iter()
                        .any(|p| sides(arc.from, arc.to, p).map_or(true, |v| v.signum() == cap))
                    {
                        return Err(GeometryError::UnresolvedPredicate);
                    }
                }
                (Some(a), Some(b)) => {
                    if shared != 2
                        || sides(a.from, a.to, a.midpoint)?.signum()
                            == sides(a.from, a.to, b.midpoint)?.signum()
                    {
                        return Err(GeometryError::UnresolvedPredicate);
                    }
                }
            }
        }
    }
    Ok(())
}

fn disjoint(a: &[Edge], b: &[Edge]) -> Result<bool> {
    for e in a {
        for f in b {
            if cross(e, f)? {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

fn certify(boundary: &PlacedBoundary) -> Result<(Vec<Edge>, Vec<Vec<Edge>>)> {
    let outer = edges(&boundary.outer)?;
    simple(&outer)?;
    let mut holes: Vec<Vec<Edge>> = Vec::new();
    for hole in &boundary.holes {
        let ring = edges(hole)?;
        simple(&ring)?;
        if !disjoint(&outer, &ring)? || !contains(&outer, ring[0].from)? {
            return Err(GeometryError::InvalidPolygon);
        }
        for other in &holes {
            if !disjoint(other, &ring)?
                || contains(other, ring[0].from)?
                || contains(&ring, other[0].from)?
            {
                return Err(GeometryError::InvalidPolygon);
            }
        }
        holes.push(ring);
    }
    Ok((outer, holes))
}

pub(super) fn certified(boundary: &PlacedBoundary) -> Result<()> {
    certify(boundary).map(|_| ())
}

fn relation(profile: &CertifiedPolygon, ring: &[Edge]) -> Result<(bool, bool)> {
    let points = &profile.source().vertices;
    for e in ring {
        if profile.contains(e.from)? {
            return Ok((true, false));
        }
        for (&from, &to) in points.iter().zip(points.iter().cycle().skip(1)) {
            if cross(
                e,
                &Edge {
                    from,
                    to,
                    arc: None,
                },
            )? {
                return Ok((true, false));
            }
        }
    }
    Ok((false, contains(ring, points[0])?))
}
pub(super) fn intersects(profile: &CertifiedPolygon, boundary: &PlacedBoundary) -> Result<bool> {
    let (outer, holes) = certify(boundary)?;
    let (touch, inside) = relation(profile, &outer)?;
    if touch {
        return Ok(true);
    }
    if !inside {
        return Ok(false);
    }
    for hole in &holes {
        let (touch, inside) = relation(profile, hole)?;
        if touch {
            return Ok(true);
        }
        if inside {
            return Ok(false);
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ir::geometry::Polygon, pool::FootprintFace};
    fn pt(x: i64, y: i64) -> Point {
        Point::new(x, y)
    }
    fn mark(g: G) -> PlacedStroke {
        PlacedStroke {
            uuid: uuid::Uuid::nil(),
            source: uuid::Uuid::nil(),
            width_nm: 1000,
            geometry: vec![g],
        }
    }
    fn square(x: i64, y: i64, w: i64) -> CertifiedPolygon {
        CertifiedPolygon::new(&Polygon::new(vec![
            pt(x, y),
            pt(x + w, y),
            pt(x + w, y + w),
            pt(x, y + w),
        ]))
        .unwrap()
    }
    #[test]
    fn authored_arc_courtyard_excludes_its_hole_and_follows_the_real_cap() {
        let (a, b, c, d) = (pt(0, 0), pt(200, 0), pt(200, 220), pt(0, 220));
        let mut boundary = PlacedBoundary {
            face: FootprintFace::Front,
            outer: vec![
                mark(G::Arc {
                    from: a,
                    midpoint: pt(100, -100),
                    to: b,
                }),
                mark(G::Line { from: b, to: c }),
                mark(G::Line { from: c, to: d }),
                mark(G::Line { from: d, to: a }),
            ],
            holes: vec![vec![mark(G::Circle {
                center: pt(100, 100),
                radius: 38,
                filled: false,
            })]],
        };
        assert!(!intersects(&square(100, 100, 2), &boundary).unwrap());
        assert!(intersects(&square(95, -90, 2), &boundary).unwrap());
        assert!(!intersects(&square(1, -95, 2), &boundary).unwrap());
        assert!(intersects(&square(136, 100, 4), &boundary).unwrap());
        boundary.holes[0][0] = mark(G::Circle {
            center: pt(400, 400),
            radius: 38,
            filled: false,
        });
        assert!(certified(&boundary).is_err());
    }
    #[test]
    fn unordered_oriented_edges_must_form_one_simple_ring() {
        let mut b = PlacedBoundary {
            face: FootprintFace::Front,
            outer: vec![
                mark(G::Rectangle {
                    from: pt(0, 0),
                    to: pt(5, 8),
                    filled: false,
                }),
                mark(G::Rectangle {
                    from: pt(10, 10),
                    to: pt(20, 20),
                    filled: false,
                }),
            ],
            holes: vec![],
        };
        assert!(certified(&b).is_err());
        b.outer = vec![mark(G::Polygon {
            outer: vec![pt(0, 0), pt(10, 10), pt(10, 0), pt(0, 10)],
            holes: vec![],
            filled: false,
        })];
        assert!(certified(&b).is_err());
    }
}
