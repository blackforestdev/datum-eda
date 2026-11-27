//! Pad-local orientation in whole degrees, in footprint coordinates.
use crate::{error::EngineError, ir::geometry::Point};

pub fn board_angle(placement: i32, local: i32, back: bool) -> i32 {
    if local.rem_euclid(360) == 0 {
        return placement;
    }
    let local = local.rem_euclid(360);
    (placement.rem_euclid(360) + if back { -local } else { local }).rem_euclid(360)
}

pub(crate) fn is_zero(angle: &i32) -> bool {
    *angle == 0
}

pub(crate) fn rotate_offset(point: Point, angle: i32) -> Result<Point, EngineError> {
    if point == Point::zero() {
        return Ok(point);
    }
    let neg = |v: i64| {
        v.checked_neg().ok_or_else(|| {
            EngineError::Validation("rotated offset exceeds native coordinates".into())
        })
    };
    match angle.rem_euclid(360) {
        0 => Ok(point),
        90 => Ok(Point::new(neg(point.y)?, point.x)),
        180 => Ok(Point::new(neg(point.x)?, neg(point.y)?)),
        270 => Ok(Point::new(point.y, neg(point.x)?)),
        _ => Err(EngineError::Validation(
            "offset needs exact transformed coordinates for this angle".into(),
        )),
    }
}
