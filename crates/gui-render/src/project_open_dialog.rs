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
        "Open created project",
        18.,
        14.,
        design_tokens::typography::BODY_SIZE,
        TEXT_PRIMARY,
        TextFace::UiStrong,
        text,
    );
    let lines = navigation::wrap_text(
        dialog.refusal.as_deref().unwrap_or("Opening project…"),
        body.width,
    )?;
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
