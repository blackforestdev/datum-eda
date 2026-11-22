//! Copper described by a pad-local filled polygon with a contained circular anchor.
use crate::{
    board::{
        nominal_geometry::{DistanceBoundary, GeometryError, Rational},
        nominal_predicates::point_segment_within_boundary,
        occupied_copper::{polygon_contains_point, validate_polygon},
    },
    ir::geometry::{Point, Polygon},
};
use serde::{Deserialize, Serialize};

/// All vertices are relative to the electrical pad anchor, in nanometres.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PolygonLand {
    pub boundary: Polygon,
    pub anchor_diameter_nm: i64,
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
        if self.anchor_diameter_nm <= 0 || !polygon_contains_point(&self.boundary, anchor)? {
            return Err(GeometryError::UnsupportedPadGeometry);
        }
        let radius = Rational::new(i128::from(self.anchor_diameter_nm), 2)?;
        let points = &self.boundary.vertices;
        for (a, b) in points.iter().zip(points.iter().cycle().skip(1)) {
            if point_segment_within_boundary(anchor, *a, *b, radius, DistanceBoundary::Strict)? {
                return Err(GeometryError::UnsupportedPadGeometry);
            }
        }
        Ok(())
    }
}
