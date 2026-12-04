//! Save, discard, or cancel before replacing or closing a working Project.
use super::*;
use crate::global_preferences_primitives::{ControlMeshCache, ControlPainter, button};
use datum_gui_protocol::ProjectCloseChoice;

#[allow(clippy::too_many_arguments)]
pub(super) fn render(
    state: &ReviewWorkspaceState,
    layout: &ShellLayout,
    controls: &mut ControlMeshCache,
    scale: f32,
    quads: &mut Vec<Quad>,
    text: &mut Vec<TextRun>,
    hits: &mut Vec<HitRegion>,
) {
    let Some(focus) = state.ui.project_close else {
        return;
    };
    let width = layout.top_menu_bar.width / scale;
    let height = (layout.status_bar.y + layout.status_bar.height) / scale;
    let starts = (quads.len(), text.len(), hits.len());
    let mut painter = ControlPainter::new(quads, controls, scale);
    let dialog = RectPx {
        x: ((width - 372.) / 2.).max(0.),
        y: ((height - 110.) / 2.).max(0.),
        width: width.min(372.),
        height: 110.,
    };
    painter.push(Quad::from_rect(dialog, design_tokens::chrome::SURFACE_01));
    push_rect_border(&mut painter, dialog, PANEL_CARD_BORDER, 1.);
    draw_text_clipped(
        &format!("Save changes to {}?", state.scene.project_name),
        dialog.x + 12.,
        dialog.y + 15.,
        15.,
        TEXT_PRIMARY,
        TextFace::UiStrong,
        dialog,
        text,
    );
    let width = ((dialog.width - 40.) / 3.).max(1.);
    for (index, (label, choice)) in [
        ("Save", ProjectCloseChoice::Save),
        ("Discard", ProjectCloseChoice::Discard),
        ("Cancel", ProjectCloseChoice::Cancel),
    ]
    .into_iter()
    .enumerate()
    {
        let rect = RectPx {
            x: dialog.x + 12. + index as f32 * (width + 8.),
            y: dialog.y + 61.,
            width,
            height: 31.,
        };
        button(label, rect, focus == choice, true, &mut painter, text);
        hits.push(HitRegion {
            rect,
            target: HitTarget::ProjectClose(choice),
        });
    }
    global_preferences_dialog::dialog_coordinates::scale_output(
        &mut painter,
        text,
        hits,
        starts,
        scale,
    );
}
