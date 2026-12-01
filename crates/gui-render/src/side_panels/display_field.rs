use super::*;
use crate::global_preferences_primitives::{ControlMeshCache, ControlPainter, button};

pub(super) fn render(
    state: &ReviewWorkspaceState,
    rect: RectPx,
    quads: &mut Vec<Quad>,
    text: &mut Vec<TextRun>,
    hits: &mut Vec<HitRegion>,
) -> anyhow::Result<bool> {
    let Some(field) = state
        .schematic_authoring
        .selected_display_field
        .as_ref()
        .filter(|f| f.current(state))
    else {
        return Ok(false);
    };
    let Some(primitive) = datum_gui_protocol::camera_scene_for_pane(state, field.basis.pane)
        .and_then(|s| s.board_texts.iter().find(|t| t.object_id == field.key))
    else {
        return Ok(false);
    };
    inspector_chrome::push_inspector_title_band(
        rect,
        &format!("{} · {}", field.role.label(), primitive.text),
        "Schematic symbol field",
        true,
        quads,
        text,
    )?;
    let y = rect.y + 64.0;
    draw_text(
        &format!(
            "Text height   {:.3} mm",
            field.height_nm as f64 / 1_000_000.0
        ),
        rect.x + 12.0,
        y,
        13.0,
        TEXT_PRIMARY,
        TextFace::Ui,
        text,
    );
    let mut cache = ControlMeshCache::default();
    let mut painter = ControlPainter::new(quads, &mut cache, 1.);
    for (i, (label, delta)) in [("Smaller", -250_000), ("Larger", 250_000)]
        .into_iter()
        .enumerate()
    {
        let width = ((rect.width - 30.0) * 0.5).min(110.0).max(0.0);
        let control = RectPx {
            x: rect.x + 12.0 + i as f32 * (width + 6.0),
            y: y + 24.,
            width,
            height: 24.,
        };
        let height = field.height_nm.saturating_add(delta);
        let enabled = !field.locked && (1..=i64::from(i32::MAX)).contains(&height);
        button(label, control, false, enabled, &mut painter, text);
        if enabled {
            hits.push(HitRegion {
                rect: control,
                target: HitTarget::SchematicDisplayFieldHeight {
                    field: Box::new(field.clone()),
                    height_nm: height,
                },
            });
        }
    }
    Ok(true)
}
