//! Retained board graphics and text batching with shared layer command ownership.
use super::*;
use crate::presentation_ranges::Role;

pub(crate) fn push_retained_board_graphic_batches(
    out: &mut impl Output<Quad>,
    strokes: &mut impl Output<WorldStrokeInstance>,
    draw_commands: &mut impl Output<RetainedDrawCommand>,
    scene: &BoardReviewSceneV1,
    _reference_projection: &Projection,
    state: &ReviewWorkspaceState,
) {
    if !authored_visible(state) {
        return;
    }
    let sl = &scene.layers;
    out.reserve(
        scene
            .board_graphics
            .len()
            .saturating_add(scene.outline.len() * 32),
    );
    let trace_graphics = std::env::var_os("DATUM_TRACE_GRAPHICS").is_some();

    for stage in POST_COPPER_STAGES {
        for gfx in scene.board_graphics.iter().filter(|gfx| {
            // Interface memberships share the source Port ink; their own keys
            // remain available to hit testing and the shared selection overlay.
            gfx.object_kind != "schematic_sheet_interface"
                && gfx.object_kind != "schematic_field_tether"
                && if matches!(
                    gfx.primitive_kind.as_str(),
                    "pour_keepout" | "mounting_bore"
                ) {
                    stage == RenderStage::Mechanical
                } else {
                    render_stage_for_layer(&gfx.layer_id, sl) == stage
                }
        }) {
            out.source(Some(&gfx.object_id), Role::Material);
            strokes.source(Some(&gfx.object_id), Role::Material);
            let quad_start = out.len();
            let command_stroke_start = strokes.len();
            let active_color =
                board_graphic_world_color(&gfx.layer_id, sl, dim_unrelated_active(state));
            if gfx.primitive_kind == "pour_keepout" {
                let ink = crate::design_tokens::content::KEEPOUT;
                push_world_stroke_path(strokes, &gfx.path, ink, 0, 1.5);
                // Cross each corner with a short inward hatch. Scale in source space
                // so the retained geometry stays bounded and independent of zoom.
                let vertices = &gfx.path;
                if vertices.len() == 5 {
                    for index in 0..4 {
                        let corner = vertices[index];
                        let opposite = vertices[(index + 2) % 4];
                        let dx = i128::from(opposite.x) - i128::from(corner.x);
                        let dy = i128::from(opposite.y) - i128::from(corner.y);
                        let length = (dx.abs().min(dy.abs()) / 8).min(250_000);
                        let tip = PointNm {
                            x: (i128::from(corner.x) + dx.signum() * length) as i64,
                            y: (i128::from(corner.y) + dy.signum() * length) as i64,
                        };
                        push_world_stroke_path(strokes, &[corner, tip], ink, 0, 1.0);
                    }
                }
            } else if gfx.primitive_kind == "mounting_bore" {
                super::push_world_polygon_fill_contours(
                    out,
                    &gfx.path,
                    &[],
                    crate::design_tokens::chrome::CANVAS,
                );
                push_world_stroke_path(
                    strokes,
                    &gfx.path,
                    crate::design_tokens::content::EDGE,
                    0,
                    1.,
                );
            } else if let Some(kind) = footprint_opening_kind(gfx, sl) {
                let Some(mut ring) = out.scratch(gfx.path.len()) else {
                    return;
                };
                ring.extend(gfx.path.iter().map(|p| (p.x as f32, p.y as f32)));
                process_pad::paint_process_outline(out, &ring, kind, active_color);
            } else if trace_graphics {
                let graphic_started = std::time::Instant::now();
                let graphic_before = out.len();
                push_board_graphic_semantic_stroke(out, strokes, gfx, active_color);
                trace_graphic_timing(
                    gfx,
                    graphic_started,
                    out.len().saturating_sub(graphic_before),
                );
            } else {
                push_board_graphic_semantic_stroke(out, strokes, gfx, active_color);
            }
            scene_retained_access::finish_retained_draw_commands(
                draw_commands,
                Some(gfx.layer_id.as_str()),
                quad_start,
                out.len(),
                command_stroke_start,
                strokes.len(),
            );
        }
        for outline in scene
            .outline
            .iter()
            .filter(|outline| render_stage_for_layer(&outline.layer_id, sl) == stage)
        {
            strokes.source(Some(&outline.object_id), Role::Material);
            let command_stroke_start = strokes.len();
            push_world_stroke_path(
                strokes,
                &outline.path,
                board_surface_color(BoardSurfaceRole::Edge),
                EDGE_CUT_NM,
                1.0,
            );
            scene_retained_access::finish_retained_draw_commands(
                draw_commands,
                Some(outline.layer_id.as_str()),
                out.len(),
                out.len(),
                command_stroke_start,
                strokes.len(),
            );
        }
    }
}

// The native projector supplies both the physical layer ID and the closed
// contour for independent paste windows and mask openings.
fn footprint_opening_kind(
    graphic: &BoardGraphicPrimitive,
    layers: &[datum_gui_protocol::SceneLayer],
) -> Option<PadProcessLayerKind> {
    if graphic.object_kind != "footprint"
        || graphic.primitive_kind != "polygon"
        || !graphic.holes.is_empty()
        || graphic.width_nm.is_some()
    {
        return None;
    }
    let layer = layers
        .iter()
        .find(|layer| layer.layer_id == graphic.layer_id)?;
    match layer.kind.as_str() {
        "mask" => Some(PadProcessLayerKind::Mask),
        "paste" => Some(PadProcessLayerKind::Paste),
        _ => None,
    }
}

pub(super) fn trace_retained_stage(
    name: &str,
    started: std::time::Instant,
    before_quads: usize,
    after_quads: usize,
) {
    trace_render_timing(|| {
        format!(
            "retained stage {name} {}ms +{}q total={}q",
            started.elapsed().as_millis(),
            after_quads.saturating_sub(before_quads),
            after_quads
        )
    });
}

#[cfg(test)]
pub(crate) fn push_retained_board_text_geometry_batches(
    out: &mut impl Output<Quad>,
    draw_commands: &mut impl Output<RetainedDrawCommand>,
    scene: &BoardReviewSceneV1,
    reference_projection: &Projection,
    state: &ReviewWorkspaceState,
) {
    if !authored_visible(state) {
        return;
    }
    let sl = &scene.layers;
    let dimmed = dim_unrelated_active(state);
    let Some(glyph_mesh_assets) = glyph_mesh_lookup::MeshIndex::new(&scene.glyph_mesh_assets, out)
    else {
        return;
    };
    for stage in POST_COPPER_STAGES {
        for text_geometry in scene
            .board_text_geometries
            .iter()
            .filter(|text| render_stage_for_layer(&text.layer_id, sl) == stage)
        {
            if !layer_visible(state, &text_geometry.layer_id) {
                continue;
            }
            out.source(Some(&text_geometry.object_id), Role::Material);
            let text_color = board_graphic_world_color(&text_geometry.layer_id, sl, dimmed);
            let quad_start = out.len();
            push_board_text_geometry_world(
                out,
                text_geometry,
                &glyph_mesh_assets,
                text_color,
                reference_projection,
            );
            scene_retained_access::finish_retained_draw_commands(
                draw_commands,
                Some(text_geometry.layer_id.as_str()),
                quad_start,
                out.len(),
                0,
                0,
            );
        }
    }
}
