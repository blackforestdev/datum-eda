//! Clip the parent foreground where a child opens over it. Both card backdrops
//! are sampled before menu labels and outlines are composited.
use crate::{Quad, RectPx, TextRun};

pub(super) fn cover_parent(
    parent: RectPx,
    child: RectPx,
    start: (usize, usize),
    quads: &mut Vec<Quad>,
    text: &mut Vec<TextRun>,
) {
    let Some(overlap) = parent.intersect(child) else {
        return;
    };
    let rect = |x, y, width, height| RectPx {
        x,
        y,
        width,
        height,
    };
    let right = overlap.x + overlap.width;
    let bottom = overlap.y + overlap.height;
    let visible = [
        rect(parent.x, parent.y, parent.width, overlap.y - parent.y),
        rect(
            parent.x,
            bottom,
            parent.width,
            parent.y + parent.height - bottom,
        ),
        rect(parent.x, overlap.y, overlap.x - parent.x, overlap.height),
        rect(
            right,
            overlap.y,
            parent.x + parent.width - right,
            overlap.height,
        ),
    ];
    let parent_quads = quads.split_off(start.0);
    let parent_text = text.split_off(start.1);
    for clip in visible
        .into_iter()
        .filter(|r| r.width > 0.0 && r.height > 0.0)
    {
        let first_quad = quads.len();
        quads.extend_from_slice(&parent_quads);
        crate::hit_clipping::clip_content(
            quads,
            &mut Vec::new(),
            &mut Vec::new(),
            first_quad,
            0,
            0,
            clip,
        );
        for run in &parent_text {
            if let Some(bounds) = run.clip_bounds.unwrap_or(parent).intersect(clip) {
                let mut piece = run.clone();
                piece.clip_bounds = Some(bounds);
                text.push(piece);
            }
        }
    }
}
