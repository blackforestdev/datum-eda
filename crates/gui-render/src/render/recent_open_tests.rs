use super::*;
use datum_gui_protocol::RecentOpenState;
use std::time::{Duration, Instant};

#[test]
fn opening_a_recent_project_names_it_after_the_grace_interval() {
    let mut state = ReviewWorkspaceState::unopened();
    for (ms, reduced, label, seconds) in [
        (120, false, false, None),
        (250, false, true, None),
        (2_000, false, true, None),
        (10_750, false, true, Some(10)),
        (250, true, true, Some(0)),
    ] {
        state.ui.recent_open = Some(RecentOpenState::Opening {
            name: "today_project01".into(),
            path: "/projects/today_project01".into(),
            started: Instant::now(),
            elapsed: Duration::from_millis(ms),
        });
        state.ui.global_preferences.reduced_motion = reduced;
        let scene = PreparedScene::from_workspace_for_surface(
            &state,
            1280,
            800,
            1.0,
            CameraState::fit_to_bounds(&state.scene.bounds),
            &RetainedScene::empty(),
        )
        .unwrap();
        let labels = scene
            .menu_overlay_text_runs
            .iter()
            .map(|r| r.text.as_str())
            .collect::<Vec<_>>();
        assert_eq!(labels.contains(&"Opening today_project01…"), label);
        assert_eq!(
            labels
                .iter()
                .find(|s| s.starts_with("opening for "))
                .copied(),
            seconds.map(|s| format!("opening for {s}s")).as_deref()
        );
        assert!(!scene.text_runs.iter().any(|r| r.text == "No Project open"));
    }
}

#[test]
fn reduced_motion_keeps_the_ring_stationary_and_the_accessible_status_quiet() {
    let mut state = ReviewWorkspaceState::unopened();
    let mut snapshot = |ms, reduced| {
        state.ui.global_preferences.reduced_motion = reduced;
        let open = RecentOpenState::Opening {
            name: "today_project01".into(),
            path: "/projects/today_project01".into(),
            started: Instant::now(),
            elapsed: Duration::from_millis(ms),
        };
        let nodes = open.accessibility_nodes(true);
        state.ui.recent_open = Some(open);
        let frame = PreparedScene::from_workspace_for_surface(
            &state,
            1280,
            800,
            1.0,
            CameraState::fit_to_bounds(&state.scene.bounds),
            &RetainedScene::empty(),
        )
        .unwrap();
        let elapsed = frame
            .menu_overlay_text_runs
            .iter()
            .find(|r| r.text.starts_with("opening for "))
            .map(|r| r.text.clone());
        (frame.menu_overlay_vertices, nodes, elapsed)
    };
    let (first, nodes, early) = snapshot(250, true);
    let (later, later_nodes, readout) = snapshot(11_500, true);
    assert!(!first.is_empty());
    assert_eq!(first, later);
    assert_eq!(early.as_deref(), Some("opening for 0s"));
    assert_eq!(readout.as_deref(), Some("opening for 11s"));
    assert_eq!(nodes, later_nodes);
    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0].name, "Opening today_project01…");
    assert_eq!(
        nodes[0].role,
        datum_gui_protocol::GlobalPreferencesAccessibleRole::Status
    );
    assert_ne!(snapshot(250, false).0, snapshot(375, false).0);
}

#[test]
fn moved_project_names_the_recorded_directory_and_exposes_both_recovery_controls() {
    let mut state = ReviewWorkspaceState::unopened();
    state.ui.recent_open = Some(RecentOpenState::Failed {
        name: "today_project01".into(),
        path: "/projects/today_project01".into(),
        reason: "The recorded directory is missing.".into(),
        missing: true,
        back_focused: false,
    });
    let scene = PreparedScene::from_workspace_for_surface(
        &state,
        1600,
        1000,
        1.25,
        CameraState::fit_to_bounds(&state.scene.bounds),
        &RetainedScene::empty(),
    )
    .unwrap();
    let rows = scene
        .menu_overlay_text_runs
        .iter()
        .map(|r| r.text.as_str())
        .collect::<Vec<_>>();
    for label in [
        "Can’t find today_project01",
        "/projects/today_project01",
        "The recorded directory is missing.",
        "Locate…",
        "Back to Start",
    ] {
        assert!(rows.contains(&label), "{label}");
    }
    for action in [HitTarget::RecentOpenLocate, HitTarget::RecentOpenBack] {
        let hit = scene
            .hit_regions
            .iter()
            .find(|h| h.target == action)
            .unwrap()
            .rect;
        assert_eq!(
            scene.hit_test(hit.x + hit.width / 2.0, hit.y + hit.height / 2.0),
            Some(&action)
        );
    }
}

#[test]
fn maximized_dock_and_minimum_width_keep_recent_feedback_and_recovery_reachable() {
    let mut state = ReviewWorkspaceState::unopened();
    state.ui.active_dock_tab = Some(datum_gui_protocol::DockTab::Terminal);
    for (width, maximized) in [
        (1280, true),
        (MIN_TITLE_BAR_WIDTH as u32, false),
        (MIN_TITLE_BAR_WIDTH as u32, true),
    ] {
        state.ui.terminal_maximized = maximized;
        let frame = |state: &ReviewWorkspaceState| {
            PreparedScene::from_workspace_for_surface(
                state,
                width,
                600,
                1.0,
                CameraState::fit_to_bounds(&state.scene.bounds),
                &RetainedScene::empty(),
            )
            .unwrap()
        };
        state.ui.recent_open = Some(RecentOpenState::Opening {
            name: "today_project01".into(),
            path: "/projects/today_project01".into(),
            started: Instant::now(),
            elapsed: Duration::from_secs(5),
        });
        let opening = frame(&state);
        let labels = opening
            .menu_overlay_text_runs
            .iter()
            .map(|run| run.text.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(labels.replace(' ', "").contains("Openingtoday_project01…"));
        assert!(labels.contains("opening for 5s"));
        state.ui.recent_open = Some(RecentOpenState::Failed {
            name: "today_project01".into(),
            path: "/projects/today_project01".into(),
            reason: "The recorded directory is missing.".into(),
            missing: true,
            back_focused: false,
        });
        let failed = frame(&state);
        let mut targets = Vec::new();
        for (label, target) in [
            ("Locate…", HitTarget::RecentOpenLocate),
            ("Back to Start", HitTarget::RecentOpenBack),
        ] {
            assert!(
                failed
                    .menu_overlay_text_runs
                    .iter()
                    .any(|r| r.text == label)
            );
            let rect = failed
                .hit_regions
                .iter()
                .find(|h| h.target == target)
                .unwrap()
                .rect;
            assert!(
                rect.width >= measured_text_run_width_px(label, 13.0, TextFace::UiMedium).unwrap()
            );
            assert!(rect.x >= 0.0 && rect.x + rect.width <= width as f32);
            assert_eq!(
                failed.hit_test(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5),
                Some(&target)
            );
            targets.push(rect);
        }
        if width == MIN_TITLE_BAR_WIDTH as u32 {
            assert!(targets[1].y >= targets[0].y + targets[0].height);
        }
    }
}
