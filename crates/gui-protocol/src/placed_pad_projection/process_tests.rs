//! Raw preserved authority reaches the scene before historical field defaults.
use super::*;
use eda_engine::substrate::component_pad_source::ComponentPadProjection;
use serde_json::json;
use uuid::Uuid;

#[test]
fn process_capable_raw_preserved_inputs_share_exact_geometry_and_refuse_missing_authority() {
    let id = Uuid::new_v4();
    let pad = json!({"uuid": id, "package": Uuid::new_v4(), "name": "raw preserved",
        "net": null, "position": {"x": 7, "y": 11}, "layer": 30,
        "shape": "circle", "diameter": 101, "mask_layers": [2], "paste_layers": [4],
        "solder_mask_margin_nm": 10, "solder_paste_margin_nm": -2,
        "solder_paste_margin_ratio_ppm": 100000});
    let mut board = json!({"process_source_capability": {"version": 1,
        "front": {"copper_layer": 30, "mask_layer": 2, "paste_layer": 4},
        "back": {"copper_layer": 1, "mask_layer": 8, "paste_layer": 9}},
        "pads": {id.to_string(): pad}});
    let projection = ComponentPadProjection::default();
    let processes = native_processes(&board, &projection).unwrap();
    let mut expected =
        eda_engine::substrate::component_pad_source::process::preserved_placed_process(
            &board["pads"][id.to_string()],
        )
        .unwrap();
    expected.source_capability =
        eda_engine::substrate::process_operations::capability_from_board(&board).unwrap();
    assert_eq!(processes[&id], expected);
    let eda_engine::pool::process::EffectiveProcessAperture::Circle { diameter_nm } =
        expected.effective.paste
    else {
        panic!()
    };
    assert_eq!(
        diameter_nm.a,
        eda_engine::board::nominal_geometry::Rational::new(1071, 10).unwrap()
    );
    board["pads"][id.to_string()]
        .as_object_mut()
        .unwrap()
        .remove("solder_paste_margin_nm");
    assert!(
        native_processes(&board, &projection)
            .unwrap_err()
            .to_string()
            .contains("solder_paste_margin_nm")
    );
    board
        .as_object_mut()
        .unwrap()
        .remove("process_source_capability");
    assert!(native_processes(&board, &projection).unwrap().is_empty());

    let mut missing = ComponentPadProjection::default();
    let physical: eda_engine::board::PlacedPad =
        serde_json::from_value(board["pads"][id.to_string()].clone()).unwrap();
    missing.query_pads.insert(
        id,
        eda_engine::board::query_pad::QueryPadGeometry::Integer(physical),
    );
    board["process_source_capability"] = json!({"version": 1,
        "front": {"copper_layer": 30, "mask_layer": 2, "paste_layer": 4},
        "back": {"copper_layer": 1, "mask_layer": 8, "paste_layer": 9}});
    board["pads"] = json!({});
    let error = native_processes(&board, &missing).unwrap_err().to_string();
    assert!(
        error.contains(&id.to_string()) && error.contains("lacks frozen native process authority")
    );
    missing.statuses.insert(
        id,
        eda_engine::substrate::component_pad_source::ComponentPadMaterializationStatus::Current,
    );
    assert!(native_processes(&board, &missing).unwrap().is_empty());
}

#[test]
#[ignore = "requires an unchanged private copy of the amplifier before process adoption"]
fn first_open_amplifier_displays_saved_board_openings_on_all_19_pads() {
    use eda_engine::board::{nominal_geometry::Rational, quadratic3::Quadratic3};
    use eda_engine::pool::process::EffectiveProcessAperture;
    eda_engine::api::native_write::library_assets::initialize_library_service_from_environment()
        .unwrap();
    let root =
        std::path::PathBuf::from(std::env::var_os("DATUM_PRIVATE_PROCESS_AMPLIFIER").unwrap());
    let board_path = root.join("board/board.json");
    let journal_path = eda_engine::substrate::transaction_journal_path(&root);
    let before = std::fs::read(&board_path).unwrap();
    let journal = std::fs::read(&journal_path).unwrap();
    let board: serde_json::Value = serde_json::from_slice(&before).unwrap();
    assert!(board.get("process_source_capability").is_none());
    let scene = super::tests::scene(&root);
    assert_eq!(scene.pads.len(), 19);
    for pad in scene.pads {
        let source = board["component_pads"][&pad.component_uuid]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["uuid"] == pad.pad_uuid)
            .unwrap();
        assert!(source["source_binding"].get("process_snapshot").is_none());
        let process = pad.native_process.unwrap();
        assert_eq!(process.membership.mask_layers, [2]);
        assert_eq!(process.membership.paste_layers, [4]);
        assert_eq!(pad.mask_layer_ids, ["L2"]);
        assert_eq!(pad.paste_layer_ids, ["L4"]);
        for opening in [process.effective.mask, process.effective.paste] {
            let (EffectiveProcessAperture::RoundRect {
                width_nm,
                height_nm,
                ..
            }
            | EffectiveProcessAperture::Rect {
                width_nm,
                height_nm,
            }) = opening
            else {
                panic!("unexpected opening {opening:?}")
            };
            let nm = |k: &str| {
                Quadratic3::rational(Rational::integer(source[k].as_i64().unwrap().into()))
            };
            assert_eq!((width_nm, height_nm), (nm("width_nm"), nm("height_nm")));
        }
    }
    assert_eq!(std::fs::read(&board_path).unwrap(), before);
    assert_eq!(std::fs::read(&journal_path).unwrap(), journal);
}

#[test]
fn footprint_move_preview_translates_native_openings_with_their_pad() {
    use crate::footprint_move_preview::FootprintMovePreview;
    use eda_engine::board::{nominal_geometry::Rational, quadratic3::Quadratic3};
    use eda_engine::substrate::component_pad_source::process::preserved_placed_process;

    let mut scene = crate::load_fixture_workspace_state().scene;
    let component = &scene.components[0];
    let origin = component.position;
    let sibling = Uuid::new_v4();
    scene.pads[1].component_uuid = sibling.to_string();
    for pad in &mut scene.pads {
        let center = pad.center.integer_point().unwrap();
        let process = preserved_placed_process(&json!({
            "uuid": Uuid::new_v4(), "package": sibling, "name": "1",
            "net": null, "position": center, "layer": 1,
            "shape": "rect", "width": 8_000_000, "height": 8_000_000,
            "mask_layers": [2], "paste_layers": [4], "solder_mask_margin_nm": 50_000,
            "solder_paste_margin_nm": -25_000, "solder_paste_margin_ratio_ppm": 0
        }))
        .unwrap();
        pad.native_process = Some(process);
    }
    // Retain a fractional offset so copying the rounded copper center also fails.
    let offset = Quadratic3::root(Rational::new(1, 2).unwrap());
    let original_process = scene.pads[0].native_process.as_mut().unwrap();
    original_process.center_nm[0] = original_process.center_nm[0].add(offset).unwrap();

    let preview = FootprintMovePreview::begin(
        &scene,
        &component.object_id,
        origin,
        AuthoringSnapState::default(),
    )
    .unwrap();
    for (dx, dy) in [(1_000_000, -500_000), (-900_000, 300_000)] {
        let frame = preview
            .scene_at(PointNm {
                x: origin.x + dx,
                y: origin.y + dy,
            })
            .unwrap();
        let old_center = scene.pads[0].center.integer_point().unwrap();
        let center = PointNm {
            x: old_center.x + dx,
            y: old_center.y + dy,
        };
        assert_eq!(frame.pads[0].center.integer_point(), Some(center));
        let mut expected = scene.pads[0].native_process.clone().unwrap();
        expected.center_nm = [
            Quadratic3::rational(Rational::integer(center.x.into()))
                .add(offset)
                .unwrap(),
            Quadratic3::rational(Rational::integer(center.y.into())),
        ];
        assert_eq!(frame.pads[0].native_process.as_ref(), Some(&expected));
        assert_eq!(frame.pads[1], scene.pads[1]);
    }
    assert_eq!(preview.scene_at(origin).unwrap(), scene);
    assert_eq!(preview.base, scene);
}
