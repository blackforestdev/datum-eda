//! Bounds for the exact screen glyph or projected strokes drawn for a placed RefDes.
use super::*;

pub(super) fn bounds(
    quads: &[Quad],
    runs: &[TextRun],
    clip: RectPx,
    text_scale: f32,
) -> Option<RectPx> {
    envelope(quads, runs, text_scale)?.intersect(clip)
}

fn envelope(quads: &[Quad], runs: &[TextRun], text_scale: f32) -> Option<RectPx> {
    let mut left = f32::INFINITY;
    let mut top = f32::INFINITY;
    let mut right = f32::NEG_INFINITY;
    let mut bottom = f32::NEG_INFINITY;
    let mut include = |x: f32, y: f32| {
        left = left.min(x);
        right = right.max(x);
        top = top.min(y);
        bottom = bottom.max(y);
    };
    for quad in quads {
        for (x, y) in quad.points {
            include(x, y);
        }
    }
    for run in runs {
        let size = run.surface_font_size(text_scale);
        let width = measured_text_run_width_px(&run.text, size, run.face).ok()?;
        include(run.x, run.y);
        let (dx, dy) = run.rotation.offset(width, size * 1.22);
        include(run.x + dx, run.y + dy);
    }
    (right > left && bottom > top).then_some(RectPx {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    })
}

/// Paint behind both atlas glyphs and polygon/stroke references. Only the
/// visible field frame participates in picking; the tether is an overlay.
pub(super) fn draw_selected(
    out: &mut Vec<Quad>,
    glyph_start: usize,
    runs: &[TextRun],
    origin: (f32, f32),
    viewport: RectPx,
    text_scale: f32,
) -> Option<RectPx> {
    let glyph_quads = &out[glyph_start..];
    // Component text is emitted as either one shaped run or a set of strokes.
    let ink = if let Some(run) = runs.first() {
        crate::text_metrics::component_run_ink_bounds(run, run.surface_font_size(text_scale))
            .or_else(|| envelope(glyph_quads, runs, text_scale))?
    } else {
        envelope(glyph_quads, &[], text_scale)?
    };
    let padding = (ink.width.min(ink.height) * 0.22).clamp(3.0, 14.0);
    let frame = inset_rect(ink, -padding, -padding, -padding, -padding);
    let center = (frame.x + frame.width * 0.5, frame.y + frame.height * 0.5);
    let before = out.len();
    let accent = design_tokens::content::SELECTION;
    draw_tether(out, origin, center, viewport);
    push_projected_ellipse(
        out,
        RectPx {
            x: origin.0 - 2.4,
            y: origin.1 - 2.4,
            width: 4.8,
            height: 4.8,
        },
        accent,
        16,
    );
    let visible = frame.intersect(viewport);
    if visible.is_some() {
        let radius = (padding * 0.8).clamp(3., 8.);
        for (rect, r, color) in [
            (frame, radius, accent),
            (
                inset_rect(frame, 1.2, 1.2, 1.2, 1.2),
                radius - 1.2,
                design_tokens::chrome::ACCENT_TINT,
            ),
        ] {
            let points = crate::global_preferences_primitives::rounded_rect_points(rect, r);
            for edge in points[1..].windows(2) {
                push_projected_triangle(out, points[0], edge[0], edge[1], color);
            }
        }
    }
    let overlay_count = out.len() - before;
    out[glyph_start..].rotate_right(overlay_count);
    visible
}

/// Limit dash generation to the visible span, including when zoom places
/// one or both endpoints far outside the pane. The field fill covers its end.
fn draw_tether(out: &mut Vec<Quad>, origin: (f32, f32), end: (f32, f32), clip: RectPx) {
    let (x, y) = (f64::from(origin.0), f64::from(origin.1));
    let (dx, dy) = (f64::from(end.0) - x, f64::from(end.1) - y);
    let length = dx.hypot(dy);
    if length < 1. || !length.is_finite() {
        return;
    }
    let (ux, uy) = (dx / length, dy / length);
    let (mut enter, mut exit) = (0_f64, length);
    for (start, unit, min, max) in [
        (x, ux, clip.x, clip.x + clip.width),
        (y, uy, clip.y, clip.y + clip.height),
    ] {
        let (min, max) = (f64::from(min) - 1., f64::from(max) + 1.);
        if unit == 0. {
            if start < min || start > max {
                return;
            }
        } else {
            let (a, b) = ((min - start) / unit, (max - start) / unit);
            enter = enter.max(a.min(b));
            exit = exit.min(a.max(b));
        }
    }
    if exit <= enter {
        return;
    }
    let point = |offset: f64| {
        (
            (x + ux * enter + ux * offset) as f32,
            (y + uy * enter + uy * offset) as f32,
        )
    };
    let span = exit - enter;
    let mut at = -enter.rem_euclid(7.);
    while at < span {
        if at + 4. > 0. {
            native_selection_overlay::push_screen_line(
                out,
                point(at.max(0.)),
                point((at + 4.).min(span)),
                design_tokens::content::SELECTION,
                1.2,
            );
        }
        at += 7.;
    }
}

#[cfg(test)]
#[path = "placed_reference_tests.rs"]
mod tests;
