//! Source courtyard artwork may have two unjoined ends. Keep these coordinates
//! available for selection and placed-board checks without creating an area.
use super::{FootprintCurve, FootprintDrawing, FootprintDrawingLayer};
use crate::{
    board::{
        nominal_geometry::{DistanceBoundary, Rational},
        nominal_predicates::point_segment_within,
        track_contact::segments_within,
    },
    ir::geometry::Point,
};
use std::collections::BTreeMap;
use uuid::Uuid;

#[derive(Debug, PartialEq, Eq)]
pub struct OpenCourtyard {
    pub layer: FootprintDrawingLayer,
    pub ends: [Point; 2],
    pub end_strokes: [Uuid; 2],
}

impl OpenCourtyard {
    pub fn placed(
        &self,
        package: &crate::board::PlacedPackage,
        stackup: &crate::board::Stackup,
    ) -> Result<Self, crate::error::EngineError> {
        use crate::error::EngineError::Validation;
        use FootprintDrawingLayer::{BackCourtyard, FrontCourtyard};
        let mut copper = stackup
            .layers
            .iter()
            .filter(|l| l.layer_type == crate::board::StackupLayerType::Copper);
        let front = copper.next().ok_or_else(|| {
            Validation("courtyard placement lacks an exterior board layer".into())
        })?;
        let back = package.layer != front.id;
        if back && copper.last().is_none_or(|l| l.id != package.layer) {
            return Err(Validation(
                "courtyard placement lies outside board faces".into(),
            ));
        }
        let place =
            |p| crate::substrate::component_pad_source::place_cardinal_point(p, package, back);
        Ok(Self {
            layer: if back ^ (self.layer == BackCourtyard) {
                BackCourtyard
            } else {
                FrontCourtyard
            },
            ends: [place(self.ends[0])?, place(self.ends[1])?],
            end_strokes: self.end_strokes,
        })
    }

    pub fn message(&self) -> String {
        let face = if self.layer == FootprintDrawingLayer::FrontCourtyard {
            "F.CrtYd"
        } else {
            "B.CrtYd"
        };
        let [a, b] = self.ends;
        format!(
            "source-courtyard-open: {face} endpoints ({}, {}) and ({}, {}) nm are unjoined. Courtyard clearance is unresolved.",
            a.x, a.y, b.x, b.y
        )
    }
}

/// Recognize one non-self-intersecting chain of source strokes. A
/// disconnected ring can have no degree-one vertices of its own, so the walk
/// must consume every edge as well as ending at the second endpoint.
pub fn open_source_courtyard(
    drawings: &[FootprintDrawing],
    layer: FootprintDrawingLayer,
) -> Option<OpenCourtyard> {
    if !matches!(
        layer,
        FootprintDrawingLayer::FrontCourtyard | FootprintDrawingLayer::BackCourtyard
    ) {
        return None;
    }
    let mut neighbors = BTreeMap::new();
    let mut strokes = Vec::new();
    let mut cap = None;
    for drawing in drawings.iter().filter(|d| d.layer == layer) {
        let (from, to) = match drawing.curve {
            FootprintCurve::Line { from, to } => (from, to),
            FootprintCurve::Arc { from, midpoint, to } if cap.is_none() => {
                crate::board::nominal_geometry::CertifiedArc::new(from, midpoint, to).ok()?;
                cap = Some((strokes.len(), midpoint));
                (from, to)
            }
            _ => return None,
        };
        if from == to {
            return None;
        }
        let index = strokes.len();
        for (p, q) in [(from, to), (to, from)] {
            let entries = neighbors.entry((p.x, p.y)).or_insert_with(Vec::new);
            entries.push((index, q));
            if entries.len() > 2 {
                return None;
            }
        }
        strokes.push(drawing);
    }
    let mut ends = neighbors.iter().filter(|(_, v)| v.len() == 1);
    let (&(x, y), first) = ends.next()?;
    let (&(x2, y2), last) = ends.next()?;
    if ends.next().is_some() {
        return None;
    }
    let start = Point::new(x, y);
    let end = Point::new(x2, y2);
    let mut chain = vec![start];
    let mut stroke_order = Vec::new();
    let mut previous = None;
    let mut at = start;
    while at != end {
        let &(index, next) = neighbors
            .get(&(at.x, at.y))?
            .iter()
            .find(|(i, _)| Some(*i) != previous)?;
        previous = Some(index);
        chain.push(next);
        stroke_order.push(index);
        at = next;
    }
    if chain.len() != strokes.len() + 1 {
        return None;
    }
    let zero = Rational::integer(0);
    for (i, edge) in chain.windows(2).enumerate() {
        let [a, b] = [edge[0], edge[1]];
        for (j, other) in chain.windows(2).enumerate().skip(i + 1) {
            let [c, d] = [other[0], other[1]];
            if let Some((arc, midpoint)) = cap {
                let pair = if stroke_order[i] == arc {
                    Some((a, b, c, d))
                } else if stroke_order[j] == arc {
                    Some((c, d, a, b))
                } else {
                    None
                };
                if let Some((from, to, l0, l1)) = pair {
                    if !line_outside_cap(from, midpoint, to, l0, l1)? {
                        return None;
                    }
                    continue;
                }
            }
            let overlap = if j == i + 1 {
                point_segment_within(d, a, b, zero).ok()?
                    || point_segment_within(a, c, d, zero).ok()?
            } else {
                segments_within(a, b, c, d, zero, DistanceBoundary::Inclusive).ok()?
            };
            if overlap {
                return None;
            }
        }
    }
    Some(OpenCourtyard {
        layer,
        ends: [start, end],
        end_strokes: [strokes[first[0].0].uuid, strokes[last[0].0].uuid],
    })
}

// A circular arc between distinct ends lies wholly on its midpoint's side
// of the chord, except for the ends themselves. A line in the opposite
// half-plane can therefore meet it only at one of those two points.
fn line_outside_cap(from: Point, midpoint: Point, to: Point, a: Point, b: Point) -> Option<bool> {
    let side = |p: Point| {
        let dx = i128::from(to.x) - i128::from(from.x);
        let dy = i128::from(to.y) - i128::from(from.y);
        dx.checked_mul(i128::from(p.y) - i128::from(from.y))?
            .checked_sub(dy.checked_mul(i128::from(p.x) - i128::from(from.x))?)
            .map(i128::signum)
    };
    let inside = side(midpoint)?;
    if inside == 0 || side(a)? == inside || side(b)? == inside {
        return Some(false);
    }
    for end in [from, to] {
        if end != a && end != b && point_segment_within(end, a, b, Rational::integer(0)).ok()? {
            return Some(false);
        }
    }
    Some(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use FootprintDrawingLayer::FrontCourtyard;

    fn strokes(coords: &[(i64, i64)]) -> Vec<FootprintDrawing> {
        coords
            .windows(2)
            .map(|v| FootprintDrawing {
                render_intent: None,
                emit_to_fabrication: None,
                uuid: Uuid::new_v4(),
                layer: FrontCourtyard,
                width: 50_000,
                curve: FootprintCurve::Line {
                    from: Point::new(v[0].0, v[0].1),
                    to: Point::new(v[1].0, v[1].1),
                },
            })
            .collect()
    }

    #[test]
    fn open_source_retains_two_original_ends_and_rejects_ambiguous_paths() {
        let mut drawing = strokes(&[(0, 0), (10, 0), (10, 10), (0, 10), (0, 1)]);
        drawing.swap(0, 2);
        let result = open_source_courtyard(&drawing, FrontCourtyard).unwrap();
        assert_eq!(result.ends, [Point::new(0, 0), Point::new(0, 1)]);
        assert_eq!(result.end_strokes, [drawing[2].uuid, drawing[3].uuid]);
        assert!(open_source_courtyard(&drawing, FootprintDrawingLayer::BackCourtyard).is_none());
        for path in [
            vec![(0, 0), (10, 0), (10, 10), (0, 10), (0, 0)],
            vec![(0, 0), (10, 0), (5, 0)],
            vec![(0, 0), (10, 0), (10, 10), (3, 0)],
            vec![(0, 0), (10, 10), (0, 10), (10, 0)],
        ] {
            assert!(open_source_courtyard(&strokes(&path), FrontCourtyard).is_none());
        }
        drawing.extend(strokes(&[(50, 50), (60, 50), (50, 60), (50, 50)]));
        assert!(open_source_courtyard(&drawing, FrontCourtyard).is_none());
    }
}
