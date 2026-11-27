//! Compare an authored profile segment with the strict interior of an odd
//! eighth-turn pad in its own coordinate system.
use super::*;

pub(in crate::board::occupied_copper) fn enters(
    pad: &PlacedPad,
    start: Point,
    end: Point,
) -> Result<bool> {
    let shape = shape(pad)?;
    let a = local(pad, point(start))?;
    let b = local(pad, point(end))?;
    let rounded = shape.radius.numerator > 0;
    let (mut low, mut high) = (Q::rational(zero()), Q::rational(R::integer(1)));
    let mut meets_core = true;
    for axis in 0..2 {
        let min = Q::rational(shape.min[axis]);
        let max = Q::rational(shape.max[axis]);
        let delta = b[axis].sub(a[axis])?;
        if delta.sign()? == 0 {
            let lower = a[axis].compare(min)?;
            let upper = a[axis].compare(max)?;
            if lower.is_lt() || upper.is_gt() || (!rounded && (lower.is_eq() || upper.is_eq())) {
                meets_core = false;
                break;
            }
        } else {
            let mut first = min.sub(a[axis])?.div(delta)?;
            let mut last = max.sub(a[axis])?.div(delta)?;
            if first.compare(last)?.is_gt() {
                std::mem::swap(&mut first, &mut last);
            }
            if first.compare(low)?.is_gt() {
                low = first;
            }
            if last.compare(high)?.is_lt() {
                high = last;
            }
        }
    }
    let overlap = low.compare(high)?;
    if meets_core && (overlap.is_lt() || (rounded && overlap.is_eq())) {
        return Ok(true);
    }
    if rounded {
        let radius_squared = Q::rational(shape.radius.square()?);
        for end in [a, b] {
            if distance_box(end, shape)?.compare(radius_squared)?.is_lt() {
                return Ok(true);
            }
        }
        for corner in shape.vertices() {
            if point_segment(
                rational_point(corner),
                a,
                b,
                shape.radius,
                DistanceBoundary::Strict,
            )? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}
