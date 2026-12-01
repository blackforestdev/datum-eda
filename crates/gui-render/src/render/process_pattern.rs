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
        PadProcessLayerKind::Paste => {
            paint_hatch(out, ring, (ox, oy), size, perimeter, color);
            paint_paste_perimeter(out, ring, size * 0.046, color);
        }
    }
}

fn paint_dashed_boundary(
    out: &mut impl Output<Quad>,
    ring: &[Point],
    size: f64,
    perimeter: f64,
    color: [f32; 3],
) {
    // At L-D's 90 × 40 mask proportion, this gives a 2-unit stroke
    // and a 9-unit dash cycle (6 drawn, 3 clear).
    let cycles = (perimeter / (0.325 * size)).round().clamp(4., 256.);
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
            let inset = side * size * 0.036;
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
            let b = (start + period * (2. / 3.)).min(length);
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
    // Six units normal to the diagonal on the study's 80 × 30 paste
    // aperture. The shear below measures the period along the y axis.
    let pitch = (size * 0.275 * std::f64::consts::SQRT_2).max(perimeter / 256.);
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
                let b = (start + pitch / 6.).min(high);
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

/// Paint the fine border on the inside of the true aperture. Scanning in
/// both directions covers horizontal edges and vertical edges alike. Each
/// strip lies inside a filled trapezoid, even at re-entrant corners.
fn paint_paste_perimeter(out: &mut impl Output<Quad>, ring: &[Point], width: f64, color: [f32; 3]) {
    for transpose in [false, true] {
        let axes = |(x, y)| if transpose { (y, x) } else { (x, y) };
        world_polygon::scanline_trapezoids(
            out,
            &[ring],
            |&(x, y)| axes((x as f64, y as f64)),
            |out, [a, b, c, d]| {
                for (low, high, direction) in [(a, d, 1.), (b, c, -1.)] {
                    let dx = high.0 - low.0;
                    let dy = high.1 - low.1;
                    // Stroke each edge in the direction closest to its normal.
                    if dx.abs() > dy {
                        continue;
                    }
                    let inset = width * dx.hypot(dy) / dy;
                    let inset_lo = direction * inset.min(b.0 - a.0);
                    let inset_hi = direction * inset.min(c.0 - d.0);
                    let quad = [
                        low,
                        (low.0 + inset_lo, low.1),
                        (high.0 + inset_hi, high.1),
                        high,
                    ];
                    let points = quad.map(|p| {
                        let (x, y) = axes(p);
                        (x as f32, y as f32)
                    });
                    push_world_quad(out, &points, color);
                }
            },
        );
    }
}

#[cfg(test)]
#[path = "process_pattern_tests.rs"]
mod tests;
