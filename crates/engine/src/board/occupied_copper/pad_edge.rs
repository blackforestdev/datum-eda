//! Whether any of a placed pad's copper extends beyond the authored outline.
use super::*;

pub(crate) fn pad_escapes_outline(pad: &PlacedPad, outline: &CertifiedPolygon) -> Result<bool> {
    if let Some(polygon) = polygon_pad_boundary(pad)? {
        return polygon_escapes(&polygon, outline.source());
    }
    if !outline.contains(pad.position)? {
        validate_pad(pad)?;
        return Ok(true);
    }
    let vertices = &outline.source().vertices;
    let edges = vertices
        .iter()
        .copied()
        .zip(vertices.iter().copied().cycle().skip(1))
        .take(vertices.len());
    if pad.rotation.rem_euclid(90) == 45 && pad.shape != PadShape::Circle {
        for (a, b) in edges {
            if eighth_turn::segment_enters_pad(pad, a, b)? {
                return Ok(true);
            }
        }
        return Ok(false);
    }
    certify_pad(pad, |shape| {
        let corners = shape.vertices();
        for (a, b) in edges.clone() {
            let (a, b) = (point(a), point(b));
            if enters_core(a, b, shape)? {
                return Ok(true);
            }
            if shape.radius.numerator > 0 {
                for i in 0..4 {
                    if segment_pair(
                        a,
                        b,
                        corners[i],
                        corners[(i + 1) % 4],
                        shape.radius,
                        DistanceBoundary::Strict,
                    )? {
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    })
}

/// Intersect the open interior, so copper ending exactly at the outline does not cross it.
fn enters_core(a: P, b: P, shape: RoundedBox) -> Result<bool> {
    let (mut low, mut high) = (zero(), R::integer(1));
    for axis in 0..2 {
        let (min, max) = (shape.min[axis], shape.max[axis]);
        if !lt(min, max)? {
            return Ok(false);
        }
        let delta = b[axis].checked_sub(a[axis])?;
        if delta.numerator == 0 {
            if !lt(min, a[axis])? || !lt(a[axis], max)? {
                return Ok(false);
            }
        } else {
            let mut start = min.checked_sub(a[axis])?.checked_div(delta)?;
            let mut end = max.checked_sub(a[axis])?.checked_div(delta)?;
            if lt(end, start)? {
                std::mem::swap(&mut start, &mut end)
            }
            if lt(low, start)? {
                low = start
            }
            if lt(end, high)? {
                high = end
            }
        }
    }
    lt(low, high)
}

// Split each copper edge wherever it meets the profile. Classify each open interval
// inside the authored contour, including collinear runs and concave notches.
fn polygon_escapes(pad: &Polygon, outline: &Polygon) -> Result<bool> {
    let profile = polygon_vertices(outline)?;
    let copper = polygon_vertices(pad)?;
    let unit = R::integer(1);
    for i in 0..copper.len() {
        let start = copper[i];
        if !inside(start, &profile)? {
            return Ok(true);
        }
        let direction = sub(copper[(i + 1) % copper.len()], start)?;
        let axis = usize::from(direction[0].numerator == 0);
        let mut cuts = vec![zero(), unit];
        for j in 0..profile.len() {
            let a = profile[j];
            let b = profile[(j + 1) % profile.len()];
            let edge = sub(b, a)?;
            let offset = sub(a, start)?;
            let determinant = cross(direction, edge)?;
            if determinant.numerator == 0 {
                if cross(offset, direction)?.numerator == 0 {
                    for p in [a, b] {
                        cuts.push(
                            p[axis]
                                .checked_sub(start[axis])?
                                .checked_div(direction[axis])?,
                        );
                    }
                }
            } else {
                let v = cross(offset, direction)?.checked_div(determinant)?;
                if between(v, zero(), unit)? {
                    cuts.push(cross(offset, edge)?.checked_div(determinant)?)
                }
            }
        }
        // A comparison beyond the kernel's rational range is an unresolved predicate.
        let mut error = None;
        cuts.sort_by(|a, b| {
            a.compare(*b).unwrap_or_else(|e| {
                error = Some(e);
                Ordering::Equal
            })
        });
        if let Some(e) = error {
            return Err(e);
        }
        cuts.dedup();
        for pair in cuts.windows(2) {
            if lt(pair[0], zero())? || lt(unit, pair[1])? {
                continue;
            }
            let t = pair[0].checked_add(pair[1])?.checked_div(R::integer(2))?;
            let p = [
                start[0].checked_add(direction[0].checked_mul(t)?)?,
                start[1].checked_add(direction[1].checked_mul(t)?)?,
            ];
            if !inside(p, &profile)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}
