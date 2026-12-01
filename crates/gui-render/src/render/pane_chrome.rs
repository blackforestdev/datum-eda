use super::{
    BoardSurfaceRole, PANEL_CARD_BORDER, PaneRect, Quad, REVIEW_ROW_ACTIVE_BG, RectPx, ShellLayout,
    TEXT_ACCENT, TEXT_MUTED, TEXT_PRIMARY, TextFace, TextRun, VIEWPORT_BG, board_surface_color,
    design_tokens, draw_text, draw_text_clipped, estimated_text_run_width_px, inset_rect,
    push_rect_border,
};
use crate::global_preferences_primitives::ControlPainter;

/// Render the workspace pane tiling described by the `WorkspaceLayout` tree:
/// walk its leaf set (generalized to N leaves, nested H/V splits, and zoom) and
/// draw one header per leaf, each divider, and a per-content canvas. Every leaf
/// carries real chrome (header band, title, tool cluster, focus differentiation);
/// the focused leaf gets the accent frame + focus dot. The BOARD scene leaf's
/// canvas is the world scene (the single retained world buffer, scissored to its
/// `scene_viewport`) — it renders the PCB regardless of focus, so the board stays
/// visible while another pane is focused. Every other pane is a labeled
/// placeholder under the single-live-scene model: a Schematic leaf shows
/// "Schematic (coming)", and any ADDITIONAL Board leaf (not the scene leaf) shows
/// "Inactive \u{00B7} click to focus". No world geometry is emitted for
/// placeholders; idle real-content snapshots are deferred to the P2.2 multi-scene
/// GPU pass.
pub(super) fn render_viewport_panes(
    layout: &ShellLayout,
    state: &datum_gui_protocol::ReviewWorkspaceState,
    panel_quads: &mut ControlPainter<'_>,
    text_runs: &mut Vec<TextRun>,
) -> crate::resource_consumers::Consumers {
    let scale = crate::text_presentation::chrome_scale::Scale::for_layout(layout);
    let starts = (panel_quads.len(), text_runs.len());
    let consumers = render_viewport_panes_logical(
        &scale.logical_layout(layout.clone()),
        state,
        panel_quads,
        text_runs,
    );
    scale.quads(&mut panel_quads[starts.0..]);
    scale.text_geometry(&mut text_runs[starts.1..]);
    consumers
}

fn render_viewport_panes_logical(
    layout: &ShellLayout,
    state: &datum_gui_protocol::ReviewWorkspaceState,
    panel_quads: &mut ControlPainter<'_>,
    text_runs: &mut Vec<TextRun>,
) -> crate::resource_consumers::Consumers {
    use crate::resource_consumers::{Consumer, Consumers};
    let mut consumers = Consumers::default();
    let panes = layout.viewport_panes(&state.ui.layout);
    // The leaf that hosts the live board scene (focus-independent). Its canvas gets
    // the substrate + world PCB; any other board leaf is an inactive placeholder.
    let scene_leaf_id = panes.scene_leaf_id();
    // Tool cluster of the layout pane (the active tool is the first entry). A
    // non-focused pane renders the same cluster dimmed to read as available-but-
    // -inactive rather than owned.
    const PANE_TOOLS: [&str; 5] = ["S", "M", "R", "V", "Z"];
    // Focus is the single source of truth: it drives the per-pane header chrome
    // here and (context-follows-focus) which document the side panels read.
    for leaf in &panes.panes {
        let text_start = text_runs.len();
        consumers.insert(match leaf.content {
            datum_gui_protocol::PaneContent::Board => Consumer::Board,
            datum_gui_protocol::PaneContent::Schematic => Consumer::Schematic,
            datum_gui_protocol::PaneContent::Library => Consumer::Library,
            datum_gui_protocol::PaneContent::Revision(_) => Consumer::Revision,
        });
        let focused = leaf.id == panes.focused;
        let has_schematic_scene =
            datum_gui_protocol::camera_scene_for_pane(state, leaf.id).is_some();
        let is_scene_leaf = Some(leaf.id) == scene_leaf_id;
        let title = match leaf.content {
            datum_gui_protocol::PaneContent::Library => "Library Browser",
            datum_gui_protocol::PaneContent::Board => "Board \u{00B7} Layout",
            datum_gui_protocol::PaneContent::Schematic => "Schematic",
            datum_gui_protocol::PaneContent::Revision(
                datum_gui_protocol::RevisionPane::Surface(surface),
            ) => surface.label(),
            datum_gui_protocol::PaneContent::Revision(
                datum_gui_protocol::RevisionPane::Witness,
            ) => "Canonical witness",
        };
        // Board scene leaf: the world scene renders into `scene_viewport`, which is
        // inset 16px inside the pane frame (layout.rs). Paint the whole pane canvas
        // with the board substrate FIRST — before the header + pink focus frame — so
        // that inset margin is a shader quad matching the scene field. Without it the
        // margin fell through to the render-pass CLEAR color; the surface is sRGB and
        // the clear is gamma-encoded while shader quads are not, so the cleared
        // margin resolved ~3x brighter and read as a spurious grey border around the
        // board. Drawing it before the header/frame keeps the pink focus frame and
        // header on top; the scene underlay/world paint over the interior. Done for
        // the board scene leaf whether or not it is focused, so the PCB pane never
        // reverts to a placeholder when focus moves away.
        if is_scene_leaf {
            let pane = &leaf.rect;
            let canvas = RectPx {
                x: pane.frame.x,
                y: pane.header.y + pane.header.height,
                width: pane.frame.width,
                height: (pane.frame.height - pane.header.height).max(0.0),
            };
            panel_quads.push(Quad::from_rect(
                canvas,
                board_surface_color(BoardSurfaceRole::InnerField),
            ));
        }
        let native_header =
            datum_gui_protocol::inspector_context::pane_header(state, leaf.id, leaf.content);
        render_pane_header(
            &leaf.rect,
            native_header.as_ref().map_or(title, |header| {
                if leaf.content == datum_gui_protocol::PaneContent::Schematic
                    && has_schematic_scene
                    && state
                        .schematic_documents
                        .panes
                        .get(&leaf.id)
                        .and_then(|key| state.schematic_documents.row(key))
                        .is_some()
                {
                    "" // Qualified breadcrumb runs and hits are composed together in pane_tools.
                } else {
                    header.0.as_str()
                }
            }),
            native_header.as_ref().map(|header| header.1.as_str()),
            (
                if native_header.is_some() {
                    &[]
                } else {
                    &PANE_TOOLS
                },
                if leaf.content == datum_gui_protocol::PaneContent::Schematic {
                    crate::menu_chrome::pane_tools::reserve_for(
                        state,
                        leaf.id,
                        leaf.rect.header,
                        focused,
                    )
                } else if leaf.content == datum_gui_protocol::PaneContent::Board {
                    crate::menu_chrome::pane_tools::board_reserve(leaf.rect.header)
                } else {
                    0.0
                },
            ),
            focused,
            panel_quads,
            text_runs,
        );
        match leaf.content {
            // Every resolved schematic pane has its own surface pass. Give each
            // the substrate underlay; only missing source uses the placeholder.
            datum_gui_protocol::PaneContent::Schematic if has_schematic_scene => {
                let pane = &leaf.rect;
                let canvas = RectPx {
                    x: pane.frame.x,
                    y: pane.header.y + pane.header.height,
                    width: pane.frame.width,
                    height: (pane.frame.height - pane.header.height).max(0.0),
                };
                panel_quads.push(Quad::from_rect(
                    canvas,
                    board_surface_color(BoardSurfaceRole::InnerField),
                ));
            }
            datum_gui_protocol::PaneContent::Schematic => {
                render_pane_placeholder(
                    &leaf.rect,
                    if state.schematic_documents.project.is_some() {
                        "Source unavailable"
                    } else {
                        "Schematic (coming)"
                    },
                    panel_quads,
                    text_runs,
                );
            }
            // A Board leaf that is NOT the live scene leaf (e.g. a second board pane
            // in a split) cannot render live under single-live-scene; label it so it
            // reads as intentional, not blank. Idle real-content snapshots land with
            // the P2.2 multi-scene pass.
            datum_gui_protocol::PaneContent::Board if !is_scene_leaf => {
                render_pane_placeholder(
                    &leaf.rect,
                    "Inactive \u{00B7} click to focus",
                    panel_quads,
                    text_runs,
                );
            }
            // Board scene leaf canvas is painted above (before the header/frame);
            // the world PCB renders into it.
            datum_gui_protocol::PaneContent::Board => {}
            datum_gui_protocol::PaneContent::Library
            | datum_gui_protocol::PaneContent::Revision(_) => {}
        }
        TextRun::annotate(
            &mut text_runs[text_start..],
            crate::TextOrigin::Viewport(leaf.id),
        );
    }
    // Divider gutters between split siblings. They never overlap a pane frame
    // (each sits in the reserved gutter span), so painting them after the panes
    // is order-safe.
    for divider in &panes.dividers {
        panel_quads.push(Quad::from_rect(divider.rect, PANEL_CARD_BORDER));
    }
    consumers
}

/// Paint a non-live pane's placeholder canvas: a VIEWPORT_BG fill beneath the
/// header with a centered `caption`. The world underlay pass is scissored to the
/// single FOCUSED Board leaf's scene, so any other pane (a Schematic leaf, or a
/// non-focused Board leaf under the single-live-scene model) never receives that
/// underlay; we paint its canvas explicitly as a panel quad here so it reads as a
/// real (empty) canvas awaiting content, not bare chrome. No world geometry is
/// emitted (labeled placeholder only).
fn render_pane_placeholder(
    pane: &PaneRect,
    caption: &str,
    panel_quads: &mut Vec<Quad>,
    text_runs: &mut Vec<TextRun>,
) {
    let starts = (panel_quads.len(), text_runs.len());
    let canvas = RectPx {
        x: pane.frame.x,
        y: pane.header.y + pane.header.height,
        width: pane.frame.width,
        height: (pane.frame.height - pane.header.height).max(0.0),
    };
    panel_quads.push(Quad::from_rect(canvas, VIEWPORT_BG));
    let cap_size = design_tokens::typography::DATA_SIZE;
    let cap_w = estimated_text_run_width_px(caption, cap_size, TextFace::Mono) - 16.0;
    let cap_x = (pane.scene.x + (pane.scene.width - cap_w) * 0.5).max(canvas.x + 12.0);
    let cap_y = pane.scene.y + (pane.scene.height - cap_size) * 0.5;
    draw_text(
        caption,
        cap_x,
        cap_y,
        cap_size,
        TEXT_MUTED,
        TextFace::Mono,
        text_runs,
    );
    if let Some(run) = text_runs.last_mut() {
        run.layout_size = Some((
            (canvas.x + canvas.width - 12.0 - cap_x).max(1.0),
            (canvas.y + canvas.height - cap_y).max(1.0),
        ));
    }
    crate::hit_clipping::clip_content(
        panel_quads,
        text_runs,
        &mut Vec::new(),
        starts.0,
        starts.1,
        0,
        canvas,
    );
}

/// Render one pane's header chrome. Focused = today's lightened header (#16181f)
/// + active tool cluster + accent focus dot + inset ACCENT pane frame. Unfocused
///   = muted (recessed) header fill, dimmed tools, no accent frame, no focus dot —
///   so a glance distinguishes the focused document that owns the Inspector/Layers
///   (context-follows-focus) from the passive one.
fn render_pane_header(
    pane: &PaneRect,
    title: &str,
    detail: Option<&str>,
    tools: (&[&str], f32),
    focused: bool,
    panel_quads: &mut ControlPainter<'_>,
    text_runs: &mut Vec<TextRun>,
) {
    let (tools, tools_reserved) = tools;
    let quad_start = panel_quads.len();
    let text_start = text_runs.len();
    let header = pane.header;
    // Focused pane: lightened header background (~#16181f). Unfocused: a darker,
    // recessed fill (BG_BASE) so it reads as the passive document.
    const PANE_HEADER_FOCUS: [f32; 3] = [
        0x16 as f32 / 255.0,
        0x18 as f32 / 255.0,
        0x1F as f32 / 255.0,
    ];
    let header_fill = if focused {
        PANE_HEADER_FOCUS
    } else {
        design_tokens::chrome::BG_BASE
    };
    panel_quads.push(Quad::from_rect(header, header_fill));
    // Bottom hairline only (no boxed outline), on both panes.
    panel_quads.push(Quad::from_rect(
        RectPx {
            x: header.x,
            y: header.y + header.height - 1.0,
            width: header.width,
            height: 1.0,
        },
        PANEL_CARD_BORDER,
    ));
    // Small pane glyph, then the pane title with a middot separator. The glyph
    // reads accent when focused, muted-border when passive.
    let glyph = RectPx {
        x: header.x + design_tokens::spacing::SP_04,
        y: header.y + 11.0,
        width: 11.0,
        height: 9.0,
    };
    panel_quads.push(Quad::from_rect(
        glyph,
        if focused {
            REVIEW_ROW_ACTIVE_BG
        } else {
            design_tokens::chrome::SURFACE_02
        },
    ));
    push_rect_border(
        panel_quads,
        glyph,
        if focused {
            TEXT_ACCENT
        } else {
            PANEL_CARD_BORDER
        },
        1.0,
    );
    // Right edge available for header content. Reserve the focus-dot zone on the
    // focused pane so nothing overlaps it. A pane shrunk by a divider-drag resize
    // must CLIP its header content here instead of spilling the title/tools into
    // the adjacent (enlarged) pane — the panel/text passes are not scissored
    // per-pane, so overflow would otherwise float over the neighbor's header.
    let title_bounds =
        crate::menu_chrome::pane_tools::title_bounds(header, tools_reserved, focused);
    let title_x = title_bounds.x;
    let content_right = title_bounds.x + title_bounds.width;
    draw_text_clipped(
        title,
        title_x,
        header.y
            + if detail.is_some() {
                2.0
            } else {
                design_tokens::spacing::SP_03
            },
        if detail.is_some() {
            10.0
        } else {
            design_tokens::typography::DATA_SIZE
        },
        if focused { TEXT_PRIMARY } else { TEXT_MUTED },
        TextFace::Mono,
        RectPx {
            x: title_x,
            y: header.y,
            width: (content_right - title_x).max(0.0),
            height: header.height,
        },
        text_runs,
    );
    // A narrow pane clips its single-line title; it must not wrap into the
    // canvas below the header. Shaping extent and visible clip are independent.
    if let Some(run) = text_runs.last_mut() {
        run.layout_size = Some((
            estimated_text_run_width_px(title, run.size, run.face),
            header.height,
        ));
    }
    if let Some(detail) = detail {
        draw_text_clipped(
            detail,
            title_x,
            header.y + 16.0,
            9.0,
            TEXT_MUTED,
            TextFace::Ui,
            RectPx {
                x: title_x,
                y: header.y,
                width: (content_right - title_x).max(0.0),
                height: header.height,
            },
            text_runs,
        );
        // DEV-B: keep the detail on ONE visible line, exactly as the title above.
        // Without forcing the shaping width a long detail wraps inside the
        // fixed-height header and the wrapped 2nd/3rd line is clipped by the
        // header bottom (text silently lost, worse when a resize narrows the
        // pane). The natural width keeps it one line; the clip rect trims it at
        // the right edge instead of spilling or wrapping.
        if let Some(run) = text_runs.last_mut() {
            run.layout_size = Some((
                estimated_text_run_width_px(detail, run.size, run.face),
                header.height,
            ));
        }
    }
    // Tool cluster after the measured pane-title width. Buttons render on the
    // interactive SURFACE_02; the focused pane's active tool gets the accent
    // tint + accent border. On the unfocused pane the whole cluster is dimmed
    // (recessed fill, subtle border, muted label) to read as passive.
    // (Letter placeholders are an accepted Phase-1 interim: the chrome path
    // only emits axis-aligned quads, so the five vector tool icons and true
    // 5px corner rounding are a tracked fidelity gap.)
    let title_w =
        estimated_text_run_width_px(title, design_tokens::typography::DATA_SIZE, TextFace::Mono)
            - 16.0;
    let mut x = title_x + title_w + design_tokens::spacing::SP_04;
    for (i, label) in tools.iter().enumerate() {
        // The active tool is the first entry, and only on the focused pane.
        let active = focused && i == 0;
        let rect = RectPx {
            x,
            y: header.y + 3.0,
            width: 25.0,
            height: 25.0,
        };
        // Cull tool buttons that would overflow the pane (after a resize shrank
        // it): x only grows, so once one does not fit, none after it will. This
        // stops the tool cluster bleeding into the adjacent pane's header.
        if rect.x + rect.width > content_right {
            break;
        }
        let fill = if active {
            REVIEW_ROW_ACTIVE_BG
        } else if focused {
            design_tokens::chrome::SURFACE_02
        } else {
            // Passive pane: recessed fill so tools read as dimmed, not clickable.
            design_tokens::chrome::BG_BASE
        };
        panel_quads.push(Quad::from_rect(rect, fill));
        push_rect_border(
            panel_quads,
            rect,
            if active {
                TEXT_ACCENT
            } else {
                PANEL_CARD_BORDER
            },
            1.0,
        );
        draw_text(
            label,
            rect.x + 8.0,
            rect.y + 7.0,
            design_tokens::typography::CAPTION_SIZE,
            if active { TEXT_ACCENT } else { TEXT_MUTED },
            if active {
                TextFace::UiMedium
            } else {
                TextFace::Mono
            },
            text_runs,
        );
        x += 27.0;
    }
    // Focused pane only: right-aligned accent focus dot (this pane owns the
    // tools + Inspector) and a ~1.5px inset ACCENT frame around the whole pane.
    // The unfocused pane emits neither, so focus is unambiguous.
    if focused {
        let dot = RectPx {
            x: header.x + header.width - design_tokens::spacing::SP_04 - 7.0,
            y: header.y + (header.height - 7.0) * 0.5,
            width: 7.0,
            height: 7.0,
        };
        panel_quads.convex_ellipse_fill(dot, TEXT_ACCENT, 24);
    }
    // All header paint shares one ancestor bound, including glyphs and the
    // focus indicator. The pane-wide focus frame remains outside this clip.
    crate::hit_clipping::clip_content(
        panel_quads,
        text_runs,
        &mut Vec::new(),
        quad_start,
        text_start,
        0,
        header,
    );
    if focused {
        let pane_frame = inset_rect(pane.frame, 1.0, 1.0, 1.0, 1.0);
        push_rect_border(panel_quads, pane_frame, TEXT_ACCENT, 1.5);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::global_preferences_primitives::ControlMeshCache;

    #[test]
    fn placeholder_captions_stay_in_their_own_canvas() {
        for width in [1.0, 25.0, 800.0] {
            let pane = PaneRect {
                frame: RectPx {
                    x: 30.0,
                    y: 40.0,
                    width,
                    height: 200.0,
                },
                header: RectPx {
                    x: 30.0,
                    y: 40.0,
                    width,
                    height: 31.0,
                },
                scene: RectPx {
                    x: 46.0,
                    y: 82.0,
                    width: (width - 32.0).max(0.0),
                    height: 142.0,
                },
            };
            let mut quads = Vec::new();
            let mut text = Vec::new();
            render_pane_placeholder(&pane, "Inactive · click to focus", &mut quads, &mut text);
            assert!(!text.is_empty());
            for run in &text {
                let clip = run.clip_bounds.expect("placeholder ancestor clip");
                assert!(clip.x >= pane.frame.x && clip.x + clip.width <= pane.frame.x + width);
                assert!(clip.y >= pane.header.y + pane.header.height);
                assert!(clip.y + clip.height <= pane.frame.y + pane.frame.height);
            }
        }
    }

    #[test]
    fn constrained_pane_headers_clip_all_paint_without_clipping_the_focus_frame() {
        for width in [1.0, 12.0, 28.0, 100.0, 800.0] {
            for focused in [false, true] {
                let header = RectPx {
                    x: 30.25,
                    y: 40.5,
                    width,
                    height: 31.0,
                };
                let pane = PaneRect {
                    header,
                    frame: RectPx {
                        height: 200.0,
                        ..header
                    },
                    scene: header,
                };
                let mut quads = Vec::new();
                let mut text = Vec::new();
                let mut cache = ControlMeshCache::default();
                render_pane_header(
                    &pane,
                    "Board · Layout",
                    None,
                    (&["S", "M", "R", "V", "Z"], 0.0),
                    focused,
                    &mut ControlPainter::new(&mut quads, &mut cache, 1.0),
                    &mut text,
                );
                // The final four border quads belong to the whole pane.
                let header_end = quads.len() - if focused { 4 } else { 0 };
                for quad in &quads[..header_end] {
                    for &(x, y) in &quad.points {
                        assert!(x >= header.x && x <= header.x + header.width);
                        assert!(y >= header.y && y <= header.y + header.height);
                    }
                }
                for run in &text {
                    let clip = run
                        .clip_bounds
                        .expect("header text must share ancestor clip");
                    assert!(clip.x >= header.x && clip.x + clip.width <= header.x + header.width);
                    assert!(clip.y >= header.y && clip.y + clip.height <= header.y + header.height);
                }
                if focused {
                    assert!(quads[header_end..].iter().any(|quad| {
                        quad.points
                            .iter()
                            .any(|&(_, y)| y > header.y + header.height)
                    }));
                }
            }
        }
    }

    #[test]
    fn production_pane_headers_reuse_the_shared_focus_indicator() {
        let state = datum_gui_protocol::load_fixture_workspace_state();
        let mut cache = ControlMeshCache::default();
        for width in [1280, 1281, 1400] {
            let layout = ShellLayout::for_surface(width, 800, 1.0, None);
            let mut quads = Vec::new();
            render_viewport_panes(
                &layout,
                &state,
                &mut ControlPainter::new(&mut quads, &mut cache, 1.0),
                &mut Vec::new(),
            );
            assert!(!quads.is_empty());
            assert_eq!(
                cache.builds, 1,
                "pane relocation must not retessellate the dot"
            );
        }
    }
}

#[cfg(test)]
#[path = "pane_context_tests.rs"]
mod pane_context_tests;
