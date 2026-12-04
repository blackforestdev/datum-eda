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
    let before = out.len();
    let visible =
        crate::native_selection_overlay::owned_field_frame::draw(out, ink, origin, viewport);
    let overlay_count = out.len() - before;
    out[glyph_start..].rotate_right(overlay_count);
    visible
}

#[cfg(test)]
#[path = "placed_reference_tests.rs"]
mod tests;
