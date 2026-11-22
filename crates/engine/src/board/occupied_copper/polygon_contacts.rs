//! Exact contact queries for occupied polygons and pad or via copper.
use super::*;

pub fn pad_polygon_within(
    pad: &PlacedPad,
    polygon: &Polygon,
    extra: i64,
    boundary: DistanceBoundary,
) -> Result<bool> {
    if let Some(land) = polygon_pad_boundary(pad)? {
        return polygons_within(&land, polygon, extra, boundary);
    }
    certify_pad(pad, |shape| polygon_box(polygon, shape, extra, boundary))
}
pub fn via_polygon_within(
    via: &Via,
    polygon: &Polygon,
    extra: i64,
    boundary: DistanceBoundary,
) -> Result<bool> {
    polygon_box(polygon, RoundedBox::via(via)?, extra, boundary)
}
pub fn polygons_within(
    a: &Polygon,
    b: &Polygon,
    extra: i64,
    boundary: DistanceBoundary,
) -> Result<bool> {
    if extra < 0 {
        return Err(GeometryError::InvalidWidth);
    }
    if extra == 0 && boundary == DistanceBoundary::Strict {
        return Err(GeometryError::UnresolvedPredicate);
    }
    let a = polygon_vertices(a)?;
    let b = polygon_vertices(b)?;
    vertices_within(&a, &b, extra, boundary)
}
