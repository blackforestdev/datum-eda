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
            design_tokens::content::SELECTION,
            &projection,
        );
    }
    for mut quad in glyphs {
        for point in &mut quad.points {
            *point = projection.project_point(PointNm {
                x: point.0.round() as i64,
                y: point.1.round() as i64,
            });
        }
        out.push(quad);
    }
    if let Some(symbol) = state
        .schematic_authoring
        .source
        .as_ref()
        .and_then(|s| s.sheets.get(&field.basis.source))
        .and_then(|s| s.symbols.get(&field.symbol))
    {
        let layout = match field.role {
            datum_gui_protocol::schematic_authoring::DisplayField::Reference => {
                &symbol.field_presentation.reference
            }
            datum_gui_protocol::schematic_authoring::DisplayField::Value => {
                &symbol.field_presentation.value
            }
        };
        if layout.position.is_some() || state.schematic_authoring.display_field_preview.is_some() {
            push_screen_line(
                out,
                projection.project_point(PointNm {
                    x: symbol.position.x,
                    y: symbol.position.y,
                }),
                projection.project_point(text.position),
                design_tokens::content::SELECTION,
                1.0,
            );
        }
    }
    if let Some(bounds) = crate::interaction_overlay::schematic_hover_bounds(scene, &field.key) {
        let rect = project_rect(bounds, &projection);
        push_rect_border(
            out,
            RectPx {
                x: rect.x - 2.,
                y: rect.y - 2.,
                width: rect.width + 4.,
                height: rect.height + 4.,
            },
            design_tokens::content::SELECTION,
            1.,
        );
    }
    crate::hit_clipping::clip_content(out, &mut Vec::new(), &mut Vec::new(), start, 0, 0, viewport);
}
