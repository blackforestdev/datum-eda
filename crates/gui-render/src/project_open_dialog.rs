//! Compatibility projection entry; ordinary Open supplies the shared navigator.
use super::*;
impl Renderer {
    pub fn prepare_native_open_project(
        &mut self,
        dialog: &datum_gui_protocol::ProjectOpenDialogState,
        width: u32,
        height: u32,
        scale: f32,
    ) -> anyhow::Result<PreparedScene> {
        self.prepare_native_project_form(
            FormData::Open(dialog),
            None,
            crate::DialogView {
                width,
                height,
                scale,
            },
            &mut ScrollViewport::default(),
            &mut ScrollViewport::default(),
            &mut ScrollViewport::default(),
            false,
        )
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_created_refusal(
    dialog: &datum_gui_protocol::ProjectOpenDialogState,
    window: RectPx,
    controls: &mut ControlMeshCache,
    scale: f32,
    quads: &mut Vec<Quad>,
    text: &mut Vec<TextRun>,
    hits: &mut Vec<HitRegion>,
    scroll: &mut ScrollViewport,
) -> anyhow::Result<()> {
    let mut painter = ControlPainter::new(quads, controls, scale);
    painter.push(Quad::from_rect(window, design_tokens::chrome::BG_BASE));
    hits.push(HitRegion {
        rect: window,
        target: HitTarget::ProjectOpenModal,
    });
    let body = RectPx {
        x: 18.,
        y: 48.,
        width: (window.width - 36.).max(1.),
        height: (window.height - 110.).max(1.),
    };
    draw_text(
        if dialog.recovery_choice {
            "Recover unsaved Project edits"
        } else if dialog.upgrade_choice {
            "Open earlier project format"
        } else {
            "Open created project"
        },
        18.,
        14.,
        design_tokens::typography::BODY_SIZE,
        TEXT_PRIMARY,
        TextFace::UiStrong,
        text,
    );
    let mut lines = Vec::new();
    if dialog.offers_choice() {
        for caption in [&dialog.directory[..], dialog.choice_message()] {
            lines.extend(navigation::wrap_text(caption, body.width)?);
            lines.push(String::new());
        }
    }
    if let Some(reason) = &dialog.refusal {
        lines.extend(navigation::wrap_text(reason, body.width)?);
    } else if !dialog.offers_choice() || dialog.busy {
        lines.push(
            if dialog.copy_pending && dialog.recovery_choice {
                "Recovering edits…"
            } else if dialog.copy_pending {
                "Creating the upgraded copy…"
            } else {
                "Opening project…"
            }
            .into(),
        );
    }
    scroll.layout(body.into(), lines.len() as f32 * 18.);
    let start = (quads.len(), text.len(), hits.len());
    for (i, line) in lines.iter().enumerate() {
        draw_text(
            line,
            body.x,
            body.y + i as f32 * 18. - scroll.offset(),
            design_tokens::typography::CAPTION_SIZE,
            TEXT_PRIMARY,
            TextFace::Ui,
            text,
        );
    }
    crate::hit_clipping::clip_content(quads, text, hits, start.0, start.1, start.2, body);
    crate::global_preferences_primitives::paint_scrollbar(scroll, quads);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_upgrade_choice(
    dialog: &datum_gui_protocol::ProjectOpenDialogState,
    window: RectPx,
    controls: &mut ControlMeshCache,
    scale: f32,
    quads: &mut Vec<Quad>,
    text: &mut Vec<TextRun>,
    hits: &mut Vec<HitRegion>,
    scroll: &mut ScrollViewport,
) -> anyhow::Result<()> {
    paint_created_refusal(dialog, window, controls, scale, quads, text, hits, scroll)?;
    let mut painter = ControlPainter::new(quads, controls, scale);
    let mut x = 12.;
    for (label, focus, target, width, enabled) in [
        (
            "Cancel",
            ProjectOpenFocus::Cancel,
            HitTarget::ProjectOpenCancel,
            64.,
            !dialog.copy_pending,
        ),
        (
            dialog.original_label(),
            ProjectOpenFocus::Open,
            HitTarget::ProjectOpenConfirm,
            102.,
            dialog.open_enabled(),
        ),
        (
            dialog.alternative_label(),
            ProjectOpenFocus::UpgradeCopy,
            HitTarget::ProjectOpenUpgradeCopy,
            150.,
            dialog.open_enabled(),
        ),
    ] {
        let rect = RectPx {
            x,
            y: window.height - 46.,
            width,
            height: 32.,
        };
        button(
            label,
            rect,
            dialog.focus == focus,
            enabled,
            &mut painter,
            text,
        );
        if enabled {
            hits.push(HitRegion { rect, target });
        }
        x += width + 8.;
    }
    Ok(())
}
