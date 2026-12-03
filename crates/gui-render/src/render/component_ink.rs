//! Visible footprint glyph extents, measured without rasterizing a second bitmap.
use super::{RectPx, TextRun, text_attrs};
use glyphon::cosmic_text::skrifa::prelude::*;
use glyphon::{AttrsList, FontSystem, ShapeLine, Shaping, Wrap};

pub(super) fn bounds(fonts: &mut FontSystem, run: &TextRun, size: f32) -> Option<RectPx> {
    let attributes = AttrsList::new(&text_attrs(run.face));
    let shape = ShapeLine::new(fonts, &run.text, &attributes, Shaping::Basic, 8);
    let width = run.clip_bounds.map(|clip| clip.width.ceil().max(1.0));
    let mut edges = [
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    ];
    let mut top = 0.;
    for line in shape.layout(size, width, Wrap::WordOrGlyph, None, None) {
        // Match the line leading and baseline used by TextLayout::append_layout.
        let height = line.line_height_opt.unwrap_or(size * 1.22);
        let baseline = top + (height - line.max_ascent - line.max_descent) / 2. + line.max_ascent;
        if run
            .clip_bounds
            .is_some_and(|clip| baseline - line.max_ascent > clip.height.ceil())
        {
            break;
        }
        top += height;
        for glyph in line.glyphs {
            let Some(ink) = fonts
                .db()
                .with_face_data(glyph.font_id, |bytes, index| {
                    let font = FontRef::from_index(bytes, index).ok()?;
                    font.glyph_metrics(Size::new(glyph.font_size), LocationRef::default())
                        .bounds(GlyphId::new(u32::from(glyph.glyph_id)))
                })
                .flatten()
            else {
                continue;
            };
            if ink.x_min >= ink.x_max || ink.y_min >= ink.y_max {
                continue;
            }
            let pos = glyph.physical((run.x, run.y), 1.);
            let x = pos.x as f32 + pos.cache_key.x_bin.as_float();
            let y = pos.y as f32 + baseline.round();
            edges[0] = edges[0].min(x + ink.x_min);
            edges[1] = edges[1].min(y - ink.y_max);
            edges[2] = edges[2].max(x + ink.x_max);
            edges[3] = edges[3].max(y - ink.y_min);
        }
    }
    if edges[0] >= edges[2] || edges[1] >= edges[3] {
        return None;
    }
    let [l, t, r, b] = run.rotation.pixel_rect(
        [
            edges[0].floor() as i32,
            edges[1].floor() as i32,
            edges[2].ceil() as i32,
            edges[3].ceil() as i32,
        ],
        [run.x.round() as i32, run.y.round() as i32],
    );
    Some(RectPx {
        x: l as f32,
        y: t as f32,
        width: r as f32 - l as f32,
        height: b as f32 - t as f32,
    })
}
