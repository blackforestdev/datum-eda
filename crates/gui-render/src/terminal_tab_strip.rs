use datum_gui_protocol::{DockTab, ReviewWorkspaceState, TerminalTabState};

use super::{
    HitRegion, HitTarget, PANEL_BG, PANEL_CARD_BORDER, Quad, RectPx, TEXT_ACCENT, TEXT_MUTED,
    TEXT_PRIMARY, TextFace, TextRun, design_tokens, draw_text, estimated_text_run_width_px,
    push_rect_border, truncate_text,
};
use crate::terminal_session_chrome::{
    render_terminal_clipboard_write_controls, render_terminal_lifecycle_controls,
    render_terminal_link_controls, terminal_clipboard_write_controls_width,
    terminal_lifecycle_controls_width, terminal_link_controls_width,
};

#[path = "terminal_context_chrome.rs"]
mod context;
pub(crate) use context::fit_end;

pub(super) const TAB_GAP_PX: f32 = 8.0;
const CLOSE_WIDTH_PX: f32 = 28.0;
const PLUS_WIDTH_PX: f32 = 20.0;
const MIN_TAB_WIDTH_PX: f32 = 56.0;
const MAX_TAB_WIDTH_PX: f32 = 152.0;
const TAB_STRIP_ROW_HEIGHT_PX: f32 = 44.0;
const LIFECYCLE_CHROME_HEIGHT_PX: f32 = 26.0;
const LIFECYCLE_LABEL_SIZE_PX: f32 = 11.0;
const LIFECYCLE_CONTROL_SIZE_PX: f32 = 10.5;
const TEXT_LINE_HEIGHT_SCALE: f32 = 1.22;
// IBM Plex Mono reserves descender space below these mostly ascender-only
// lifecycle labels. Centering the typographic line box alone therefore leaves
// the visible glyph ink high; this optical correction centers what users see.
const LIFECYCLE_OPTICAL_CENTER_OFFSET_PX: f32 = 1.5;

pub(super) fn lifecycle_chrome_rect(strip: RectPx, x: f32, width: f32) -> RectPx {
    RectPx {
        x,
        y: strip.y + (TAB_STRIP_ROW_HEIGHT_PX - LIFECYCLE_CHROME_HEIGHT_PX) * 0.5,
        width,
        height: LIFECYCLE_CHROME_HEIGHT_PX,
    }
}

pub(super) fn centered_text_top(rect: RectPx, size: f32) -> f32 {
    rect.y
        + (rect.height - size * TEXT_LINE_HEIGHT_SCALE) * 0.5
        + LIFECYCLE_OPTICAL_CENTER_OFFSET_PX
}

pub(super) fn render_terminal_tab_strip(
    state: &ReviewWorkspaceState,
    strip: RectPx,
    display_scale: f32,
    panel_quads: &mut Vec<Quad>,
    text_runs: &mut Vec<TextRun>,
    hit_regions: &mut Vec<HitRegion>,
) {
    let starts = (panel_quads.len(), text_runs.len(), hit_regions.len());
    let viewport = RectPx {
        height: strip.height.clamp(0.0, TAB_STRIP_ROW_HEIGHT_PX),
        ..strip
    };
    let routine_hint = "Ctrl+Shift+T new terminal   \u{00B7}   Ctrl+K palette";
    let lifecycle_label = state
        .ui
        .terminal
        .application_shutdown_blocked
        .as_deref()
        .or_else(|| {
            (!matches!(
                state.ui.terminal.status.as_str(),
                "running" | "running · no Project bound"
            ))
            .then_some(state.ui.terminal.status.as_str())
            .filter(|status| *status != "No Project open" || state.ui.recent_open.is_none())
        })
        .or(state.ui.terminal.project_open_cleanup_failure.as_deref())
        .map(|label| {
            if state.ui.terminal.session_context.is_some() && label.starts_with("close terminal?") {
                "close terminal?"
            } else {
                label
            }
        });
    let link_confirmation = lifecycle_label
        .is_none()
        .then_some(state.ui.terminal.link_confirmation.as_ref())
        .flatten();
    let clipboard_confirmation = lifecycle_label
        .is_none()
        .then_some(state.ui.terminal.clipboard_confirmation.as_ref())
        .flatten();
    let search_active = state.ui.terminal.search.active
        && lifecycle_label.is_none()
        && clipboard_confirmation.is_none()
        && link_confirmation.is_none();
    let selected_context = state.ui.terminal.session_context.as_ref();
    let mut trailing_width = if lifecycle_label.is_some()
        || clipboard_confirmation.is_some()
        || link_confirmation.is_some()
        || search_active
    {
        (strip.width * 0.46).clamp(320.0, 620.0)
    } else if selected_context.is_some() {
        0.0
    } else {
        estimated_text_run_width_px(routine_hint, 11.5, TextFace::Mono) - 16.0
    };
    if selected_context.is_some()
        && let Some(label) = lifecycle_label
    {
        let controls = terminal_lifecycle_controls_width(
            &state.ui.terminal.status,
            state.ui.terminal.application_shutdown_blocked.as_deref(),
            state.ui.terminal.project_open_cleanup_failure.as_deref(),
        );
        trailing_width = (context::width(label) + controls + 24.0)
            .clamp(controls + 40.0, (strip.width * 0.6).max(controls + 40.0));
    }
    let trailing_x = strip.x + strip.width - 12.0 - trailing_width;
    let tab_y = strip.y + 6.0;
    let tab_height = (viewport.height - 6.0).max(0.0);
    let mut x = strip.x + 12.0;
    let tabs = &state.ui.terminal.tabs;

    if tabs.is_empty() {
        let label = state
            .ui
            .terminal
            .title
            .as_deref()
            .map(|title| truncate_text(title, 16))
            .unwrap_or_else(|| "terminal".to_string());
        let width = (estimated_text_run_width_px(&label, 12.5, TextFace::Ui) - 16.0
            + design_tokens::spacing::SP_04 * 2.0)
            .clamp(MIN_TAB_WIDTH_PX, MAX_TAB_WIDTH_PX);
        let rect = RectPx {
            x,
            y: tab_y,
            width,
            height: tab_height,
        };
        render_tab(label.as_str(), true, rect, panel_quads, text_runs);
        hit_regions.push(HitRegion {
            target: HitTarget::TerminalTab,
            rect,
        });
        x += width + TAB_GAP_PX;
    } else {
        let available = (trailing_x - x - PLUS_WIDTH_PX - TAB_GAP_PX).max(MIN_TAB_WIDTH_PX);
        let tab_width = if selected_context.is_some() {
            context::tab_width(strip, tabs.len(), trailing_width)
        } else {
            (available / tabs.len() as f32 - TAB_GAP_PX).clamp(MIN_TAB_WIDTH_PX, MAX_TAB_WIDTH_PX)
        };
        let tab_origin_x = x;
        for tab in tabs {
            let rect = RectPx {
                x,
                y: tab_y,
                width: tab_width,
                height: tab_height,
            };
            let label = if selected_context.is_some() {
                context::tab_label(tab, tab_width)
            } else {
                top_tab_label(tab, tab_width)
            };
            let is_drag_source = state
                .ui
                .terminal_tab_drag
                .as_ref()
                .is_some_and(|drag| drag.session_id == tab.session_id);
            render_tab(
                label.as_str(),
                !is_drag_source
                    && tab.active
                    && matches!(state.ui.active_dock_tab, Some(DockTab::Terminal)),
                rect,
                panel_quads,
                text_runs,
            );
            if tab.active
                && !is_drag_source
                && state.ui.active_dock_tab.is_none()
                && let Some(run) = text_runs.last_mut()
            {
                run.color = TEXT_PRIMARY;
            }
            if is_drag_source {
                push_rect_border(panel_quads, rect, PANEL_CARD_BORDER, 1.0);
            }
            hit_regions.push(HitRegion {
                target: HitTarget::TerminalSessionTab(tab.session_id.clone()),
                rect: RectPx {
                    width: rect.width - CLOSE_WIDTH_PX,
                    ..rect
                },
            });
            let close = RectPx {
                x: rect.x + rect.width - CLOSE_WIDTH_PX,
                width: CLOSE_WIDTH_PX,
                ..rect
            };
            draw_text(
                "×",
                close.x + 7.0,
                close.y + 6.0,
                15.5,
                if is_drag_source {
                    TEXT_MUTED
                } else if state.ui.hovered_terminal_close_session_id.as_deref()
                    == Some(tab.session_id.as_str())
                {
                    TEXT_ACCENT
                } else if tab.active {
                    TEXT_PRIMARY
                } else {
                    TEXT_MUTED
                },
                TextFace::Ui,
                text_runs,
            );
            hit_regions.push(HitRegion {
                target: HitTarget::TerminalSessionClose(tab.session_id.clone()),
                rect: close,
            });
            x += tab_width + TAB_GAP_PX;
        }
        if let Some(drag) = state.ui.terminal_tab_drag.as_ref()
            && let Some((source_index, tab)) = tabs
                .iter()
                .enumerate()
                .find(|(_, tab)| tab.session_id == drag.session_id)
        {
            if let Some(target_index) = drag
                .target_session_id
                .as_ref()
                .and_then(|target| tabs.iter().position(|tab| &tab.session_id == target))
            {
                let target_x = tab_origin_x + target_index as f32 * (tab_width + TAB_GAP_PX);
                let marker_x = if target_index < source_index {
                    target_x - TAB_GAP_PX * 0.5
                } else {
                    target_x + tab_width + TAB_GAP_PX * 0.5
                };
                panel_quads.push(Quad::from_rect(
                    RectPx {
                        x: marker_x - 1.0,
                        y: tab_y + 2.0,
                        width: 2.0,
                        height: (tab_height - 4.0).max(1.0),
                    },
                    TEXT_ACCENT,
                ));
            }
            let ghost = RectPx {
                x: ((drag.pointer_x - drag.grab_offset_x) / display_scale)
                    .clamp(tab_origin_x, (trailing_x - tab_width).max(tab_origin_x)),
                y: tab_y - 3.0,
                width: tab_width,
                height: tab_height,
            };
            panel_quads.push(Quad::from_rect(ghost, design_tokens::chrome::SURFACE_01));
            push_rect_border(panel_quads, ghost, TEXT_ACCENT, 1.0);
            draw_text(
                &top_tab_label(tab, tab_width),
                ghost.x + design_tokens::spacing::SP_04,
                ghost.y + 8.0,
                12.5,
                TEXT_PRIMARY,
                TextFace::Ui,
                text_runs,
            );
            draw_text(
                "×",
                ghost.x + ghost.width - CLOSE_WIDTH_PX + 7.0,
                ghost.y + 6.0,
                15.5,
                TEXT_MUTED,
                TextFace::Ui,
                text_runs,
            );
        }
    }

    let plus = RectPx {
        x,
        y: tab_y,
        width: PLUS_WIDTH_PX,
        height: tab_height,
    };
    draw_text(
        "+",
        plus.x + 6.0,
        plus.y + 7.0,
        14.0,
        TEXT_MUTED,
        TextFace::Mono,
        text_runs,
    );
    hit_regions.push(HitRegion {
        target: HitTarget::TerminalSessionNew,
        rect: plus,
    });
    crate::hit_clipping::clip_content(
        panel_quads,
        text_runs,
        hit_regions,
        starts.0,
        starts.1,
        starts.2,
        RectPx {
            width: (trailing_x - TAB_GAP_PX - strip.x).clamp(0.0, viewport.width),
            ..viewport
        },
    );
    if let Some(context) = selected_context {
        context::render(
            context,
            viewport,
            plus.x + plus.width + TAB_GAP_PX,
            trailing_x
                - if trailing_width > 0.0 {
                    TAB_GAP_PX
                } else {
                    0.0
                },
            text_runs,
        );
    }
    let chrome_starts = (panel_quads.len(), text_runs.len(), hit_regions.len());
    if let Some(label) = lifecycle_label {
        let chrome = lifecycle_chrome_rect(strip, trailing_x, trailing_width);
        panel_quads.push(Quad::from_rect(chrome, PANEL_BG));
        push_rect_border(panel_quads, chrome, PANEL_CARD_BORDER, 1.0);
        let controls_width = terminal_lifecycle_controls_width(
            &state.ui.terminal.status,
            state.ui.terminal.application_shutdown_blocked.as_deref(),
            state.ui.terminal.project_open_cleanup_failure.as_deref(),
        );
        let label_columns = (((chrome.width - controls_width - 20.0) / 7.0) as usize).max(1);
        let label = if selected_context.is_some() {
            context::end_ellipsis(label, chrome.width - controls_width - 20.0)
        } else {
            truncate_text(label, label_columns)
        };
        draw_text(
            &label,
            chrome.x + 8.0,
            centered_text_top(chrome, LIFECYCLE_LABEL_SIZE_PX),
            LIFECYCLE_LABEL_SIZE_PX,
            TEXT_PRIMARY,
            TextFace::Mono,
            text_runs,
        );
        render_terminal_lifecycle_controls(
            chrome,
            centered_text_top(chrome, LIFECYCLE_CONTROL_SIZE_PX),
            &state.ui.terminal.status,
            state.ui.terminal.application_shutdown_blocked.as_deref(),
            state.ui.terminal.project_open_cleanup_failure.as_deref(),
            text_runs,
            hit_regions,
        );
    } else if let Some(clipboard) = clipboard_confirmation {
        let chrome = lifecycle_chrome_rect(strip, trailing_x, trailing_width);
        panel_quads.push(Quad::from_rect(chrome, PANEL_BG));
        push_rect_border(panel_quads, chrome, TEXT_ACCENT, 1.0);
        let label_columns = (((chrome.width - terminal_clipboard_write_controls_width() - 20.0)
            / 7.0) as usize)
            .max(1);
        let selection = match clipboard.selection {
            datum_gui_protocol::TerminalClipboardSelection::Clipboard => "clipboard",
            datum_gui_protocol::TerminalClipboardSelection::Primary => "primary selection",
        };
        let label = format!(
            "Program requests copying {} bytes to {selection}",
            clipboard.byte_count
        );
        draw_text(
            &truncate_text(&label, label_columns),
            chrome.x + 8.0,
            centered_text_top(chrome, LIFECYCLE_LABEL_SIZE_PX),
            LIFECYCLE_LABEL_SIZE_PX,
            TEXT_PRIMARY,
            TextFace::Mono,
            text_runs,
        );
        render_terminal_clipboard_write_controls(
            chrome,
            centered_text_top(chrome, LIFECYCLE_CONTROL_SIZE_PX),
            text_runs,
            hit_regions,
        );
    } else if let Some(link) = link_confirmation {
        let chrome = lifecycle_chrome_rect(strip, trailing_x, trailing_width);
        panel_quads.push(Quad::from_rect(chrome, PANEL_BG));
        push_rect_border(panel_quads, chrome, TEXT_ACCENT, 1.0);
        let label_columns =
            (((chrome.width - terminal_link_controls_width() - 20.0) / 7.0) as usize).max(1);
        let label = format!("Open link? {}", link.target);
        draw_text(
            &truncate_text(&label, label_columns),
            chrome.x + 8.0,
            centered_text_top(chrome, LIFECYCLE_LABEL_SIZE_PX),
            LIFECYCLE_LABEL_SIZE_PX,
            TEXT_PRIMARY,
            TextFace::Mono,
            text_runs,
        );
        render_terminal_link_controls(
            chrome,
            centered_text_top(chrome, LIFECYCLE_CONTROL_SIZE_PX),
            text_runs,
            hit_regions,
        );
    } else if search_active {
        let chrome = lifecycle_chrome_rect(strip, trailing_x, trailing_width);
        panel_quads.push(Quad::from_rect(chrome, PANEL_BG));
        push_rect_border(panel_quads, chrome, TEXT_ACCENT, 1.0);
        let search = &state.ui.terminal.search;
        let label = if search.query.is_empty() {
            format!("Find:  {}", search.status)
        } else {
            format!("Find: {}  ·  {}", search.query, search.status)
        };
        let columns = ((chrome.width - 16.0) / 7.0) as usize;
        draw_text(
            &truncate_text(&label, columns.max(1)),
            chrome.x + 8.0,
            centered_text_top(chrome, LIFECYCLE_LABEL_SIZE_PX),
            LIFECYCLE_LABEL_SIZE_PX,
            TEXT_PRIMARY,
            TextFace::Mono,
            text_runs,
        );
    } else if selected_context.is_none() {
        draw_text(
            routine_hint,
            trailing_x,
            tab_y + 8.0,
            11.5,
            TEXT_MUTED,
            TextFace::Mono,
            text_runs,
        );
    }
    crate::hit_clipping::clip_content(
        panel_quads,
        text_runs,
        hit_regions,
        chrome_starts.0,
        chrome_starts.1,
        chrome_starts.2,
        viewport,
    );
}

pub(super) fn top_tab_label(tab: &TerminalTabState, tab_width: f32) -> String {
    let attention = if tab.unread_bell_count > 0 {
        " !"
    } else if tab.unread_output {
        " •"
    } else {
        ""
    };
    let available_chars = (((tab_width - CLOSE_WIDTH_PX - 16.0) / 7.0) as usize).max(1);
    let label_chars = available_chars
        .saturating_sub(attention.chars().count())
        .max(1);
    format!("{}{}", truncate_text(&tab.label, label_chars), attention)
}

fn render_tab(
    label: &str,
    active: bool,
    rect: RectPx,
    panel_quads: &mut Vec<Quad>,
    text_runs: &mut Vec<TextRun>,
) {
    if active {
        panel_quads.push(Quad::from_rect(rect, design_tokens::chrome::SURFACE_01));
        panel_quads.push(Quad::from_rect(
            RectPx {
                height: 2.0,
                ..rect
            },
            TEXT_ACCENT,
        ));
    }
    draw_text(
        label,
        rect.x + design_tokens::spacing::SP_04,
        rect.y + 8.0,
        12.5,
        if active { TEXT_PRIMARY } else { TEXT_MUTED },
        TextFace::Ui,
        text_runs,
    );
}

#[cfg(test)]
mod project_open_tests {
    use super::*;

    #[test]
    fn rejected_cleanup_has_real_retry_hit_without_hiding_active_close_question() {
        for close in [false, true] {
            let mut state = datum_gui_protocol::load_fixture_workspace_state();
            state.ui.terminal.project_open_cleanup_failure =
                Some("Open Project terminal cleanup failed: owned child remains".into());
            state.ui.terminal.status = if close {
                "close terminal? Enter confirms; Escape cancels"
            } else {
                "running"
            }
            .into();
            let (mut quads, mut text, mut hits) = (Vec::new(), Vec::new(), Vec::new());
            render_terminal_tab_strip(
                &state,
                RectPx {
                    x: 0.0,
                    y: 0.0,
                    width: 1400.0,
                    height: 44.0,
                },
                1.0,
                &mut quads,
                &mut text,
                &mut hits,
            );
            assert!(
                hits.iter()
                    .any(|hit| hit.target == HitTarget::TerminalSessionRetryTermination)
            );
            assert!(
                !hits
                    .iter()
                    .any(|hit| hit.target == HitTarget::TerminalSessionForceKillActive)
            );
            if close {
                assert!(
                    text.iter()
                        .any(|run| run.text.starts_with("close terminal?"))
                );
                assert!(
                    hits.iter()
                        .any(|hit| hit.target == HitTarget::TerminalSessionTerminateActive)
                );
                assert!(
                    hits.iter()
                        .any(|hit| hit.target == HitTarget::TerminalShutdownCancel)
                );
            } else {
                assert!(
                    text.iter()
                        .any(|run| run.text.starts_with("Open Project terminal cleanup failed"))
                );
                assert!(
                    !hits
                        .iter()
                        .any(|hit| hit.target == HitTarget::TerminalSessionTerminateActive)
                );
                assert!(
                    !hits
                        .iter()
                        .any(|hit| hit.target == HitTarget::TerminalShutdownCancel)
                );
            }
        }
    }
}

#[cfg(test)]
#[path = "terminal_tab_strip_tests.rs"]
mod terminal_tab_strip_tests;
