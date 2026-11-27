use super::empty_board;
use crate::board::{PlacedPackage, PlacedPad};
use crate::ir::geometry::{Point, Polygon};
use crate::{drc, rules::ast::RuleType};
use uuid::Uuid;

#[test]
fn rounded_copper_crosses_and_clears_on_the_same_open_board() {
    let mut board = empty_board();
    let root = Uuid::new_v4();
    board.outline = Polygon::new(vec![
        Point::new(0, 0),
        Point::new(2000, 0),
        Point::new(0, 2000),
    ]);
    let unchanged = board.outline.clone();
    let center = Point::new(600, 600);
    board.packages.insert(
        root,
        PlacedPackage {
            uuid: root,
            part: Uuid::new_v4(),
            package: Uuid::new_v4(),
            reference: "J1".into(),
            value: "edge".into(),
            position: center,
            rotation: 0,
            layer: 1,
            locked: false,
        },
    );
    let id = Uuid::new_v4();
    let pad:PlacedPad=serde_json::from_value(serde_json::json!({"uuid":id,"package":root,"name":"finger","net":null,"position":center,"layer":1,"diameter":1000,"width":1000,"height":1000,"drill":0})).unwrap();
    board.pads.insert(id, pad);
    let checks = |b: &crate::board::Board| drc::run(b, &[RuleType::BoardEdge]);
    // Bounding box crosses x+y=2000 but the circular copper stays inside.
    assert!(checks(&board).violations.is_empty());
    for n in [700, 600] {
        let pos = Point::new(n, n);
        board.packages.get_mut(&root).unwrap().position = pos;
        board.pads.get_mut(&id).unwrap().position = pos;
        let report = checks(&board);
        assert!(report.passed);
        assert_eq!(report.summary.warnings, usize::from(n == 700));
        if n == 700 {
            assert_eq!(report.violations[0].objects, [root, id]);
            assert_eq!(
                report.violations[0].code,
                "component_copper_crosses_board_edge"
            );
        }
    }
    board.pads.remove(&id);
    board.packages.remove(&root);
    assert!(checks(&board).violations.is_empty());
    assert_eq!(board.outline, unchanged);
}

#[test]
fn forty_five_degree_finger_crosses_then_clears_the_horizontal_edge() {
    use crate::board::occupied_copper::{CertifiedPolygon, pad_escapes_outline};
    let outline = Polygon::new(vec![
        Point::new(0, 0),
        Point::new(60_000_000, 0),
        Point::new(60_000_000, 50_000_000),
        Point::new(0, 50_000_000),
    ]);
    let profile = CertifiedPolygon::new(&outline).unwrap();
    let mut pad: PlacedPad = serde_json::from_value(serde_json::json!({
        "uuid": Uuid::new_v4(), "package": Uuid::new_v4(), "name":"finger", "net":null,
        "position":Point::new(20_000_000,1_000_000),"layer":1,"shape":"round_rect",
        "width":1_000_000,"height":6_200_000,"roundrect_rratio_ppm":200_000,"rotation":45
    }))
    .unwrap();
    assert!(pad_escapes_outline(&pad, &profile).unwrap());
    pad.position.y = 3_000_000;
    assert!(!pad_escapes_outline(&pad, &profile).unwrap());
}
