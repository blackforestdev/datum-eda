//! Outward-rounded text ink and stroke envelopes in sheet coordinates.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Bounds {
    pub(super) min: [i128; 2],
    pub(super) max: [i128; 2],
}

impl Bounds {
    pub(super) fn point(point: PointNm) -> [i128; 2] {
        [point.x.into(), point.y.into()]
    }

    pub(super) fn stroke(a: PointNm, b: PointNm, radius: i128) -> Self {
        let (a, b) = (Self::point(a), Self::point(b));
        Self {
            min: std::array::from_fn(|i| a[i].min(b[i]) - radius),
            max: std::array::from_fn(|i| a[i].max(b[i]) + radius),
        }
    }

    fn include(&mut self, other: Self) {
        for i in 0..2 {
            self.min[i] = self.min[i].min(other.min[i]);
            self.max[i] = self.max[i].max(other.max[i]);
        }
    }

    pub(super) fn overlaps(self, other: Self) -> bool {
        (0..2).all(|i| self.min[i] < other.max[i] && other.min[i] < self.max[i])
    }

    pub(super) fn shift(&mut self, axis: usize, by: i128) {
        self.min[axis] += by;
        self.max[axis] += by;
    }
}

pub(super) fn radius(width: i64) -> i128 {
    (i128::from(width).abs() + 1) / 2
}

pub(super) fn ink_bounds(geometry: &BoardTextGeometryPrimitive) -> Option<Bounds> {
    let mut bounds: Option<Bounds> = None;
    let mut include = |next| match &mut bounds {
        Some(bounds) => bounds.include(next),
        None => bounds = Some(next),
    };
    if let Some(points) = crate::selection_geometry_catalog::layout_polygon(geometry) {
        for point in points {
            let floor = point.map(|v| v.numerator.div_euclid(v.denominator));
            let ceil = std::array::from_fn(|i| {
                floor[i] + i128::from(point[i].numerator.rem_euclid(point[i].denominator) != 0)
            });
            include(Bounds {
                min: floor,
                max: ceil,
            });
        }
    }
    for fill in &geometry.fills {
        for &point in fill.outer.iter().chain(fill.holes.iter().flatten()) {
            include(Bounds::stroke(point, point, 0));
        }
    }
    for stroke in &geometry.strokes {
        include(Bounds::stroke(
            stroke.from,
            stroke.to,
            radius(stroke.width_nm),
        ));
    }
    bounds
}
