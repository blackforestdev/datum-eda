use super::*;
use eda_engine::board::nominal_geometry::Rational;
use eda_engine::substrate::component_pad_source::process::preserved_placed_process;
use serde_json::json;
use uuid::Uuid;

#[test]
fn footprint_preview_turns_clockwise_with_openings_and_ratsnest() {
    let mut scene = load_fixture_workspace_state().scene;
    let component = scene.components[0].clone();
    let origin = component.position;
    let point = |x, y| PointNm { x, y };
    let destination = point(origin.x - 400, origin.y + 700);
    let source = point(origin.x + 300, origin.y - 100);
    let pad_id = Uuid::from_u128(1);
    let other = Uuid::from_u128(2);
    let pad = &mut scene.pads[0];
    pad.pad_uuid = pad_id.to_string();
    pad.center = source.into();
    pad.bounds = RectNm {
        min_x: source.x - 20,
        min_y: source.y - 40,
        max_x: source.x + 20,
        max_y: source.y + 40,
    };
    pad.routing_anchor = Some(point(source.x + 3, source.y + 5));
    let mut process = preserved_placed_process(&json!({
        "uuid":pad_id,"package":other,"name":"1","net":null,"position":source,"layer":1,
        "shape":"rect","width":40,"height":80, "mask_layers":[2],"paste_layers":[4],
        "solder_mask_margin_nm":5, "solder_paste_margin_nm":-2,"solder_paste_margin_ratio_ppm":0
    }))
    .unwrap();
    let root = Quadratic3::root(Rational::new(1, 2).unwrap());
    process.center_nm[0] = process.center_nm[0].add(root).unwrap();
    pad.native_process = Some(process);
    scene.pads[1].component_uuid = "other".into();
    scene.unrouted_primitives = vec![UnroutedPrimitive {
        object_id: "wire".into(),
        object_kind: "unrouted".into(),
        source_object_uuid: "wire".into(),
        endpoint_pad_uuids: Some([pad_id, other]),
        net_uuid: "net".into(),
        from_component: "U1".into(),
        from_pin: "1".into(),
        to_component: "U2".into(),
        to_pin: "2".into(),
        path: vec![source, origin],
    }];
    let mut preview = FootprintMovePreview::begin(
        &scene,
        &component.object_id,
        origin,
        AuthoringSnapState::default(),
    )
    .unwrap();
    for (turn, (x, y)) in [(100, 300), (-300, 100), (-100, -300), (300, -100)]
        .into_iter()
        .enumerate()
    {
        preview.rotate_clockwise().unwrap();
        let current = preview.scene_at(destination).unwrap();
        let center = point(destination.x + x, destination.y + y);
        let moved = &current.pads[0];
        assert_eq!(moved.center.integer_point(), Some(center));
        assert_eq!(moved.bounds.max_x - moved.bounds.min_x, 40);
        assert_eq!(moved.bounds.max_y - moved.bounds.min_y, 80);
        assert_eq!(moved.rotation_degrees, (((turn + 1) % 4) * 90) as f32);
        let process = moved.native_process.as_ref().unwrap();
        assert_eq!(process.rotation, moved.rotation_degrees as i32);
        if turn == 0 {
            assert_eq!(
                process.center_nm[1],
                Quadratic3::rational(Rational::integer(i128::from(center.y)))
                    .add(root)
                    .unwrap()
            );
            assert_eq!(
                moved.routing_anchor,
                Some(point(center.x - 5, center.y + 3))
            );
        }
        assert_eq!(current.unrouted_primitives[0].path, [center, origin]);
        assert_eq!(current.pads[1], scene.pads[1]);
    }
    assert_eq!(preview.clockwise_quarter_turns(), 0);
    assert_eq!(preview.scene_at(origin).unwrap(), scene);
}

#[test]
fn footprint_preview_refuses_an_unsupported_exact_turn_before_changing_pose() {
    let mut scene = load_fixture_workspace_state().scene;
    let pad = &mut scene.pads[0];
    pad.center = PadCenter::Exact {
        exact: pad.center.exact_point(),
        local_width_nm: 400,
        local_height_nm: 800,
        back: false,
    };
    let component = &scene.components[0];
    let start = component.position;
    let mut preview = FootprintMovePreview::begin(
        &scene,
        &component.object_id,
        start,
        AuthoringSnapState::default(),
    )
    .unwrap();
    assert!(preview.rotate_clockwise().is_err());
    assert_eq!(preview.clockwise_quarter_turns(), 0);
    assert_eq!(preview.scene_at(start).unwrap(), scene);
}
