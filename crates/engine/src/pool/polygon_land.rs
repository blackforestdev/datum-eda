//! Copper described by a pad-local filled polygon with a contained electrical anchor.
use crate::{
    board::{
        nominal_geometry::{DistanceBoundary, GeometryError, Rational},
        nominal_predicates::point_segment_within_boundary,
        occupied_copper::{polygon_contains_point, validate_polygon},
    },
    ir::geometry::{Point, Polygon},
};
use serde::{Deserialize, Serialize};

/// The anchor lies at the land-local origin. Earlier native revisions used
/// a single diameter for a circular anchor.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LandAnchor {
    Circle { diameter_nm: i64 },
    Rect { size_nm: Point },
}

/// All vertices are relative to the electrical pad anchor, in nanometres.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PolygonLand {
    pub boundary: Polygon,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor_diameter_nm: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<LandAnchor>,
    /// The stored boundary is the authored path. Ink extends half this width on either side.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke_width_nm: Option<i64>,
}

impl PolygonLand {
    /// Return the same copper in the requested cardinal pose. The translation
    /// places its electrical anchor. Reflections act before rotation.
    pub fn oriented_boundary(
        &self,
        origin: Point,
        rotation: i32,
        back: bool,
    ) -> Result<Polygon, GeometryError> {
        self.validate()?;
        let vertices = self
            .boundary
            .vertices
            .iter()
            .map(|p| {
                let x = i128::from(p.x);
                let x = if back { -x } else { x };
                let y = i128::from(p.y);
                let (x, y) = match rotation.rem_euclid(360) {
                    0 => (x, y),
                    90 => (-y, x),
                    180 => (-x, -y),
                    270 => (y, -x),
                    _ => return Err(GeometryError::UnsupportedPadGeometry),
                };
                Ok(Point::new(
                    (x + i128::from(origin.x))
                        .try_into()
                        .map_err(|_| GeometryError::ArithmeticRange)?,
                    (y + i128::from(origin.y))
                        .try_into()
                        .map_err(|_| GeometryError::ArithmeticRange)?,
                ))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Polygon::new(vertices))
    }
    /// Transform the authored outline about its pad anchor using the same
    /// reflection and rotation as every other footprint feature.
    pub fn placed_boundary(
        &self,
        anchor: Point,
        package: &crate::board::PlacedPackage,
        back: bool,
    ) -> Result<Polygon, crate::error::EngineError> {
        use crate::error::EngineError;
        let origin =
            crate::substrate::component_pad_source::place_cardinal_point(anchor, package, back)?;
        self.oriented_boundary(origin, package.rotation, back)
            .map_err(|e| EngineError::Validation(format!("source polygon placement: {e:?}")))
    }

    /// The union of the polygon and its anchor equals the polygon only if the
    /// centre lies inside and no boundary edge enters the open anchor disk.
    pub fn validate(&self) -> Result<(), GeometryError> {
        validate_polygon(&self.boundary)?;
        let anchor = Point::new(0, 0);
        if self.stroke_width_nm.is_some_and(|w| w < 0)
            || !polygon_contains_point(&self.boundary, anchor)?
        {
            return Err(GeometryError::UnsupportedPadGeometry);
        }
        let diameter = match (self.anchor.as_ref().cloned(), self.anchor_diameter_nm) {
            (None, Some(d)) | (Some(LandAnchor::Circle { diameter_nm: d }), None) if d > 0 => d,
            (Some(LandAnchor::Rect { size_nm }), None) if size_nm.x > 0 && size_nm.y > 0 => {
                for (a, b) in self
                    .boundary
                    .vertices
                    .iter()
                    .zip(self.boundary.vertices.iter().cycle().skip(1))
                {
                    if enters_rect(*a, *b, size_nm)? {
                        return Err(GeometryError::UnsupportedPadGeometry);
                    }
                }
                return Ok(());
            }
            _ => return Err(GeometryError::UnsupportedPadGeometry),
        };
        let radius = Rational::new(i128::from(diameter), 2)?;
        let points = &self.boundary.vertices;
        for (a, b) in points.iter().zip(points.iter().cycle().skip(1)) {
            if point_segment_within_boundary(anchor, *a, *b, radius, DistanceBoundary::Strict)? {
                return Err(GeometryError::UnsupportedPadGeometry);
            }
        }
        Ok(())
    }
}

/// Clip the edge to the *open* interior of the centered anchor rectangle.
/// Doubled coordinates retain half-nanometre sides. Touching a side is allowed.
fn enters_rect(a: Point, b: Point, size: Point) -> Result<bool, GeometryError> {
    use std::cmp::Ordering;
    let mut start = Rational::integer(0);
    let mut end = Rational::integer(1);
    for (from, to, span) in [(a.x, b.x, size.x), (a.y, b.y, size.y)] {
        let from = 2 * i128::from(from);
        let delta = 2 * i128::from(to) - from;
        let extent = i128::from(span);
        if delta == 0 {
            if from.abs() >= extent {
                return Ok(false);
            }
            continue;
        }
        let mut low = Rational::new(-extent - from, delta)?;
        let mut high = Rational::new(extent - from, delta)?;
        if delta < 0 {
            std::mem::swap(&mut low, &mut high);
        }
        if start.compare(low)? == Ordering::Less {
            start = low;
        }
        if end.compare(high)? == Ordering::Greater {
            end = high;
        }
    }
    Ok(start.compare(end)? == Ordering::Less)
}
