//! Conservative scissors for the material and two-pixel selection outline.
//! Use actual admitted painter vertices, including the clipped fallback font.
use super::*;

pub(super) fn scissor(
    retained: &RetainedScene,
    surface: &PreparedSurfacePass,
    request: &crate::native_selection_overlay::mask::Request,
    overflow: bool,
    glyphs: Option<&crate::text_gpu::Draw>,
    extent: [u32; 2],
) -> [u32; 4] {
    let pane = immediate_admission::screen_admission::scissor(surface.scene_viewport);
    if overflow || request.dim_unrelated() {
        return pane;
    }
    let field = inset_rect(surface.scene_viewport, 10., 10., 10., 10.);
    let scale = Projection::new(field, &surface.bounds, surface.camera).scale;
    let center = [surface.camera.center_x_nm, surface.camera.center_y_nm];
    let screen = [field.x + field.width * 0.5, field.y + field.height * 0.5];
    let mut lo = [f32::INFINITY; 2];
    let mut hi = [f32::NEG_INFINITY; 2];
    let mut include = |p: [f32; 2], radius: f32| {
        for i in 0..2 {
            lo[i] = lo[i].min(p[i] - radius);
            hi[i] = hi[i].max(p[i] + radius);
        }
    };
    let mut world = |p: [f32; 2], low: [f32; 2], radius: f32| {
        let mut projected = [0.; 2];
        for i in 0..2 {
            // Outside this range single-precision shader arithmetic may lose
            // pixel accuracy. Defer to the full pane for those projections.
            if !((p[i] * scale).abs() < 1_000_000.
                && (center[i] * f64::from(scale)).abs() < 1_000_000.)
            {
                return false;
            }
            projected[i] = screen[i]
                + ((f64::from(p[i]) + f64::from(low[i]) - center[i]) * f64::from(scale)) as f32;
        }
        include(projected, radius);
        true
    };
    let selected = |span: &&crate::presentation_ranges::Span| request.material_role(span) & 3 == 1;
    for span in retained.presentation.quads.iter().filter(selected) {
        for v in &retained.world_vertices[span.range.clone()] {
            if !world(v.pos, [0.; 2], 0.) {
                return pane;
            }
        }
    }
    for span in retained.presentation.glyphs.iter().filter(selected) {
        for v in &retained.glyph.points[span.range.clone()] {
            if !world(v.pos, [0.; 2], 0.) {
                return pane;
            }
        }
    }
    for span in retained.presentation.strokes.iter().filter(selected) {
        for s in &retained.world_strokes[span.range.clone()] {
            let radius = 0.5 * (s.nominal_nm * scale).max(s.color_min_px[3]);
            if !world(s.from, s.from_low, radius) || !world(s.to, s.to_low, radius) {
                return pane;
            }
        }
    }
    if let Some(glyphs) = glyphs {
        glyphs.visit_selected_workspace_rects(surface.pane_id, extent, |a, b| {
            include(a, 0.);
            include(b, 0.);
        });
    }
    // Two mask-neighbour texels plus conservative raster/transform rounding.
    let left = ((lo[0] - 5.).floor() as u32).max(pane[0]);
    let top = ((lo[1] - 5.).floor() as u32).max(pane[1]);
    let right = ((hi[0] + 5.).ceil() as u32).min(pane[0] + pane[2]);
    let bottom = ((hi[1] + 5.).ceil() as u32).min(pane[1] + pane[3]);
    [
        left,
        top,
        right.saturating_sub(left),
        bottom.saturating_sub(top),
    ]
}
