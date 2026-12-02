//! Main-window Open Recent feedback uses the editor when it has room.
use super::*;
use crate::global_preferences_primitives::{
    ControlMeshCache, ControlPainter, button, push_rounded_rect_with_border,
};
use datum_gui_protocol::RecentOpenState;
use std::f32::consts::TAU;
use std::time::Duration;

#[allow(clippy::too_many_arguments)]
pub(super) fn render(
    state: &ReviewWorkspaceState,
    layout: &ShellLayout,
    controls: &mut ControlMeshCache,
    scale: f32,
    quads: &mut Vec<Quad>,
    text: &mut Vec<TextRun>,
    hits: &mut Vec<HitRegion>,
) -> anyhow::Result<()> {
    let Some(open) = &state.ui.recent_open else {
        return Ok(());
    };
    let editor = layout.viewport.scale_by(1.0 / scale);
    // A maximized dock can leave the editor with zero height. Borrow the main
    // body for the feedback layer without resizing or closing the user's dock.
    let area = if editor.width >= 260.0 && editor.height >= 220.0 {
        editor
    } else {
        let top = layout.top_menu_bar.y + layout.top_menu_bar.height;
        RectPx {
            x: layout.top_menu_bar.x,
            y: top,
            width: layout.top_menu_bar.width,
            height: (layout.status_bar.y - top).max(0.0),
        }
        .scale_by(1.0 / scale)
    };
    let starts = (quads.len(), text.len(), hits.len());
    let mut painter = ControlPainter::new(quads, controls, scale);
    match open {
        RecentOpenState::Opening { elapsed, .. } => {
            if *elapsed < RecentOpenState::GRACE {
                return Ok(());
            }
            painter.push(Quad::from_rect(area, VIEWPORT_BG));
            activity(
                &open.title(),
                *elapsed,
                state.ui.global_preferences.reduced_motion,
                area,
                &mut painter,
                text,
            )?;
        }
        RecentOpenState::Failed {
            path,
            reason,
            missing,
            back_focused,
            ..
        } => {
            painter.push(Quad::from_rect(area, VIEWPORT_BG));
            let compact = area.width < 300.0;
            let margin = if compact { 6.0 } else { 18.0 };
            let padding = if compact { 10.0 } else { 22.0 };
            let width = (area.width - 2.0 * margin).clamp(1.0, 424.0);
            let inner = (width - 2.0 * padding).max(1.0);
            let title_lines = control_text::wrap_text_words_sized(
                &open.title(),
                inner,
                16.0,
                TextFace::UiStrong,
            )?;
            let back_label = RecentOpenState::back_label(state.project_unopened);
            let button_width = |label| {
                measured_text_run_width_px(label, 13.0, TextFace::UiMedium)
                    .map(|width| width + 26.0)
            };
            let locate_width = button_width("Locate…")?;
            let back_width = button_width(back_label)?;
            let stacked = *missing && locate_width + 9.0 + back_width > inner;
            let extra_row = if stacked { 36.0 } else { 0.0 };
            let path_lines = control_text::wrap_text_sized(
                &path.to_string_lossy(),
                inner,
                12.0,
                TextFace::Mono,
            )?;
            let reason_lines =
                control_text::wrap_text_words_sized(reason, inner, 13.0, TextFace::Ui)?;
            let height = (100.0
                + 25.0 * title_lines.len() as f32
                + 16.0 * path_lines.len() as f32
                + 19.0 * reason_lines.len() as f32
                + extra_row)
                .min(area.height);
            let card = RectPx {
                x: area.x + (area.width - width) / 2.0,
                y: area.y + (area.height - height) / 2.0,
                width,
                height,
            };
            push_rounded_rect_with_border(
                &mut painter,
                card,
                PANEL_BG,
                design_tokens::chrome::STATUS_WARN,
                1.0,
                12.0,
            );
            let left = card.x + padding;
            let mut y = card.y + 18.0;
            let button_y = card.y + card.height - 46.0 - extra_row;
            let body = RectPx {
                x: left,
                y,
                width: inner,
                height: (button_y - y - 8.0).max(0.0),
            };
            for line in title_lines {
                draw_text_clipped(
                    &line,
                    left,
                    y,
                    16.0,
                    TEXT_PRIMARY,
                    TextFace::UiStrong,
                    body,
                    text,
                );
                y += 25.0;
            }
            for line in path_lines {
                draw_text_clipped(&line, left, y, 12.0, TEXT_MUTED, TextFace::Mono, body, text);
                y += 16.0;
            }
            y += 8.0;
            for line in reason_lines {
                draw_text_clipped(
                    &line,
                    left,
                    y,
                    13.0,
                    TEXT_SECONDARY,
                    TextFace::Ui,
                    body,
                    text,
                );
                y += 19.0;
            }
            let mut x = left;
            let mut y = button_y;
            for (label, target, focus, width) in [
                (
                    "Locate…",
                    HitTarget::RecentOpenLocate,
                    !back_focused,
                    locate_width,
                ),
                (
                    back_label,
                    HitTarget::RecentOpenBack,
                    *back_focused || !missing,
                    back_width,
                ),
            ] {
                if target == HitTarget::RecentOpenLocate && !missing {
                    continue;
                }
                let rect = RectPx {
                    x,
                    y,
                    width: width.min(inner),
                    height: 30.0,
                };
                button(label, rect, focus, true, &mut painter, text);
                hits.push(HitRegion { rect, target });
                if stacked {
                    y += extra_row;
                } else {
                    x += rect.width + 9.0;
                }
            }
        }
    }
    hit_clipping::clip_content(&mut painter, text, hits, starts.0, starts.1, starts.2, area);
    global_preferences_dialog::dialog_coordinates::scale_output(
        &mut painter,
        text,
        hits,
        starts,
        scale,
    );
    Ok(())
}

fn activity(
    title: &str,
    elapsed: Duration,
    reduced: bool,
    area: RectPx,
    out: &mut Vec<Quad>,
    text: &mut Vec<TextRun>,
) -> anyhow::Result<()> {
    let width = measured_text_run_width_px(title, 16.0, TextFace::UiMedium)?;
    let left = area.x + ((area.width - width - 62.0) * 0.5).max(4.0);
    let available = (area.x + area.width - left - 62.0).max(1.0);
    let title_lines = if width <= available {
        vec![title.to_owned()]
    } else {
        control_text::wrap_text_words_sized(title, available, 16.0, TextFace::UiMedium)?
    };
    let title_height = title_lines.len() as f32 * 20.0;
    // Reserve the readout line so its appearance doesn't displace the activity row.
    let cy = area.y + area.height * 0.5 - 14.0;
    let cx = left + 24.0;
    let phase = if reduced {
        0.0
    } else {
        (elapsed.as_millis() % 900) as f32 / 900.0 * TAU
    };
    arc(
        out,
        cx,
        cy,
        0.0,
        TAU,
        design_tokens::chrome::BORDER_STRONG,
        64,
    );
    arc(out, cx, cy, phase, TAU / 3.0, TEXT_ACCENT, 22);
    for (index, line) in title_lines.iter().enumerate() {
        draw_text_clipped(
            line,
            left + 62.0,
            cy - title_height * 0.5 + index as f32 * 20.0,
            16.0,
            TEXT_PRIMARY,
            TextFace::UiMedium,
            area,
            text,
        );
    }
    if reduced || elapsed >= RecentOpenState::SHOW_ELAPSED {
        let label = format!("opening for {}s", elapsed.as_secs());
        let width = measured_text_run_width_px(&label, 12.0, TextFace::Mono)?;
        draw_text_clipped(
            &label,
            area.x + (area.width - width) * 0.5,
            cy + 37.0_f32.max(title_height * 0.5 + 8.0),
            12.0,
            TEXT_MUTED,
            TextFace::Mono,
            area,
            text,
        );
    }
    Ok(())
}

fn arc(
    out: &mut Vec<Quad>,
    cx: f32,
    cy: f32,
    start: f32,
    sweep: f32,
    color: [f32; 3],
    steps: usize,
) {
    let edge = |i: usize| {
        let (sin, cos) = (start + sweep * i as f32 / steps as f32).sin_cos();
        [
            (cx + 21.7 * cos, cy + 21.7 * sin),
            (cx + 16.7 * cos, cy + 16.7 * sin),
        ]
    };
    let mut prev = edge(0);
    for i in 1..=steps {
        let next = edge(i);
        out.push(Quad {
            points: [prev[0], next[0], next[1], prev[1]],
            color,
        });
        prev = next;
    }
}
