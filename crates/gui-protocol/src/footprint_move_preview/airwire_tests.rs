use super::*;
use uuid::Uuid;

#[test]
fn airwire_endpoints_follow_only_their_moving_pads() {
    let mut scene = load_fixture_workspace_state().scene;
    let pad = Uuid::from_u128(1);
    let other = Uuid::from_u128(2);
    scene.pads[0].pad_uuid = pad.to_string();
    let first = PointNm { x: 15, y: 12 };
    let middle = PointNm { x: 20, y: 18 };
    let last = PointNm { x: 35, y: 32 };
    let path = vec![first, middle, last];
    let component = scene.components[0].clone();
    let wire = UnroutedPrimitive {
        object_id: "airwire".into(),
        object_kind: "unrouted".into(),
        source_object_uuid: "airwire".into(),
        net_uuid: "net".into(),
        from_component: component.reference.clone(),
        from_pin: "1".into(),
        to_component: "U2".into(),
        to_pin: "2".into(),
        endpoint_pad_uuids: None,
        path: path.clone(),
    };
    for ids in [
        Some([pad, other]),
        Some([other, pad]),
        Some([pad, pad]),
        Some([other, other]),
        None,
    ] {
        scene.unrouted_primitives.push(UnroutedPrimitive {
            endpoint_pad_uuids: ids,
            ..wire.clone()
        });
    }
    let start = component.position;
    let begin = |scene: &BoardReviewSceneV1| {
        FootprintMovePreview::begin(
            scene,
            &component.object_id,
            start,
            AuthoringSnapState::default(),
        )
        .unwrap()
    };
    let preview = begin(&scene);
    for delta in [PointNm { x: 80, y: -30 }, PointNm { x: -20, y: 10 }] {
        let moved = |p: PointNm| PointNm {
            x: p.x + delta.x,
            y: p.y + delta.y,
        };
        let frame = preview.scene_at(moved(start)).unwrap();
        let expected = [
            (moved(first), last),
            (first, moved(last)),
            (moved(first), moved(last)),
            (first, last),
            (moved(first), last),
        ];
        for (line, (a, b)) in frame.unrouted_primitives.iter().zip(expected) {
            assert_eq!(line.path, [a, middle, b]);
        }
    }
    assert_eq!(preview.scene_at(start).unwrap(), scene);

    // Old snapshots cannot disambiguate duplicate designators. Identified pads still can.
    scene.components.push(ComponentBounds {
        component_uuid: "other".into(),
        ..component.clone()
    });
    let moved_scene = begin(&scene)
        .scene_at(PointNm {
            x: start.x + 1,
            ..start
        })
        .unwrap();
    assert_eq!(moved_scene.unrouted_primitives[4].path, path);
    assert_ne!(moved_scene.unrouted_primitives[0].path, path);
}
