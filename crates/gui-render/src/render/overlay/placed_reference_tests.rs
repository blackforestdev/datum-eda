use super::*;

#[test]
fn pcb_reference_hit_envelope_uses_rendered_run_and_clips_strokes_to_its_pane() {
    let pane = RectPx {
        x: 40.,
        y: 0.,
        width: 100.,
        height: 90.,
    };
    let mut runs = Vec::new();
    draw_text_clipped(
        "R2",
        35.,
        55.,
        12.,
        [1.; 3],
        TextFace::Mono,
        pane,
        &mut runs,
    );
    let width = measured_text_run_width_px("R2", 12., TextFace::Mono).unwrap();
    let hit = bounds(&[], &runs, pane, 1.).unwrap();
    assert_eq!(hit.x, 40.);
    assert_eq!(hit.y, 55.);
    assert!((hit.width - (width - 5.)).abs() < 0.001);
    assert!(hit.contains(35. + width - 0.1, 62.));
    assert!(!hit.contains(35. + width + 1., 62.));
    let slab = RectPx {
        x: 130.,
        y: 80.,
        width: 40.,
        height: 25.,
    };
    assert_eq!(
        bounds(&[Quad::from_rect(slab, [1.; 3])], &[], pane, 1.),
        slab.intersect(pane)
    );
    assert!(bounds(&[], &[], pane, 1.).is_none());
}

#[test]
fn selected_board_reference_uses_the_scaled_authored_run_once() {
    let (_fixture, mut state) = crate::native_selection_overlay::tests::selected_state();
    let mut part = datum_gui_protocol::load_fixture_workspace_state()
        .scene
        .components[0]
        .clone();
    let package = Uuid::from_u128(17);
    let element = Uuid::from_u128(18);
    part.component_uuid = package.to_string();
    part.object_id = format!("component:{package}");
    part.source_object_uuid = package.to_string();
    part.placement_layer = "layer-1".into();
    part.position = state.scene.tracks[0].path[0];
    let SelectionTarget::Native(view) = &mut state.selection else {
        unreachable!()
    };
    let owner = datum_gui_protocol::AuthoredSelectionIdentity {
        class: datum_gui_protocol::AuthoredSelectionClass::Footprint,
        id: package,
        instance_path: Vec::new(),
    };
    view.subject = datum_gui_protocol::SelectionSubject::Object(owner.clone());
    view.members = [owner.clone()].into();
    view.authored_anchors.insert(owner.clone(), part.position);
    view.board_keys = [part.object_id.clone()].into();
    view.board_presentations = [(part.object_id.clone(), owner)].into();
    let label = "REF17";
    state.scene.component_texts.push(ComponentTextPrimitive {
        text_id: format!("placed-reference:{package}:{element}"),
        component_uuid: package.to_string(),
        layer_id: Some("layer-1".into()),
        render_role: "component_silkscreen".into(),
        text: label.into(),
        position: part.position,
        rotation_degrees: 0.,
        height_nm: 1_000_000,
        face_name: None,
        stroke_width_nm: None,
        cached_polygons: Vec::new(),
    });
    state.scene.components.push(part);
    let scale = 1.05;
    let mut upright_center = None;
    for (bearing, rotation) in [
        (0.0, TextRotation::Upright),
        (270.0, TextRotation::Right),
        (180.0, TextRotation::Inverted),
        (90.0, TextRotation::Left),
    ] {
        state
            .scene
            .component_texts
            .last_mut()
            .unwrap()
            .rotation_degrees = bearing;
        let retained = RetainedScene::from_workspace_for_surface(&state, 1600, 1000, scale);
        let mut frame = PreparedScene::from_workspace_for_surface(
            &state,
            1600,
            1000,
            scale,
            CameraState::fit_to_bounds(&state.scene.bounds),
            &retained,
        )
        .unwrap();
        let authored = frame
            .text_runs
            .iter()
            .find(|run| run.text == label)
            .unwrap()
            .clone();
        frame.append_native_selection(&state).unwrap();
        let runs: Vec<_> = frame
            .text_runs
            .iter()
            .filter(|run| run.text == label)
            .collect();
        assert_eq!(runs.len(), 1);
        let run = runs[0];
        assert_eq!(
            (run.x, run.y, run.size),
            (authored.x, authored.y, authored.size)
        );
        assert_eq!(run.clip_bounds, authored.clip_bounds);
        assert_ne!(run.color, authored.color);
        assert!(
            matches!((run.origin, run.layer), (TextOrigin::Viewport(p), TextLayer::SelectedWorkspace(s)) if p == s)
        );
        assert_eq!(run.rotation, rotation);
        assert_eq!(authored.rotation, rotation);
        let ink = crate::text_metrics::component_run_ink_bounds(run, run.size).unwrap();
        let center = (ink.x + ink.width * 0.5, ink.y + ink.height * 0.5);
        let first = upright_center.get_or_insert(center);
        assert!(
            (center.0 - first.0).abs() <= 1.0 && (center.1 - first.1).abs() <= 1.0,
            "reference ink center moved from {first:?} to {center:?} at {bearing} degrees"
        );
    }
}

#[test]
fn selected_reference_frame_preserves_strokes_and_tether_is_outside_hit() {
    let viewport = RectPx {
        x: 0.,
        y: 0.,
        width: 120.,
        height: 80.,
    };
    let ink = RectPx {
        x: 80.,
        y: 36.,
        width: 20.,
        height: 8.,
    };
    let glyph = Quad::from_rect(ink, COMPONENT_SILK);
    let mut quads = vec![glyph];
    let frame = draw_selected(&mut quads, 0, &[], (8., 40.), viewport, 1.).unwrap();
    assert_eq!(frame, inset_rect(ink, -3., -3., -3., -3.));
    assert!(!frame.contains(8., 40.));
    assert_eq!(quads.last().unwrap().points, glyph.points);
    assert_eq!(quads.last().unwrap().color, COMPONENT_SILK);
    assert!(
        quads
            .iter()
            .any(|q| q.color == design_tokens::chrome::ACCENT_TINT)
    );
    let mut dashes = Vec::new();
    crate::native_selection_overlay::owned_field_frame::draw_tether(
        &mut dashes,
        (-1e10, 40.),
        (1e10, 40.),
        viewport,
    );
    assert!((16..=19).contains(&dashes.len()));
    assert!(
        dashes
            .iter()
            .all(|q| q.points.iter().all(|(x, _)| (-1.1..=121.1).contains(x)))
    );
}

#[test]
fn selected_reference_frame_fits_final_glyphs_at_fractional_surface_scale() {
    let pane = RectPx {
        x: 0.,
        y: 0.,
        width: 900.,
        height: 800.,
    };
    let mut runs = Vec::new();
    draw_text_clipped(
        "R3",
        400.,
        380.,
        128.,
        [1.; 3],
        TextFace::Mono,
        pane,
        &mut runs,
    );
    for turn in [
        TextRotation::Upright,
        TextRotation::Right,
        TextRotation::Inverted,
        TextRotation::Left,
    ] {
        runs[0].rotation = turn;
        for scale in [1., 1.05, 1.25] {
            let frame =
                draw_selected(&mut Vec::new(), 0, &runs, (300., 500.), pane, scale).unwrap();
            let mut presented = runs.clone();
            scale_text_run_sizes(&mut presented, scale);
            let run = &presented[0];
            let ink = crate::text_metrics::component_run_ink_bounds(run, run.size).unwrap();
            assert_eq!(frame, inset_rect(ink, -14., -14., -14., -14.));
        }
    }
}
