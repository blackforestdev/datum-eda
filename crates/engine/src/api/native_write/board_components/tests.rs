use super::super::test_support::resolved_model_with_board_package;
use super::*;
use crate::ir::geometry::Point;
use crate::substrate::{CommitSource, ObjectRevision};

fn test_provenance() -> WriteProvenance {
    WriteProvenance::new(
        "unit-test",
        CommitSource::Test,
        "board components facade test",
    )
}

fn test_package(uuid: Uuid) -> PlacedPackage {
    PlacedPackage {
        uuid,
        part: Uuid::new_v4(),
        package: Uuid::new_v4(),
        reference: "U9".to_string(),
        value: "TEST".to_string(),
        position: Point { x: 1, y: 2 },
        rotation: 0,
        layer: 1,
        locked: false,
    }
}

#[test]
fn place_builds_single_unguarded_create_with_serde_payload() {
    let (_root, model, _board_id, _package_id) =
        resolved_model_with_board_package("board_components_place");
    let placement = BoardPackagePlacement {
        package: test_package(Uuid::new_v4()),
        materialized: serde_json::json!({ "component_pads": [] }),
    };

    let prepared = build_place_board_package(&model, test_provenance(), &placement)
        .expect("place should build");

    assert_eq!(prepared.primary_object_id, Some(placement.package.uuid));
    assert_eq!(
        prepared.batch.operations,
        vec![Operation::CreateBoardPackage {
            package_id: placement.package.uuid,
            package: serde_json::to_value(&placement.package).unwrap(),
            materialized: placement.materialized.clone(),
        }]
    );
}

#[test]
fn multi_place_composes_one_atomic_batch() {
    let (_root, model, _board_id, _package_id) =
        resolved_model_with_board_package("board_components_multi");
    let placements = vec![
        BoardPackagePlacement {
            package: test_package(Uuid::new_v4()),
            materialized: serde_json::json!({}),
        },
        BoardPackagePlacement {
            package: test_package(Uuid::new_v4()),
            materialized: serde_json::json!({}),
        },
    ];

    let prepared = build_place_board_packages(&model, test_provenance(), &placements)
        .expect("multi place should build");

    assert_eq!(prepared.batch.operations.len(), 2);
    assert!(
        prepared
            .batch
            .operations
            .iter()
            .all(|operation| matches!(operation, Operation::CreateBoardPackage { .. }))
    );
    assert_eq!(
        prepared.batch.expected_model_revision,
        Some(model.model_revision.clone())
    );
}

#[test]
fn edit_guards_package_and_maps_every_variant() {
    let (_root, model, _board_id, package_id) =
        resolved_model_with_board_package("board_components_edit");
    let part_id = Uuid::new_v4();
    let package_ref_id = Uuid::new_v4();
    let cases: Vec<(BoardPackageEdit, Operation)> = vec![
        (
            BoardPackageEdit::Position { x: 5, y: -7 },
            Operation::SetBoardPackagePosition {
                package_id,
                x: 5,
                y: -7,
            },
        ),
        (
            BoardPackageEdit::Rotation { rotation: 90 },
            Operation::SetBoardPackageRotation {
                package_id,
                rotation: 90,
            },
        ),
        (
            BoardPackageEdit::Locked { locked: true },
            Operation::SetBoardPackageLocked {
                package_id,
                locked: true,
            },
        ),
        (
            BoardPackageEdit::Part { part_id },
            Operation::SetBoardPackagePart {
                package_id,
                part_id,
            },
        ),
        (
            BoardPackageEdit::Package {
                package_ref_id,
                previous_materialized: serde_json::json!({ "component_pads": [] }),
                materialized: serde_json::json!({}),
            },
            Operation::SetBoardPackagePackage {
                package_id,
                package_ref_id,
                previous_materialized: serde_json::json!({ "component_pads": [] }),
                materialized: serde_json::json!({}),
            },
        ),
        (
            BoardPackageEdit::Reference {
                reference: "U7".to_string(),
            },
            Operation::SetBoardPackageReference {
                package_id,
                reference: "U7".to_string(),
            },
        ),
        (
            BoardPackageEdit::Value {
                value: "NEW".to_string(),
            },
            Operation::SetBoardPackageValue {
                package_id,
                value: "NEW".to_string(),
            },
        ),
        (
            BoardPackageEdit::Side { layer: 31 },
            Operation::SetComponentSide {
                package_id,
                layer: 31,
            },
        ),
    ];

    for (edit, expected) in cases {
        let prepared = build_edit_board_package(&model, test_provenance(), package_id, edit)
            .expect("edit should build");
        assert_eq!(prepared.primary_object_id, Some(package_id));
        assert_eq!(
            prepared.batch.operations,
            vec![
                Operation::GuardObjectRevision {
                    object_id: package_id,
                    expected_object_revision: ObjectRevision(0),
                },
                expected,
            ]
        );
    }
}

#[test]
fn edit_rejects_unknown_package() {
    let (_root, model, _board_id, _package_id) =
        resolved_model_with_board_package("board_components_edit_unknown");
    let missing = Uuid::new_v4();
    let error = build_edit_board_package(
        &model,
        test_provenance(),
        missing,
        BoardPackageEdit::Value {
            value: "X".to_string(),
        },
    )
    .expect_err("unknown package should fail");
    assert!(matches!(
        error,
        EngineError::NotFound {
            object_type: "domain_object",
            uuid,
        } if uuid == missing
    ));
}

#[test]
fn first_edit_move_refuses_locked_and_coordinate_overflow_without_writes() {
    let (root, mut model, _, package_id) =
        resolved_model_with_board_package("first_edit_move_safety");
    let path = root.join("board/board.json");
    let preimage = std::fs::read(&path).unwrap();
    let prepared = build_edit_board_package(
        &model,
        test_provenance(),
        package_id,
        BoardPackageEdit::Position { x: i64::MIN, y: 0 },
    )
    .unwrap();
    // The existing fixture's origin is zero: establish a positive pose through
    // the canonical route so MIN cannot be translated without overflow.
    let positive = build_edit_board_package(
        &model,
        test_provenance(),
        package_id,
        BoardPackageEdit::Position { x: 1, y: 0 },
    )
    .unwrap();
    super::super::commit_prepared(&mut model, &root, positive).unwrap();
    let positive_bytes = std::fs::read(&path).unwrap();
    let fresh = build_edit_board_package(
        &model,
        test_provenance(),
        package_id,
        BoardPackageEdit::Position { x: i64::MIN, y: 0 },
    )
    .unwrap();
    assert!(super::super::commit_prepared(&mut model, &root, fresh).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), positive_bytes);
    assert!(
        super::super::commit_prepared(&mut model, &root, prepared).is_err(),
        "stale prepared move refused"
    );
    let lock = build_edit_board_package(
        &model,
        test_provenance(),
        package_id,
        BoardPackageEdit::Locked { locked: true },
    )
    .unwrap();
    super::super::commit_prepared(&mut model, &root, lock).unwrap();
    assert!(
        build_edit_board_package(
            &model,
            test_provenance(),
            package_id,
            BoardPackageEdit::Position { x: 5, y: 7 }
        )
        .is_err()
    );
    assert_ne!(std::fs::read(&path).unwrap(), preimage);
}

#[test]
fn delete_threads_stored_payloads_raw_and_guards() {
    let (_root, model, _board_id, package_id) =
        resolved_model_with_board_package("board_components_delete");
    let stored = serde_json::json!({ "uuid": package_id, "reference": "U1" });
    let materialized = serde_json::json!({ "component_silkscreen": [] });

    let prepared = build_delete_board_package(
        &model,
        test_provenance(),
        package_id,
        stored.clone(),
        materialized.clone(),
    )
    .expect("delete should build");

    assert_eq!(prepared.primary_object_id, Some(package_id));
    assert_eq!(
        prepared.batch.operations,
        vec![
            Operation::GuardObjectRevision {
                object_id: package_id,
                expected_object_revision: ObjectRevision(0),
            },
            Operation::DeleteBoardPackage {
                package_id,
                package: stored,
                materialized,
            },
        ]
    );
}

#[test]
fn handoff_package_id_matches_historical_cli_derivation() {
    let project_id = Uuid::new_v4();
    let symbol_id = Uuid::new_v4();
    // Byte-exact historical CLI derivation
    // (command_project_board_handoff.rs, pre-migration).
    let expected = Uuid::new_v5(
        &project_id,
        format!("datum-eda:board-package-from-symbol:{symbol_id}").as_bytes(),
    );
    assert_eq!(
        derive_board_package_from_symbol_id(&project_id, symbol_id),
        expected
    );
}

#[test]
fn align_left_builds_one_guarded_batch_and_skips_locked() {
    let (root, _model, _board_id, first_id) =
        resolved_model_with_board_package("board_components_align_left");
    let second_id = Uuid::new_v4();
    let third_id = Uuid::new_v4();
    let mut board = serde_json::from_str::<serde_json::Value>(
        &std::fs::read_to_string(root.join("board/board.json")).unwrap(),
    )
    .unwrap();
    board["packages"][second_id.to_string()] = serde_json::json!({
        "uuid": second_id,
        "part": Uuid::new_v4(),
        "package": Uuid::new_v4(),
        "reference": "U2",
        "value": "B",
        "position": { "x": 100, "y": 20 },
        "rotation": 0,
        "layer": 1,
        "locked": false
    });
    board["packages"][third_id.to_string()] = serde_json::json!({
        "uuid": third_id,
        "part": Uuid::new_v4(),
        "package": Uuid::new_v4(),
        "reference": "U3",
        "value": "C",
        "position": { "x": 250, "y": 30 },
        "rotation": 0,
        "layer": 1,
        "locked": true
    });
    std::fs::write(
        root.join("board/board.json"),
        serde_json::to_string_pretty(&board).unwrap(),
    )
    .unwrap();
    let model = crate::substrate::ProjectResolver::new(&root)
        .resolve()
        .unwrap();

    let (prepared, plan) = build_align_board_packages(
        &model,
        test_provenance(),
        &[first_id, second_id, third_id],
        BoardPackageAlignMode::Left,
    )
    .expect("align should build");

    assert_eq!(plan.skipped_locked, vec![third_id]);
    assert_eq!(plan.aligned, vec![second_id]);
    assert_eq!(plan.unchanged, vec![first_id]);
    assert_eq!(
        prepared.batch.operations,
        vec![
            Operation::GuardObjectRevision {
                object_id: second_id,
                expected_object_revision: ObjectRevision(0),
            },
            Operation::SetBoardPackagePosition {
                package_id: second_id,
                x: 0,
                y: 20,
            },
        ]
    );
}

#[test]
fn distribute_h_spaces_unlocked_components() {
    let (root, _model, _board_id, first_id) =
        resolved_model_with_board_package("board_components_distribute_h");
    let second_id = Uuid::new_v4();
    let third_id = Uuid::new_v4();
    let mut board = serde_json::from_str::<serde_json::Value>(
        &std::fs::read_to_string(root.join("board/board.json")).unwrap(),
    )
    .unwrap();
    board["packages"][second_id.to_string()] = serde_json::json!({
        "uuid": second_id,
        "part": Uuid::new_v4(),
        "package": Uuid::new_v4(),
        "reference": "U2",
        "value": "B",
        "position": { "x": 90, "y": 20 },
        "rotation": 0,
        "layer": 1,
        "locked": false
    });
    board["packages"][third_id.to_string()] = serde_json::json!({
        "uuid": third_id,
        "part": Uuid::new_v4(),
        "package": Uuid::new_v4(),
        "reference": "U3",
        "value": "C",
        "position": { "x": 300, "y": 30 },
        "rotation": 0,
        "layer": 1,
        "locked": false
    });
    std::fs::write(
        root.join("board/board.json"),
        serde_json::to_string_pretty(&board).unwrap(),
    )
    .unwrap();
    let model = crate::substrate::ProjectResolver::new(&root)
        .resolve()
        .unwrap();

    let (prepared, plan) = build_align_board_packages(
        &model,
        test_provenance(),
        &[first_id, second_id, third_id],
        BoardPackageAlignMode::DistributeH,
    )
    .expect("distribution should build");

    assert_eq!(plan.aligned, vec![second_id]);
    assert_eq!(
        prepared.batch.operations,
        vec![
            Operation::GuardObjectRevision {
                object_id: second_id,
                expected_object_revision: ObjectRevision(0),
            },
            Operation::SetBoardPackagePosition {
                package_id: second_id,
                x: 150,
                y: 20,
            },
        ]
    );
}

#[test]
fn direct_board_reference_move_preserves_style_history_and_refuses_literal_or_locked_targets() {
    use crate::api::native_write::{
        commit_prepared,
        registry::{NativeWriteContext, find_native_write_verb},
    };
    use crate::pool::instance_delta::project_text;
    use crate::substrate::ProjectResolver;
    use serde_json::{Value, json};
    let (root, model, _, component) = resolved_model_with_board_package("move-instance-reference");
    let mut initial = model
        .materialized_source_shard_value(SourceShardKind::BoardRoot)
        .unwrap();
    let reference = Uuid::new_v4();
    let literal = Uuid::new_v4();
    let fp = Uuid::new_v4();
    let key = component.to_string();
    initial["stackup"] = json!({"layers":[
        {"id":0,"name":"F.Cu","layer_type":"Copper","thickness_nm":35000},
        {"id":1,"name":"B.Cu","layer_type":"Copper","thickness_nm":35000},
        {"id":2,"name":"F.SilkS","layer_type":"Silkscreen","thickness_nm":0},
        {"id":3,"name":"B.SilkS","layer_type":"Silkscreen","thickness_nm":0}]});
    initial["packages"][&key]["layer"] = json!(1);
    initial["packages"][&key]["rotation"] = json!(90);
    initial["packages"][&key]["position"] = json!({"x":9000,"y":8000});
    let footprint = json!({
        "schema_version":1,"uuid":fp,"name":"Example","package":initial["packages"][&key]["package"],
        "courtyard":{"vertices":[],"closed":false},
        "silkscreen":[
        {"Text":{"uuid":reference,"placement_field":"reference","layer":"front_silkscreen","text":"REF**","position":{"x":0,"y":-2000},"rotation":0}},
        {"Text":{"uuid":literal,"layer":"front_silkscreen","text":"U1","position":{"x":2000,"y":0},"rotation":0}}]});
    initial["packages"][&key]["footprint_overrides"][reference.to_string()] =
        json!({"footprint":fp,"edit":{"kind":"text","height_nm":1_500_000}});
    initial["packages"][&key]["footprint_overrides"][literal.to_string()] =
        json!({"footprint":fp,"edit":{"kind":"text","rotation":180}});
    // A real board binds the selected footprint through its placement journal.
    // Its text source alone does not qualify as a frozen physical-feature snapshot.
    let placement: PlacedPackage =
        serde_json::from_value(initial["packages"][&key].clone()).unwrap();
    let part = placement.part;
    let package = placement.package;
    let write = |path: &std::path::Path, value: &Value| {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let canonical = crate::ir::serialization::to_json_deterministic(value).unwrap();
        std::fs::write(path, format!("{canonical}\n")).unwrap();
    };
    for (kind, id, source) in [
        ("footprints", fp, footprint),
        (
            "packages",
            package,
            json!({"schema_version":1,"uuid":package,"name":"Example package"}),
        ),
        (
            "parts",
            part,
            json!({"schema_version":1,"uuid":part,"entity":Uuid::new_v4(),
            "package":package,"pad_map":{},"mpn":"EXAMPLE","manufacturer":"","value":"",
            "description":"","datasheet":"","parametric":{},"orderable_mpns":[],"tags":[],
            "lifecycle":"Active","base":null}),
        ),
    ] {
        write(&root.join(format!("pool/{kind}/{id}.json")), &source);
    }
    let manifest_path = root.join("project.json");
    let mut manifest: Value =
        serde_json::from_slice(&std::fs::read(&manifest_path).unwrap()).unwrap();
    manifest["pools"] = json!([{"path":"pool","priority":1}]);
    write(&manifest_path, &manifest);
    initial["schema_version"] = json!(4);
    initial["component_pads"] = json!({});
    initial["pads"] = json!({});
    write(&root.join("board/board.json"), &initial);
    let cold = || ProjectResolver::new(&root).resolve().unwrap();
    let mut model = cold();
    let prepared = pad_materialization::build_materialize_component_pad_sources(
        &model,
        test_provenance(),
        &pad_materialization::ComponentPadMaterializationRequest {
            placement,
            land_pattern: pad_materialization::PadLandPatternSource::Footprint(fp),
            component_instance: None,
            pin_pad_map: None,
            correspondences: vec![],
            adopt_existing: false,
        },
    )
    .unwrap();
    commit_prepared(&mut model, &root, prepared).unwrap();
    model = cold();
    let local = Point::new(2000, 1000);
    let build = |model: &DesignModel, element| {
        (find_native_write_verb("datum.pcb.move_component")
            .unwrap()
            .build)(
            &NativeWriteContext {
                model,
                project_root: &root,
            },
            test_provenance(),
            json!({"component":component,"reference_element":element,"reference_local_position":local}),
        )
    };
    assert!(build(&model, literal).is_err());
    let stale = build(&model, reference).unwrap();
    let locked = build_edit_board_package(
        &model,
        test_provenance(),
        component,
        BoardPackageEdit::Locked { locked: true },
    )
    .unwrap();
    commit_prepared(&mut model, &root, locked).unwrap();
    assert!(build(&model, reference).is_err());
    assert!(commit_prepared(&mut model, &root, stale).is_err());
    model
        .commit_journal_undo(&root, test_provenance().into())
        .unwrap();
    let raw = |m: &DesignModel| {
        m.materialized_source_shard_value(SourceShardKind::BoardRoot)
            .unwrap()
    };
    let before = raw(&model);
    let display = |m: &DesignModel| {
        let mut board = raw(m);
        project_text(m, &mut board).unwrap();
        board["component_silkscreen_texts"][&key].clone()
    };
    let rows = display(&model);
    assert_eq!(rows[0]["placed_reference_element"], json!(reference));
    assert_eq!(rows[0]["layer"], json!(3));
    assert!(rows[1].get("placed_reference_element").is_none());
    let moved = build(&model, reference).unwrap();
    assert_eq!(
        moved
            .batch
            .operations
            .iter()
            .filter(|op| matches!(op, Operation::SetFootprintElementOverride { .. }))
            .count(),
        1
    );
    commit_prepared(&mut model, &root, moved).unwrap();
    let mut expected = before.clone();
    expected["packages"][&key]["footprint_overrides"][reference.to_string()]["edit"]["local_position"] =
        json!({"x":2000,"y":1000});
    let moved = raw(&model);
    assert_eq!(moved, expected);
    let saved = display(&model);
    let package = serde_json::from_value(moved["packages"][&key].clone()).unwrap();
    let saved_local = serde_json::from_value(saved[0]["position"].clone()).unwrap();
    assert_eq!(saved_local, local);
    assert_eq!(
        crate::pool::footprint_annotation::placed_text_position(saved_local, &package, true)
            .unwrap(),
        Point::new(8000, 6000)
    );

    assert_eq!(saved[0]["height_nm"], Value::from(1_500_000));
    assert_eq!(saved[1], rows[1]);
    assert!(build(&model, reference).is_err());
    model
        .commit_journal_undo(&root, test_provenance().into())
        .unwrap();
    assert_eq!(raw(&model), before);
    model
        .commit_journal_redo(&root, test_provenance().into())
        .unwrap();
    model = cold();
    assert_eq!(raw(&model), moved);
    assert_eq!(display(&model), saved);
    let rotate = |m: &DesignModel, element| {
        (find_native_write_verb("datum.pcb.move_component")
            .unwrap()
            .build)(
            &NativeWriteContext {
                model: m,
                project_root: &root,
            },
            test_provenance(),
            json!({"component":component,"reference_element":element,"reference_transform":"rotate_clockwise"}),
        )
    };
    assert!(rotate(&model, literal).is_err());
    let original_angle = saved[0]["rotation"].as_i64().unwrap();
    for turn in 1..=4 {
        let edit = rotate(&model, reference).unwrap();
        commit_prepared(&mut model, &root, edit).unwrap();
        let angle = (original_angle - turn * 90).rem_euclid(360);
        let mut expected_display = saved.clone();
        expected_display[0]["rotation"] = json!(angle);
        assert_eq!(display(&model), expected_display);
        let mut expected_board = moved.clone();
        expected_board["packages"][&key]["footprint_overrides"][reference.to_string()]["edit"]["rotation"] =
            json!(angle);
        assert_eq!(raw(&model), expected_board);
    }
    model
        .commit_journal_undo(&root, test_provenance().into())
        .unwrap();
    assert_eq!(
        display(&cold())[0]["rotation"],
        json!((original_angle + 90).rem_euclid(360))
    );
    std::fs::remove_dir_all(root).unwrap();
}
