use crate::board::*;
use crate::ir::geometry::Point;
use uuid::Uuid;

#[test]
fn airwires_use_occupied_polygon_edges_and_respect_via_drill_voids() {
    use crate::pool::PolygonLand;
    use serde_json::json;
    let net = Uuid::from_u128(1);
    let package = Uuid::from_u128(2);
    let mut board: Board = serde_json::from_value(json!({
        "uuid": Uuid::from_u128(3), "name": "polygon contacts", "stackup":{"layers":[
            {"id":1,"name":"F.Cu","layer_type":"Copper","thickness_nm":1},
            {"id":31,"name":"B.Cu","layer_type":"Copper","thickness_nm":1}]},
        "outline": Polygon::new(vec![]), "packages":{}, "pads":{}, "tracks":{}, "vias":{}, "zones":{},
        "nets":{}, "net_classes":{}, "rules":[], "keepouts":[], "dimensions":[], "texts":[]
    })).unwrap();
    let make_pad = |id: u128, x: i64, y: i64, layer: i32| -> PlacedPad {
        serde_json::from_value(json!({"uuid": Uuid::from_u128(id), "name":id.to_string(),
            "package":package,"net":net, "layer":layer, "diameter":2,
            "position":Point::new(x,y)}))
        .unwrap()
    };
    let mut land = make_pad(4, 0, 0, 1);
    land.shape = PadShape::Polygon(PolygonLand {
        boundary: Polygon::new(
            [(-2, -2), (10, -2), (10, 2), (2, 2), (2, 10), (-2, 10)]
                .map(|(x, y)| Point::new(x, y))
                .into(),
        ),
        anchor_diameter_nm: Some(2),
        anchor: None,
        stroke_width_nm: None,
    });
    let target = make_pad(5, 8, -6, 1);
    let pins = |a: &PlacedPad, b: &PlacedPad| {
        [a, b].map(|p| crate::board::net_graph::PadPoint {
            component: "J".into(),
            pin: p.name.clone(),
            uuid: p.uuid,
            position: p.position,
            layers: vec![p.layer],
            shape: p.shape.clone(),
            diameter: p.diameter,
            width: p.width,
            height: p.height,
            rotation: p.rotation,
            roundrect_rratio_ppm: p.roundrect_rratio_ppm,
        })
    };
    board
        .pads
        .extend([(land.uuid, land.clone()), (target.uuid, target.clone())]);
    let track = Track::straight(
        Uuid::from_u128(6),
        net,
        target.position,
        Point::new(8, 6),
        1,
        1,
    );
    board.tracks.insert(track.uuid, track);
    let connected = |board: &Board, a: &PlacedPad, b: &PlacedPad| {
        let graph = crate::board::net_graph::BoardNetGraph::build(board, net, &pins(a, b)).unwrap();
        graph.root_of_pad(0) == graph.root_of_pad(1)
    };
    assert!(connected(&board, &land, &target));
    board.tracks.clear();
    let mut back = make_pad(7, 0, 0, 31);
    back.diameter = 40;
    board.pads.insert(back.uuid, back.clone());
    let via = Via {
        uuid: Uuid::from_u128(8),
        net,
        position: Point::zero(),
        diameter: 30,
        drill: 24,
        from_layer: 1,
        to_layer: 31,
    };
    let id = via.uuid;
    board.vias.insert(id, via);
    // The annulus encloses the front land with a finite radial gap.
    assert!(!connected(&board, &land, &back));
    board.vias.get_mut(&id).unwrap().drill = 4;
    assert!(connected(&board, &land, &back));
}
