//! Persistent inspection space above the independently scrolling component fields.
use super::*;
use datum_gui_protocol::library_browser::component_resolution::configuration::{
    ConfigurationControl as F, PREVIEW_PANEL_CHROME_HEIGHT, PREVIEW_PANEL_MAX_HEIGHT,
    PreviewAction as A,
};

pub(in super::super) fn render(p: &mut Painter<'_>) {
    let Some(configuration) = p.state.library.configuration.as_ref() else {
        return;
    };
    let height = (p.rect.height * 0.55)
        .clamp(150., PREVIEW_PANEL_MAX_HEIGHT)
        .min((p.rect.height - 50.).max(1.));
    let panels = RectPx { height, ..p.rect };
    for physical in [false, true] {
        let column = RectPx {
            x: panels.x + if physical { panels.width / 2. } else { 0. },
            width: panels.width / 2.,
            ..panels
        };
        let title = if physical {
            "Footprint · pad numbers"
        } else {
            "Symbol · pin names / numbers"
        };
        draw_text_clipped(
            title,
            column.x + 4.,
            column.y + 2.,
            13.,
            TEXT_PRIMARY,
            TextFace::Ui,
            column,
            p.text,
        );
        for (i, (label, action)) in [
            ("−", A::ZoomOut),
            ("+", A::ZoomIn),
            ("Fit", A::Fit),
            ("←", A::Left),
            ("→", A::Right),
            ("↑", A::Up),
            ("↓", A::Down),
        ]
        .into_iter()
        .enumerate()
        {
            let button = RectPx {
                x: column.x + 2. + i as f32 * (column.width - 4.) / 7.,
                y: column.y + 20.,
                width: (column.width - 4.) / 7.,
                height: 26.,
            };
            p.quads
                .push(Quad::from_rect(button, design_tokens::chrome::SURFACE_02));
            draw_text_clipped(
                label,
                button.x + 4.,
                button.y + 4.,
                14.,
                TEXT_PRIMARY,
                TextFace::Ui,
                button,
                p.text,
            );
            if p.state.library.focus == Some(C::Configure(F::Preview(physical, action))) {
                push_rect_border(p.quads, button, TEXT_ACCENT, 1.);
            }
            p.hits.push(HitRegion {
                rect: button,
                target: HitTarget::Library(C::Configure(F::Preview(physical, action))),
            });
        }
        let rect = RectPx {
            x: column.x + 4.,
            y: column.y + 50.,
            width: (column.width - 8.).max(1.),
            height: (height - PREVIEW_PANEL_CHROME_HEIGHT).max(1.),
        };
        let view = configuration.preview_cameras[usize::from(physical)];
        let presented = if physical {
            configuration
                .footprint_preview
                .as_ref()
                .and_then(|a| a.footprint.as_ref())
                .and_then(|foot| footprint::render_view(foot, rect, p.quads, p.text, view))
        } else {
            super::super::super::super::super::library_preview::electrical::symbol_view(
                &configuration.symbol_preview.symbol,
                Some(&configuration.symbol_preview.unit),
                rect,
                p.quads,
                p.text,
                Some(view),
            )
        };
        if let Some((viewport, bounds)) = presented {
            p.hits.push(HitRegion {
                rect: viewport,
                target: HitTarget::Library(C::Configure(F::PreviewSurface(
                    physical,
                    [bounds.min_x, bounds.min_y, bounds.max_x, bounds.max_y],
                ))),
            });
            push_rect_border(p.quads, viewport, design_tokens::chrome::BORDER_STRONG, 1.);
        } else if physical {
            draw_text_clipped(
                "Choose a footprint",
                rect.x + 4.,
                rect.y + 8.,
                14.,
                TEXT_SECONDARY,
                TextFace::Ui,
                rect,
                p.text,
            );
        }
    }
    p.rect.y += height + 4.;
    p.rect.height = (p.rect.height - height - 4.).max(1.);
    p.y = p.rect.y;
}
