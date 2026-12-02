//! Small screen-space primitives used by the protected Global Preferences grammar.

use super::*;
#[path = "render/control_mesh.rs"]
mod control_mesh;
#[path = "render/input_text.rs"]
mod input_text;
pub(crate) use control_mesh::{ControlMeshCache, ControlPainter};
pub(crate) use input_text::{InputTextLayout, paint_input_text};

const ROUNDED_RECT_CORNER_SEGMENTS: usize = 4;

pub(super) fn push_rounded_rect_with_border(
    quads: &mut ControlPainter<'_>,
    rect: RectPx,
    fill: [f32; 3],
    border: [f32; 3],
    thickness: f32,
    radius: f32,
) {
    quads.rounded_fill(rect, border, radius, thickness);
    let inset = thickness
        .max(0.0)
        .min(rect.width * 0.5)
        .min(rect.height * 0.5);
    if inset <= 0.0 {
        return;
    }
    let inner = RectPx {
        x: rect.x + inset,
        y: rect.y + inset,
        width: rect.width - inset * 2.0,
        height: rect.height - inset * 2.0,
    };
    if inner.width > 0.0 && inner.height > 0.0 {
        quads.rounded_fill(inner, fill, (radius - inset).max(0.0), thickness);
    }
}

/// The keyboard-focus ring: a 2px band held 2px clear of the control edge.
///
/// The prototypes specify one focus mark across every surface —
/// `outline:2px solid <hue>; outline-offset:2px` (`surface-studies.css`, the
/// ratified `preferences-window.html` `.f5focus`, and the library study's
/// `:focus-visible`). The gap is the point: a mark pressed flush against the
/// edge reads as a thickened border rather than a ring. Nothing in the chrome
/// layer could express it before `ControlPainter::ring`, because every other
/// primitive paints a filled shape and the gap must stay unpainted.
///
/// The hue is the caller's: surfaces disagree today (chrome accent versus
/// status info) and that conflict is the owner's to settle, so this changes
/// geometry only and never a colour.
pub(super) fn push_focus_ring(
    quads: &mut ControlPainter<'_>,
    rect: RectPx,
    color: [f32; 3],
    control_radius: f32,
) {
    const GAP: f32 = 2.0;
    const WEIGHT: f32 = 2.0;
    quads.ring(rect, color, control_radius, GAP, WEIGHT);
}

pub(super) fn rounded_rect_points(rect: RectPx, radius: f32) -> Vec<(f32, f32)> {
    let radius = radius.max(0.0).min(rect.width * 0.5).min(rect.height * 0.5);
    if radius == 0.0 {
        return vec![
            (rect.x, rect.y),
            (rect.x + rect.width, rect.y),
            (rect.x + rect.width, rect.y + rect.height),
            (rect.x, rect.y + rect.height),
        ];
    }

    let mut points = Vec::with_capacity((ROUNDED_RECT_CORNER_SEGMENTS + 1) * 4);
    let corners = [
        (
            rect.x + rect.width - radius,
            rect.y + radius,
            -std::f32::consts::FRAC_PI_2,
        ),
        (
            rect.x + rect.width - radius,
            rect.y + rect.height - radius,
            0.0,
        ),
        (
            rect.x + radius,
            rect.y + rect.height - radius,
            std::f32::consts::FRAC_PI_2,
        ),
        (rect.x + radius, rect.y + radius, std::f32::consts::PI),
    ];
    static DIRECTIONS: std::sync::OnceLock<[(f32, f32); (ROUNDED_RECT_CORNER_SEGMENTS + 1) * 4]> =
        std::sync::OnceLock::new();
    let directions = DIRECTIONS.get_or_init(|| {
        let starts = [
            -std::f32::consts::FRAC_PI_2,
            0.0,
            std::f32::consts::FRAC_PI_2,
            std::f32::consts::PI,
        ];
        std::array::from_fn(|index| {
            let corner = index / (ROUNDED_RECT_CORNER_SEGMENTS + 1);
            let step = index % (ROUNDED_RECT_CORNER_SEGMENTS + 1);
            let angle = starts[corner]
                + std::f32::consts::FRAC_PI_2 * step as f32 / ROUNDED_RECT_CORNER_SEGMENTS as f32;
            (angle.cos(), angle.sin())
        })
    });
    for ((center_x, center_y, _), arc) in corners.into_iter().zip(
        directions
            .as_chunks::<{ ROUNDED_RECT_CORNER_SEGMENTS + 1 }>()
            .0
            .iter(),
    ) {
        for &(cos, sin) in arc {
            points.push((center_x + radius * cos, center_y + radius * sin));
        }
    }
    points
}

pub(super) fn push_dashed_rect_border(quads: &mut Vec<Quad>, rect: RectPx, color: [f32; 3]) {
    let dash: f32 = 6.0;
    let gap: f32 = 4.0;
    let mut horizontal = |y: f32| {
        let mut x = rect.x;
        while x < rect.x + rect.width {
            quads.push(Quad::from_rect(
                RectPx {
                    x,
                    y,
                    width: dash.min(rect.x + rect.width - x),
                    height: 1.0,
                },
                color,
            ));
            x += dash + gap;
        }
    };
    horizontal(rect.y);
    horizontal(rect.y + rect.height - 1.0);
    let mut y = rect.y;
    while y < rect.y + rect.height {
        let height = dash.min(rect.y + rect.height - y);
        for x in [rect.x, rect.x + rect.width - 1.0] {
            quads.push(Quad::from_rect(
                RectPx {
                    x,
                    y,
                    width: 1.0,
                    height,
                },
                color,
            ));
        }
        y += dash + gap;
    }
}

pub(super) fn draw_header_chip(
    label: &str,
    x: f32,
    y: f32,
    quads: &mut ControlPainter<'_>,
    text: &mut Vec<TextRun>,
) -> anyhow::Result<RectPx> {
    Ok({
        let rect = RectPx {
            x,
            y,
            width: measured_text_run_width_px(
                label,
                design_tokens::typography::MICRO_SIZE,
                TextFace::Mono,
            )? + 14.0,
            height: 20.0,
        };
        push_rounded_rect_with_border(
            quads,
            rect,
            design_tokens::chrome::SURFACE_01,
            design_tokens::chrome::BORDER_STRONG,
            1.0,
            design_tokens::radius::SM,
        );
        draw_text(
            label,
            rect.x + 7.0,
            rect.y + 5.0,
            design_tokens::typography::MICRO_SIZE,
            TEXT_MUTED,
            TextFace::Mono,
            text,
        );
        rect
    })
}

pub(super) fn draw_search_icon(x: f32, y: f32, quads: &mut ControlPainter<'_>) {
    quads.ellipse_fill(
        RectPx {
            x,
            y,
            width: 10.0,
            height: 10.0,
        },
        TEXT_MUTED,
        16,
    );
    quads.ellipse_fill(
        RectPx {
            x: x + 2.0,
            y: y + 2.0,
            width: 6.0,
            height: 6.0,
        },
        design_tokens::chrome::SURFACE_02,
        16,
    );
    quads.push(Quad {
        points: [
            (x + 8.0, y + 8.0),
            (x + 9.2, y + 7.0),
            (x + 13.0, y + 11.0),
            (x + 11.8, y + 12.0),
        ],
        color: TEXT_MUTED,
    });
}

pub(super) fn draw_choice_control(
    label: &str,
    rect: RectPx,
    focused: bool,
    available: bool,
    quads: &mut ControlPainter<'_>,
    text: &mut Vec<TextRun>,
) {
    push_rounded_rect_with_border(
        quads,
        rect,
        design_tokens::chrome::SURFACE_02,
        if focused {
            design_tokens::chrome::STATUS_INFO
        } else {
            design_tokens::chrome::BORDER_STRONG
        },
        if focused { 2.0 } else { 1.0 },
        5.0,
    );
    if !available {
        push_dashed_rect_border(quads, rect, design_tokens::chrome::BORDER_STRONG);
    }
    let visible_label = if available {
        std::borrow::Cow::Borrowed(label)
    } else {
        std::borrow::Cow::Owned(format!("{label} · unavailable"))
    };
    draw_text_clipped(
        &visible_label,
        rect.x + 12.0,
        rect.y + 8.0,
        design_tokens::typography::CAPTION_SIZE,
        if available { TEXT_PRIMARY } else { TEXT_MUTED },
        TextFace::Ui,
        RectPx {
            width: (rect.width - if available { 22.0 } else { 0.0 }).max(0.0),
            ..rect
        },
        text,
    );
    text.last_mut().expect("choice label").layout_size = Some((rect.width, rect.height));
    if available {
        draw_text(
            "v",
            rect.x + rect.width - 17.0,
            rect.y + 8.0,
            design_tokens::typography::MICRO_SIZE,
            TEXT_MUTED,
            TextFace::Ui,
            text,
        );
    }
}

pub(super) fn draw_boolean_control(
    value: bool,
    label: &str,
    rect: RectPx,
    focused: bool,
    available: bool,
    quads: &mut ControlPainter<'_>,
    text: &mut Vec<TextRun>,
) {
    let switch = RectPx {
        x: rect.x,
        y: rect.y + 4.0,
        width: 38.0,
        height: 20.0,
    };
    push_rounded_rect_with_border(
        quads,
        switch,
        if value {
            TEXT_ACCENT
        } else {
            design_tokens::chrome::SURFACE_03
        },
        if value {
            TEXT_ACCENT
        } else {
            design_tokens::chrome::BORDER_STRONG
        },
        1.0,
        10.0,
    );
    if !available {
        push_dashed_rect_border(quads, switch, design_tokens::chrome::BORDER_STRONG);
    }
    quads.ellipse_fill(
        RectPx {
            x: switch.x + if value { 21.0 } else { 3.0 },
            y: switch.y + 3.0,
            width: 14.0,
            height: 14.0,
        },
        if value {
            design_tokens::chrome::BG_BASE
        } else {
            TEXT_MUTED
        },
        16,
    );
    let visible_label = if available {
        std::borrow::Cow::Borrowed(label)
    } else {
        std::borrow::Cow::Owned(format!("{label} · unavailable"))
    };
    draw_text(
        &visible_label,
        switch.x + 46.0,
        rect.y + 8.0,
        design_tokens::typography::MICRO_SIZE,
        if available {
            TEXT_SECONDARY
        } else {
            TEXT_MUTED
        },
        TextFace::Mono,
        text,
    );
    if focused {
        push_rect_border(quads, rect, design_tokens::chrome::STATUS_INFO, 2.0);
    }
}

/// What the shared button box is currently saying about itself.
///
/// `selected` and `focused` are DIFFERENT facts, and the prototypes mark them
/// differently: selection RECOLOURS the control — accent edge and accent text
/// for a segment, per the ratified `schematic-authoring-states-study.html`
/// cells K1 (line 348) and K2 (line 372) — while keyboard focus is the
/// OUTLINED ring standing clear of that edge. A control can be both at once,
/// and the two marks stay legible together because one is fill-adjacent and
/// the other is an offset annulus. A surface that conflates them paints a
/// keyboard-focus ring on a control holding no keyboard focus, which is what
/// the ring's whole visual job denies.
///
/// Selection here is NOT the row idiom (`--acc-tint` fill plus an
/// `inset 2px 0 0 var(--acc)` left bar — `surface-studies.css` `.row.sel`,
/// `.res.sel`, `.picker .pr.on`). An earlier revision of this primitive
/// imported that idiom for the coordinate-entry segments and was rejected
/// against K1/K2, which govern this control.
#[derive(Clone, Copy, Default)]
pub(super) struct ButtonChrome {
    pub(super) focused: bool,
    pub(super) selected: bool,
    pub(super) available: bool,
    /// A member of a segmented control - coordinate entry's Absolute/Delta
    /// pair - which the prototypes mark DIFFERENTLY from a standalone `.btn`.
    pub(super) segmented: bool,
}

/// `.btn{border-radius:5px}` — `preferences-window.html` (ratified under
/// PM037) and the library and schematic studies all agree on 5px.
pub(super) const BUTTON_RADIUS: f32 = 5.0;

/// Segmented-control members run at 3px, not `.btn`'s 5px — the owning
/// ratified prototype `schematic-authoring-states-study.html` states it twice,
/// in cell K1 line 348 and cell K2 line 372.
pub(super) const SEGMENT_RADIUS: f32 = 3.0;

/// The shared button BOX, without a label.
///
/// Callers that own their own type ramp draw their own label over this. The
/// library surfaces run their buttons at 16px inside the Place Component
/// picker and 12px elsewhere, so one hard-coded label size here would
/// silently rescale them; `button` below is the labelled form and is what a
/// caller with no size of its own should use.
pub(super) fn push_button_chrome(
    quads: &mut ControlPainter<'_>,
    rect: RectPx,
    chrome: ButtonChrome,
) {
    // SELECTION follows the owning ratified prototype, not the row idiom.
    // `schematic-authoring-states-study.html` states the rule twice, with the
    // roles swapped between cells, which is what makes it a rule rather than
    // one reading: K1:348 marks the selected segment
    // `color:var(--acc);border:1px solid var(--acc);border-radius:3px` and the
    // unselected one `color:var(--tx3);border:1px solid var(--bd-sub)`, and
    // K2:371-372 swaps exactly those two. So a selected segment recolours its
    // EDGE and its TEXT; it takes no `--acc-tint` fill and no inset left bar.
    // Those belonged to the ROW idiom (`.row.sel`, `.res.sel`, `.picker .pr.on`),
    // which this control is not, and an earlier revision of this primitive
    // imported them here in error.
    //
    // Keyboard focus remains the DISTINCT annulus below: selection recolours
    // the edge, focus stands clear of it, and a control can show both at once
    // without either reading as the other.
    let fill = design_tokens::chrome::SURFACE_02;
    let radius = if chrome.segmented {
        SEGMENT_RADIUS
    } else {
        BUTTON_RADIUS
    };
    // A standalone `.btn` keeps `border:1px solid var(--bd-str)` whether or
    // not it is focused, adding the focus mark as an outline rather than
    // recolouring its edge. A segment's resting edge is the SUBTLE token
    // instead, and its selected edge is the accent. The unavailable variant's
    // dashed edge still takes the focus hue, because it states the control's
    // nature and is the only mark that surface has.
    let border = if chrome.selected {
        design_tokens::chrome::ACCENT
    } else if chrome.segmented {
        design_tokens::chrome::BORDER_SUBTLE
    } else {
        design_tokens::chrome::BORDER_STRONG
    };
    if chrome.available {
        push_rounded_rect_with_border(quads, rect, fill, border, 1.0, radius);
    } else {
        quads.push(Quad::from_rect(rect, fill));
        push_dashed_rect_border(
            quads,
            rect,
            if chrome.focused {
                design_tokens::chrome::STATUS_INFO
            } else {
                design_tokens::chrome::BORDER_STRONG
            },
        );
    }
    if chrome.focused {
        push_focus_ring(quads, rect, design_tokens::chrome::STATUS_INFO, radius);
    }
}

pub(super) fn button(
    label: &str,
    rect: RectPx,
    focused: bool,
    available: bool,
    quads: &mut ControlPainter<'_>,
    text: &mut Vec<TextRun>,
) {
    labelled_button(
        label,
        rect,
        ButtonChrome {
            focused,
            selected: false,
            available,
            segmented: false,
        },
        quads,
        text,
    );
}

pub(super) fn labelled_button(
    label: &str,
    rect: RectPx,
    chrome: ButtonChrome,
    quads: &mut ControlPainter<'_>,
    text: &mut Vec<TextRun>,
) {
    push_button_chrome(quads, rect, chrome);
    // K1 recolours the selected segment's TEXT as well as its edge
    // (`color:var(--acc)`), so the label is part of the selection mark, not
    // just the box around it.
    let ink = if !chrome.available {
        TEXT_MUTED
    } else if chrome.selected {
        design_tokens::chrome::ACCENT
    } else if chrome.segmented {
        // K1:349 and K2:371 both give the UNSELECTED segment
        // `color:var(--tx3)`, and `--tx3` is #717885, which is TEXT_MUTED
        // (design_tokens.rs:28). An unselected segment therefore recedes in
        // ink as well as in edge; only a standalone button keeps TEXT_PRIMARY.
        TEXT_MUTED
    } else {
        TEXT_PRIMARY
    };
    draw_text_clipped(
        label,
        rect.x + 9.0,
        rect.y + (rect.height - design_tokens::typography::CAPTION_SIZE) * 0.5 - 1.0,
        design_tokens::typography::CAPTION_SIZE,
        ink,
        TextFace::Ui,
        rect,
        text,
    );
    text.last_mut().expect("button label").layout_size = Some((rect.width, rect.height));
}

pub(super) fn draw_preference_control(
    control: &datum_gui_protocol::GlobalPreferenceControlUi,
    right: f32,
    y: f32,
    focused: bool,
    available: bool,
    quads: &mut ControlPainter<'_>,
    text: &mut Vec<TextRun>,
) -> anyhow::Result<RectPx> {
    Ok({
        use datum_gui_protocol::GlobalPreferenceControlUi;

        match control {
            GlobalPreferenceControlUi::Boolean {
                value,
                off_label,
                on_label,
            } => {
                let width = if available { 78.0 } else { 138.0 };
                let rect = RectPx {
                    x: right - width,
                    y,
                    width,
                    height: 28.0,
                };
                draw_boolean_control(
                    *value,
                    if *value { on_label } else { off_label },
                    rect,
                    focused,
                    available,
                    quads,
                    text,
                );
                rect
            }
            GlobalPreferenceControlUi::SingleChoice { value, choices } => {
                let label = choices
                    .iter()
                    .find(|(candidate, _)| candidate == value)
                    .map(|(_, label)| label.as_str())
                    .unwrap_or(value);
                let measured_label = if available {
                    std::borrow::Cow::Borrowed(label)
                } else {
                    std::borrow::Cow::Owned(format!("{label} · unavailable"))
                };
                let width = (measured_text_run_width_px(
                    &measured_label,
                    design_tokens::typography::CAPTION_SIZE,
                    TextFace::Ui,
                )? + 34.0)
                    .max(58.0);
                let rect = RectPx {
                    x: right - width,
                    y,
                    width,
                    height: 30.0,
                };
                draw_choice_control(label, rect, focused, available, quads, text);
                rect
            }
            GlobalPreferenceControlUi::Integer { value, suffix, .. } => {
                let rect = control_rect(right, y, 112.0);
                draw_choice_control(
                    &format!("{value}{suffix}"),
                    rect,
                    focused,
                    available,
                    quads,
                    text,
                );
                rect
            }
            GlobalPreferenceControlUi::Identity { value, placeholder } => {
                let rect = control_rect(right, y, 178.0);
                draw_choice_control(
                    value.as_deref().unwrap_or(placeholder),
                    rect,
                    focused,
                    available,
                    quads,
                    text,
                );
                rect
            }
            GlobalPreferenceControlUi::Structured {
                value_summary,
                action_label,
            } => {
                let rect = control_rect(right, y, 178.0);
                button(
                    &if value_summary.is_empty() {
                        action_label.clone()
                    } else {
                        format!("{value_summary} · {action_label}")
                    },
                    rect,
                    focused,
                    available,
                    quads,
                    text,
                );
                rect
            }
        }
    })
}

fn control_rect(right: f32, y: f32, width: f32) -> RectPx {
    RectPx {
        x: right - width,
        y,
        width,
        height: 30.0,
    }
}

/// Shared native-dialog scrollbar paint; geometry and capture come from one owner.
pub(super) fn paint_scrollbar(
    scroll: &datum_gui_viewport::scroll::ScrollViewport,
    quads: &mut Vec<Quad>,
) {
    for (rect, color) in [
        (scroll.track(), design_tokens::chrome::SURFACE_01),
        (scroll.thumb(), TEXT_SECONDARY),
    ] {
        if let Some(r) = rect {
            quads.push(Quad::from_rect(
                RectPx {
                    x: r.x,
                    y: r.y,
                    width: r.width,
                    height: r.height,
                },
                color,
            ));
        }
    }
}

#[cfg(test)]
mod label_bounds_tests {
    use super::*;

    #[test]
    fn long_control_labels_preserve_choice_affordance_and_button_bounds() {
        let mut cache = ControlMeshCache::default();
        let mut quads = Vec::new();
        let mut text = Vec::new();
        let rect = RectPx {
            x: 25.5,
            y: 10.25,
            width: 100.0,
            height: 30.0,
        };
        for available in [true, false] {
            text.clear();
            draw_choice_control(
                &"long value ".repeat(30),
                rect,
                true,
                available,
                &mut ControlPainter::new(&mut quads, &mut cache, 1.5),
                &mut text,
            );
            let bounds = text[0].clip_bounds.expect("choice value is bounded");
            assert_eq!(bounds.x, rect.x);
            assert_eq!(bounds.width, if available { 78.0 } else { 100.0 });
            assert_eq!(
                text.iter().filter(|run| run.text == "v").count(),
                usize::from(available)
            );
            text.clear();
            button(
                &"long action ".repeat(30),
                rect,
                true,
                available,
                &mut ControlPainter::new(&mut quads, &mut cache, 1.5),
                &mut text,
            );
            assert_eq!(text[0].clip_bounds, Some(rect));
        }
    }
}
