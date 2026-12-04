//! One field uses the same glyph geometry as the authored text; the symbol remains unselected.
use super::*;
pub(super) fn push(
    out: &mut Vec<Quad>,
    scene: &BoardReviewSceneV1,
    state: &ReviewWorkspaceState,
    pane: datum_gui_protocol::PaneId,
    viewport: RectPx,
    camera: CameraState,
) {
    let Some(field) = state
        .schematic_authoring
        .selected_display_field
        .as_ref()
        .filter(|f| f.basis.pane == pane && f.current(state))
    else {
        return;
    };
    let Some(text) = scene.board_texts.iter().find(|t| t.object_id == field.key) else {
        return;
    };
    if !authored_visible(state) || !layer_visible(state, &text.layer_id) {
        return;
    }
    let Some(geometry) = scene
        .board_text_geometries
        .iter()
        .find(|g| g.object_id == field.key)
    else {
        return;
    };
    let projection = Projection::new(
        inset_rect(viewport, 10., 10., 10., 10.),
        &scene.bounds,
        camera,
    );
    let start = out.len();
    let mut glyphs = Vec::new();
    if let Some(assets) = glyph_mesh_lookup::MeshIndex::new(&scene.glyph_mesh_assets, out) {
        board_text_geometry::push_board_text_geometry_world(
            &mut glyphs,
            geometry,
            &assets,
            board_graphic_world_color(&text.layer_id, &scene.layers, false),
            &projection,
        );
    }
    let Some(symbol) = state
        .schematic_authoring
        .source
        .as_ref()
        .and_then(|s| s.sheets.get(&field.basis.source))
        .and_then(|s| s.symbols.get(&field.symbol))
    else {
        return;
    };
    if glyphs.is_empty() {
        return;
    }
    let mut min = (f32::INFINITY, f32::INFINITY);
    let mut max = (f32::NEG_INFINITY, f32::NEG_INFINITY);
    for point in glyphs.iter_mut().flat_map(|q| &mut q.points) {
        *point = projection.project_point(PointNm {
            x: point.0.round() as i64,
            y: point.1.round() as i64,
        });
        min = (min.0.min(point.0), min.1.min(point.1));
        max = (max.0.max(point.0), max.1.max(point.1));
    }
    let ink = RectPx {
        x: min.0,
        y: min.1,
        width: max.0 - min.0,
        height: max.1 - min.1,
    };
    let origin = projection.project_point(PointNm {
        x: symbol.position.x,
        y: symbol.position.y,
    });
    crate::native_selection_overlay::owned_field_frame::draw(out, ink, origin, viewport);
    out.extend(glyphs);
    crate::hit_clipping::clip_content(out, &mut Vec::new(), &mut Vec::new(), start, 0, 0, viewport);
}
