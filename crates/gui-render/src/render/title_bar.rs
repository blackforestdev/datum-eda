//! One physical title-bar target from the logical rectangles used for painting.
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitleBarTarget {
    Drag,
    Minimize,
    MaximizeRestore,
    Close,
}

/// Logical width for Menu, a draggable gap, the three buttons and restored resize edges.
pub const MIN_TITLE_BAR_WIDTH: f32 = 200.0;
pub const TITLE_BAR_RESIZE_RIM: f32 = 4.0;

const CONTROLS: [TitleBarTarget; 3] = [
    TitleBarTarget::Minimize,
    TitleBarTarget::MaximizeRestore,
    TitleBarTarget::Close,
];

#[derive(Clone, Copy)]
pub(crate) struct TitleBar {
    bar: RectPx,
    button_width: f32,
    pub menu_start: f32,
    pub menu_end: f32,
    pub compact: bool,
    pub show_brand: bool,
}

impl TitleBar {
    pub fn logical(bar: RectPx) -> anyhow::Result<Self> {
        use design_tokens::spacing::*;
        let button_width = bar.height.min(bar.width / 3.0);
        let controls_start = bar.x + bar.width - 3.0 * button_width;
        let brand_end = bar.x + SP_04 * 2.0 + menu_chrome::brand_width()?;
        let full_end = brand_end + menu_chrome::full_menu_width()?;
        let compact = full_end + SP_07 > controls_start;
        let selector_width =
            menu_chrome::menu_title_width(datum_gui_protocol::gui_menu_model::MENU_SELECTOR)?;
        let show_brand = !compact || brand_end + selector_width + SP_07 <= controls_start;
        let menu_start = if show_brand { brand_end } else { bar.x };
        let menu_end = if compact {
            menu_start + selector_width
        } else {
            full_end
        };
        Ok(Self {
            bar,
            button_width,
            compact,
            show_brand,
            menu_start,
            menu_end,
        })
    }

    pub fn menu_area(self) -> RectPx {
        RectPx {
            width: (self.bar.width - 3.0 * self.button_width).max(0.0),
            ..self.bar
        }
    }

    fn interior(self, resize_rim: bool) -> RectPx {
        let rim = if resize_rim {
            TITLE_BAR_RESIZE_RIM
        } else {
            0.0
        };
        RectPx {
            x: self.bar.x + rim,
            y: self.bar.y + rim,
            width: (self.bar.width - 2.0 * rim).max(0.0),
            height: (self.bar.height - rim).max(0.0),
        }
    }

    fn buttons(self, resize_rim: bool) -> impl Iterator<Item = (TitleBarTarget, RectPx)> {
        let interior = self.interior(resize_rim);
        CONTROLS
            .into_iter()
            .enumerate()
            .filter_map(move |(i, control)| {
                let rect = RectPx {
                    x: self.bar.x + self.bar.width - (3 - i) as f32 * self.button_width,
                    width: self.button_width,
                    ..self.bar
                };
                rect.intersect(interior).map(|rect| (control, rect))
            })
    }

    pub fn paint_buttons(self, quads: &mut Vec<Quad>) {
        for (control, rect) in self.buttons(true) {
            let half = (rect.width * 0.16).min(5.0);
            if half < 1.0 {
                continue;
            }
            let cx = (rect.x + rect.width * 0.5).round();
            let cy = (rect.y + rect.height * 0.5).round();
            let icon = RectPx {
                x: cx - half,
                y: cy - half,
                width: 2.0 * half,
                height: 2.0 * half,
            };
            match control {
                TitleBarTarget::Minimize => quads.push(Quad::from_rect(
                    RectPx {
                        y: cy,
                        height: 1.0,
                        ..icon
                    },
                    TEXT_SECONDARY,
                )),
                TitleBarTarget::MaximizeRestore => {
                    push_rect_border(quads, icon, TEXT_SECONDARY, 1.0)
                }
                TitleBarTarget::Close => {
                    for sy in [-1.0, 1.0] {
                        let (x1, y1) = (cx - half, cy - sy * half);
                        let (x2, y2) = (cx + half, cy + sy * half);
                        quads.push(Quad {
                            points: [
                                (x1, y1 - 0.75),
                                (x2, y2 - 0.75),
                                (x2, y2 + 0.75),
                                (x1, y1 + 0.75),
                            ],
                            color: TEXT_SECONDARY,
                        });
                    }
                }
                TitleBarTarget::Drag => unreachable!(),
            }
        }
    }
}

/// Use physical pointer coordinates. Menu headings retain normal application dispatch.
pub fn title_bar_target(
    layout: &ShellLayout,
    x: f32,
    y: f32,
    resize_rim: bool,
) -> Option<TitleBarTarget> {
    let bar = layout.top_menu_bar;
    if !bar.contains(x, y) || y >= bar.y + bar.height {
        return None;
    }
    let factor = text_presentation::chrome_scale::Scale::for_layout(layout).factor();
    let bar = TitleBar::logical(bar.scale_by(1.0 / factor)).ok()?;
    let (x, y) = (x / factor, y / factor);
    let interior = bar.interior(resize_rim);
    if !interior.contains(x, y) || x >= interior.x + interior.width {
        return None;
    }
    if let Some((control, _)) = bar
        .buttons(resize_rim)
        .find(|(_, rect)| rect.contains(x, y))
    {
        return Some(control);
    }
    (x < bar.menu_start || x >= bar.menu_end).then_some(TitleBarTarget::Drag)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_bar_preserves_menu_targets_drag_area_and_window_controls_at_each_scale() {
        for scale in [1.0, 1.25, 2.0] {
            for width in [MIN_TITLE_BAR_WIDTH as u32, 320, 640, 1280] {
                let layout = ShellLayout::for_surface(
                    (width as f32 * scale) as u32,
                    (600.0 * scale) as u32,
                    scale,
                    None,
                );
                let logical = TitleBar::logical(layout.top_menu_bar.scale_by(1.0 / scale)).unwrap();
                assert_eq!(logical.compact, width < 700);
                let target_at = |x, y| title_bar_target(&layout, x * scale, y * scale, true);
                assert!(logical.menu_area().width - logical.menu_end >= 32.0);
                let corner_x = width as f32 - 1.0;
                assert_eq!(target_at(corner_x, 1.0), None);
                assert_eq!(target_at(corner_x, 16.0), None);
                assert_eq!(
                    title_bar_target(&layout, corner_x * scale, scale, false),
                    Some(TitleBarTarget::Close)
                );
                assert_eq!(target_at(logical.menu_start + 6.0, 16.0), None);
                assert_eq!(
                    target_at(logical.menu_end + 8.0, 16.0),
                    Some(TitleBarTarget::Drag)
                );
                for (target, rect) in logical.buttons(true) {
                    assert_eq!(target_at(rect.x + rect.width * 0.5, 16.0), Some(target));
                    assert_eq!(
                        target_at(rect.x + rect.width * 0.5, rect.y + rect.height),
                        None
                    );
                }
            }
        }
    }

    #[test]
    fn compact_menu_selector_projects_every_application_menu_as_a_pointer_target() {
        let mut state = datum_gui_protocol::load_fixture_workspace_state();
        let menu = datum_gui_protocol::gui_menu_model::MENU_SELECTOR;
        state.ui.active_menu = Some(menu.into());
        let layout = ShellLayout::for_window(400, 650, None);
        let mut hits = Vec::new();
        menu_chrome::render_menu_bar(
            &state,
            &layout,
            &mut vec![],
            &mut vec![],
            &mut vec![],
            &mut vec![],
            &mut hits,
        )
        .unwrap();
        let titles: Vec<_> = hits
            .iter()
            .filter_map(|hit| match &hit.target {
                HitTarget::MenuTitle(name) => Some((name.as_str(), hit.rect)),
                _ => None,
            })
            .collect();
        assert_eq!(titles[0].0, menu);
        let groups = datum_gui_protocol::gui_menu_model::workspace_gui_menu_model(&state).unwrap();
        assert_eq!(
            titles
                .iter()
                .skip(1)
                .map(|(name, _)| *name)
                .collect::<Vec<_>>(),
            groups
                .menubar
                .iter()
                .map(|group| group.menu.as_str())
                .collect::<Vec<_>>()
        );
        for (_, rect) in titles {
            assert_eq!(
                title_bar_target(
                    &layout,
                    rect.x + rect.width * 0.5,
                    rect.y + rect.height * 0.5,
                    true
                ),
                None
            );
        }
        let accessible =
            datum_gui_protocol::gui_menu_model::accessibility::menu_accessibility_nodes(
                groups, &state,
            );
        assert_eq!(accessible.len(), groups.menubar.len() + 1);
    }
}
