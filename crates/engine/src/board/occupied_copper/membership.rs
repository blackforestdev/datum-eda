//! Exact point membership for occupied lands and vias.
use super::*;
fn box_contains_point(shape: RoundedBox, p: Point) -> Result<bool> {
    let p = point(p);
    let closest = [
        max(
            shape.min[0],
            if lt(shape.max[0], p[0])? {
                shape.max[0]
            } else {
                p[0]
            },
        )?,
        max(
            shape.min[1],
            if lt(shape.max[1], p[1])? {
                shape.max[1]
            } else {
                p[1]
            },
        )?,
    ];
    Ok(
        norm(sub(p, closest)?)?.compare(shape.radius.square()?)? != Ordering::Greater
            && norm(sub(p, shape.center)?)?.compare(shape.hole.square()?)? != Ordering::Less,
    )
}
pub fn pad_contains_point(pad: &PlacedPad, p: Point) -> Result<bool> {
    if let Some(polygon) = polygon_pad_boundary(pad)? {
        return polygon_contains_point(&polygon, p);
    }
    if let PadShape::ChamferedRoundRect(chamfer) = &pad.shape
        && chamfer.has_cut()
        && pad.rotation.rem_euclid(90) == 0
    {
        chamfer.validate(pad.width, pad.height, pad.roundrect_rratio_ppm)?;
        let dx = i128::from(p.x) - i128::from(pad.position.x);
        let dy = i128::from(p.y) - i128::from(pad.position.y);
        let (x, y) = match pad.rotation.rem_euclid(360) {
            0 => (dx, dy),
            90 => (dy, -dx),
            180 => (-dx, -dy),
            _ => (-dy, dx),
        };
        let mut base = pad.clone();
        let bevel = chamfer.bevel_contains(pad.width, pad.height, x, y);
        base.shape = if bevel.is_some() {
            PadShape::Rect
        } else {
            PadShape::RoundRect
        };
        // The enclosing shape also validates and subtracts the centered bore.
        return Ok(box_contains_point(RoundedBox::pad(&base)?, p)? && bevel.unwrap_or(true));
    }
    if pad.shape != PadShape::Circle && pad.rotation.rem_euclid(90) == 45 {
        return eighth_turn::contains(pad, p);
    }
    certify_pad(pad, |shape| box_contains_point(shape, p))
}
pub fn via_contains_point(via: &Via, p: Point) -> Result<bool> {
    box_contains_point(RoundedBox::via(via)?, p)
}
