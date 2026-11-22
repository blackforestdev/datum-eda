//! Persistent inspection space above the independently scrolling component fields.
use super::*;
use crate::global_preferences_primitives::{
    ButtonChrome, ControlMeshCache, ControlPainter, push_button_chrome,
};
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
            // The CELL is the pointer target and keeps its existing
            // geometry exactly; only the painted box inside it moves.
            let cell = RectPx {
                x: column.x + 2. + i as f32 * (column.width - 4.) / 7.,
                y: column.y + 20.,
                width: (column.width - 4.) / 7.,
                height: 26.,
            };
            // These seven cells ABUT - cell i's right edge is cell i+1's left
            // edge - while the shared focus ring stands 2px clear of the box
            // and is itself 2px wide, so it needs 4px outside the box on each
            // flank. Painted at full cell width the ring would be drawn into
            // the neighbouring cells, and since `push_rounded_rect_with_border`
            // fills a box's whole rect opaquely before insetting, the NEXT
            // iteration's box would then overpaint the previous ring's right
            // flank: a focused control would show an asymmetric mark with a
            // stray band inside its left-hand neighbour. The retired local
            // mark was a 1px border on the rect's own edges and could not
            // collide, so this is a hazard the shared ring introduces here
            // and the box must make room for it rather than the row losing
            // the ring.
            const RING_CLEARANCE: f32 = 4.0;
            let button = RectPx {
                x: cell.x + RING_CLEARANCE,
                width: (cell.width - RING_CLEARANCE * 2.).max(1.),
                ..cell
            };
            // The SHARED button box. These seven preview controls render
            // inside the Place Component picker (`component_picker.rs`
            // `preview` -> `configuration::previews::render` whenever a
            // configuration is open), so a local copy here is the same
            // consolidation defect the shared chrome exists to end: a bare
            // SURFACE_02 slab at radius 0 with no resting edge, wearing a
            // flush 1px ACCENT border as its focus mark - the idiom the
            // shared 2px ring replaced. The label stays this surface's own
            // 14px ramp, which is why the box primitive is used rather than
            // the labelled form.
            {
                let mut cache = ControlMeshCache::default();
                let mut painter = ControlPainter::new(p.quads, &mut cache, 1.);
                push_button_chrome(
                    &mut painter,
                    button,
                    ButtonChrome {
                        focused: p.state.library.focus
                            == Some(C::Configure(F::Preview(physical, action))),
                        selected: false,
                        available: true,
                        segmented: false,
                    },
                );
            }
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
            p.hits.push(HitRegion {
                rect: cell,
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
