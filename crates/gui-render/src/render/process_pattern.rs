//! Presentation of resolved PCB apertures using the Library Study L-D patterns.
use super::*;

type Point = (f32, f32);
fn edges(ring: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    ring.iter()
        .copied()
        .zip(ring.iter().copied().cycle().skip(1))
}

pub(crate) fn paint_process_outline(
    out: &mut impl Output<Quad>,
    ring: &[Point],
    kind: PadProcessLayerKind,
    color: [f32; 3],
) {
    let Some(&(cx, cy)) = ring.first() else {
        return;
    };
    let (ox, oy) = (f64::from(cx), f64::from(cy));
    let mut perimeter = 0.;
    let mut twice_area = 0.;
    for ((ax, ay), (bx, by)) in edges(ring) {
        let (x1, y1) = (f64::from(ax) - ox, f64::from(ay) - oy);
        let (x2, y2) = (f64::from(bx) - ox, f64::from(by) - oy);
        perimeter += (x2 - x1).hypot(y2 - y1);
        twice_area += x1 * y2 - x2 * y1;
    }
    if twice_area == 0. || !perimeter.is_finite() {
        return;
    }
    // Scale the pattern to the aperture so small and elongated lands retain
    // visible gaps. The perimeter bound limits subdivisions on slender paths.
    let size = twice_area.abs() / perimeter;
    match kind {
        PadProcessLayerKind::Mask => paint_dashed_boundary(out, ring, size, perimeter, color),
        PadProcessLayerKind::Paste => paint_hatch(out, ring, (ox, oy), size, perimeter, color),
    }
}

fn paint_dashed_boundary(
    out: &mut impl Output<Quad>,
    ring: &[Point],
    size: f64,
    perimeter: f64,
    color: [f32; 3],
) {
    let cycles = (perimeter / (0.7 * size)).round().clamp(4., 64.);
    let period = perimeter / cycles;
    let mut distance = 0.;
    for ((ax, ay), (bx, by)) in edges(ring) {
        let (x, y) = (f64::from(ax), f64::from(ay));
        let (dx, dy) = (f64::from(bx) - x, f64::from(by) - y);
        let length = dx.hypot(dy);
        if length == 0. {
            continue;
        }
        let point = |along: f64, side: f64| {
            let inset = side * size * 0.06;
            (
                (x + (along * dx - inset * dy) / length) as f32,
                (y + (along * dy + inset * dx) / length) as f32,
            )
        };
        // Carry the dash phase across every vertex, including the
        // narrow arc segments of a rounded rectangle.
        for i in (distance / period).floor() as i32..((distance + length) / period).ceil() as i32 {
            let start = f64::from(i) * period - distance;
            let a = start.max(0.);
            let b = (start + period * 0.62).min(length);
            if b > a {
                push_world_quad(
                    out,
                    &[point(a, 1.), point(b, 1.), point(b, -1.), point(a, -1.)],
                    color,
                );
            }
        }
        distance += length;
    }
}

fn paint_hatch(
    out: &mut impl Output<Quad>,
    ring: &[Point],
    (ox, oy): (f64, f64),
    size: f64,
    perimeter: f64,
    color: [f32; 3],
) {
    let pitch = (size * 0.8).max(perimeter / 64.);
    // The shear maps the 45-degree hatch to horizontal bands. Clip
    // each band against both edges of each interior trapezoid, then
    // undo the shear. Concave notches stay empty even at stripe ends.
    world_polygon::scanline_trapezoids(
        out,
        &[ring],
        |&(x, y)| {
            let x = f64::from(x) - ox;
            (x, f64::from(y) - oy + x)
        },
        |out, [lo_left, lo_right, hi_right, hi_left]| {
            let (low, high) = (lo_left.1, hi_left.1);
            let edge_point = |y: f64, a: f64, b: f64| {
                let x = a + (b - a) * ((y - low) / (high - low));
                ((ox + x) as f32, (oy + y - x) as f32)
            };
            for i in (low / pitch).floor() as i32..(high / pitch).ceil() as i32 {
                let start = f64::from(i) * pitch;
                let a = start.max(low);
                let b = (start + pitch * 0.22).min(high);
                if b > a {
                    push_world_quad(
                        out,
                        &[
                            edge_point(a, lo_left.0, hi_left.0),
                            edge_point(a, lo_right.0, hi_right.0),
                            edge_point(b, lo_right.0, hi_right.0),
                            edge_point(b, lo_left.0, hi_left.0),
                        ],
                        color,
                    );
                }
            }
        },
    );
}

#[cfg(test)]
#[path = "process_pattern_tests.rs"]
mod tests;
