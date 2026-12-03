//! Bounds for the exact screen glyph or projected strokes drawn for a placed RefDes.
use super::*;

pub(super) fn bounds(quads: &[Quad], runs: &[TextRun], clip: RectPx) -> Option<RectPx> {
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
        let width = measured_text_run_width_px(&run.text, run.size, run.face).ok()?;
        include(run.x, run.y);
        let (dx, dy) = run.rotation.offset(width, run.size * 1.22);
        include(run.x + dx, run.y + dy);
    }
    RectPx {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    }
    .intersect(clip)
}

#[cfg(test)]
#[path = "placed_reference_tests.rs"]
mod tests;
