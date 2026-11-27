//! Native drawing primitives projected through the shared library camera.
use super::*;
use datum_gui_protocol::library_browser::acquisition::FootprintOutline;

pub(super) fn render(paths: &[FootprintOutline], projection: &Projection, quads: &mut Vec<Quad>) {
    use design_tokens::content;
    for path in paths {
        if matches!(path.layer, "F.Cu pour keepout" | "B.Cu pour keepout") {
            keepout_outline(&path.points, projection, quads);
            continue;
        }
        let color = match path.layer {
            "F.SilkS" => content::SILK_TOP,
            "B.SilkS" => content::SILK_BOTTOM,
            "PlacementBoundary,Top" | "PlacementBoundary,Bot" => content::LOCK_ANCHOR,
            "F.Fab" | "B.Fab" => design_tokens::chrome::TEXT_SECONDARY,
            _ => TEXT_MUTED,
        };
        if matches!(
            path.layer,
            "PlacementBoundary,Top" | "PlacementBoundary,Bot"
        ) {
            push_dashed_polyline_segments(quads, &path.points, projection, color, 1., 4., 3.);
        } else {
            if path.filled {
                push_polygon_fill(quads, &path.points, projection, color);
            }
            push_polyline_segments(
                quads,
                &path.points,
                projection,
                color,
                projection.world_length_to_px(path.width).max(1.),
            );
        }
    }
}

/// A narrow crosshatched boundary leaves copper and pad numbers visible.
fn keepout_outline(
    points: &[datum_gui_protocol::PointNm],
    projection: &Projection,
    quads: &mut Vec<Quad>,
) {
    let color = design_tokens::content::KEEPOUT;
    push_polyline_segments(quads, points, projection, color, 1.);
    let view = projection.viewport;
    // Step along the dominant projected axis so zoomed, off-screen edges
    // only generate hatches within the visible extent.
    for pair in points.windows(2) {
        let a = projection.project_point(pair[0]);
        let b = projection.project_point(pair[1]);
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let length = dx.hypot(dy);
        if !length.is_finite() || length == 0. {
            continue;
        }
        let horizontal = dx.abs() >= dy.abs();
        let (from, to, start, end) = if horizontal {
            (a.0, b.0, view.x, view.x + view.width)
        } else {
            (a.1, b.1, view.y, view.y + view.height)
        };
        let speed = (to - from).abs() / length;
        let mut at = from.min(to).max(start) + 3. * speed;
        let end = from.max(to).min(end);
        while at + 2. * speed <= end {
            let fraction = (at - from) / (to - from);
            let (x, y) = (a.0 + fraction * dx, a.1 + fraction * dy);
            at += 9. * speed;
            if x < view.x - 2.
                || y < view.y - 2.
                || x > view.x + view.width + 2.
                || y > view.y + view.height + 2.
            {
                continue;
            }
            for d in [-2., 2.] {
                if let Some(quad) = projected_cap_quad((x - 2., y - d), (x + 2., y + d), 1., 6.) {
                    push_projected_quad(quads, &quad, color);
                }
            }
        }
    }
}
