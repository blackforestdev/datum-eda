use eda_engine::{error::EngineError, substrate::*};
use uuid::Uuid;
#[path = "support/native_pose.rs"]
mod native_pose;
use native_pose::{
    temp_project_root, write_project_with_board_package, write_project_with_symbol_and_package,
};

fn provenance() -> CommitProvenance {
    CommitProvenance {
        actor: "designer".into(),
        source: CommitSource::Manual,
        reason: "rotate footprint".into(),
    }
}
fn rotate(
    design: &mut WorkingDesign,
    package_id: Uuid,
    rotation: i32,
) -> Result<CommitReport, EngineError> {
    design.edit(OperationBatch {
        batch_id: Uuid::new_v4(),
        expected_model_revision: Some(design.model().model_revision.clone()),
        provenance: provenance(),
        operations: vec![Operation::SetBoardPackageRotation {
            package_id,
            rotation,
        }],
    })
}
fn angle(model: &DesignModel, package_id: Uuid) -> i64 {
    model
        .materialized_source_shard_value(SourceShardKind::BoardRoot)
        .unwrap()["packages"][package_id.to_string()]["rotation"]
        .as_i64()
        .unwrap()
}
#[test]
fn footprint_rotation_is_visible_only_in_the_working_design() {
    let root = temp_project_root("working_rotation");
    let package_id = Uuid::new_v4();
    write_project_with_board_package(&root, Uuid::new_v4(), Uuid::new_v4(), package_id);
    let mut design = WorkingDesign::open(&root).unwrap();
    let accepted = rotate(&mut design, package_id, 90).unwrap().transaction;
    assert_eq!(angle(design.model(), package_id), 90);
    assert!(design.is_dirty());
    let mut saved = ProjectResolver::new(&root).resolve().unwrap();
    assert_eq!(angle(&saved, package_id), 0);
    assert!(saved.journal.is_empty());
    // The same gesture through the detached writer must produce the same durable
    // history, including the source hash, object revisions and inverse.
    let canonical = saved
        .commit_journaled(
            &root,
            OperationBatch {
                batch_id: accepted.batch_id,
                expected_model_revision: Some(saved.model_revision.clone()),
                provenance: accepted.provenance.clone(),
                operations: accepted.operations.clone(),
            },
        )
        .unwrap();
    assert_eq!(accepted, canonical.transaction);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn save_completion_tracks_the_captured_edit_across_undo_and_divergence() {
    let root = temp_project_root("working_save_marker");
    let package = Uuid::new_v4();
    write_project_with_board_package(&root, Uuid::new_v4(), Uuid::new_v4(), package);
    let mut design = WorkingDesign::open(&root).unwrap();
    rotate(&mut design, package, 90).unwrap();
    let first = design.snapshot();
    rotate(&mut design, package, 180).unwrap();
    let second = design.snapshot();
    design.acknowledge_saved(&first).unwrap();
    assert!(design.is_dirty());
    assert_eq!(angle(first.model(), package), 90);
    assert_eq!(angle(design.model(), package), 180);
    assert_eq!(second.after_saved(&first).unwrap().generations().count(), 1);
    design.undo(provenance()).unwrap();
    assert_eq!(angle(design.model(), package), 90);
    assert!(!design.is_dirty());
    design.redo(provenance()).unwrap();
    assert!(design.is_dirty());
    design.undo(provenance()).unwrap();
    design.undo(provenance()).unwrap();
    rotate(&mut design, package, 90).unwrap();
    assert!(design.is_dirty());
    assert!(design.redo(provenance()).is_err());
    assert_eq!(design.generation(), 7);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_stale_field_preimage_preserves_the_edit_and_recovery_restores_its_history() {
    let root = temp_project_root("working_field_recovery");
    let project = Uuid::new_v4();
    let symbol = Uuid::new_v4();
    write_project_with_symbol_and_package(
        &root,
        project,
        Uuid::new_v4(),
        symbol,
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let mut design = WorkingDesign::open(&root).unwrap();
    let base = design.snapshot();
    let sheet = Uuid::new_v5(&project, b"sheet");
    let op = Operation::SetSchematicFieldPresentation(SheetFieldLayout {
        sheet_id: sheet,
        symbol_id: symbol,
        previous: None,
        presentation: Some(serde_json::json!({"reference":{"rotation_deg":90}})),
    });
    let edit = |design: &mut WorkingDesign| {
        design.edit(OperationBatch {
            batch_id: Uuid::new_v4(),
            provenance: provenance(),
            expected_model_revision: Some(design.model().model_revision.clone()),
            operations: vec![op.clone()],
        })
    };
    edit(&mut design).unwrap();
    assert!(edit(&mut design).is_err());
    assert_eq!(design.generation(), 1);
    assert_eq!(design.model().journal.len(), 1);
    design.undo(provenance()).unwrap();
    design.redo(provenance()).unwrap();
    let snapshot = design.snapshot();
    let restored = WorkingDesign::restore(
        &root,
        &base.model().model_revision,
        None,
        project,
        &snapshot.model().journal,
    )
    .unwrap();
    assert_eq!(restored.model().journal, snapshot.model().journal);
    assert!(restored.is_dirty());
    let restored_sheet = restored
        .model()
        .materialized_source_shard_value(SourceShardKind::SchematicSheet)
        .unwrap();
    assert_eq!(
        restored_sheet["symbols"][symbol.to_string()]["field_presentation"]["reference"]["rotation_deg"],
        90
    );
    assert_eq!(
        ProjectResolver::new(&root).resolve().unwrap().journal.len(),
        0
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn recovery_chooses_replayable_work_when_a_newer_session_diverged() {
    use eda_engine::working_recovery::{RecoveryStore, RecoveryVersion};
    let root = temp_project_root("working_replay_choice");
    let state = temp_project_root("working_recovery_store");
    let project = Uuid::new_v4();
    let package = Uuid::new_v4();
    write_project_with_board_package(&root, project, Uuid::new_v4(), package);
    let mut design = WorkingDesign::open(&root).unwrap();
    let base = design.shared_model();
    let record = rotate(&mut design, package, 90).unwrap().transaction;
    let valid = RecoveryVersion {
        project,
        session: Uuid::new_v4(),
        generation: 1,
        base_tip: None,
        base_revision: base.model_revision.clone(),
        records: vec![record],
    };
    let diverged = RecoveryVersion {
        session: Uuid::new_v4(),
        base_tip: Some(Uuid::new_v4()),
        ..valid.clone()
    };
    let mut store = RecoveryStore::open(&state).unwrap();
    store.publish(&root, &valid, 1).unwrap();
    store.publish(&root, &diverged, 1).unwrap();
    assert_eq!(
        store
            .latest_for_model(&root, &base)
            .unwrap()
            .unwrap()
            .session,
        valid.session
    );
    store.discard(valid.session).unwrap();
    assert_eq!(
        store
            .latest_for_model(&root, &base)
            .unwrap()
            .unwrap()
            .session,
        diverged.session
    );
    drop(store);
    std::fs::remove_dir_all(root).unwrap();
    std::fs::remove_dir_all(state).unwrap();
}

/// Exercise the original cross-pane field/footprint sequence on a private
/// ordinary Project, including its retained library authority and history.
#[test]
#[ignore = "requires an explicit private copy of the R2/R3 native QA Project"]
fn managed_project_field_and_footprint_edits_share_a_generation() {
    use serde_json::json;
    let root = std::path::PathBuf::from(
        std::env::var_os("DATUM_WORKING_QA_PROJECT").expect("private native QA Project"),
    );
    assert!(
        eda_engine::api::native_write::library_assets::initialize_library_service_from_environment(
        )
        .unwrap()
    );
    let mut design = WorkingDesign::open(&root).unwrap();
    let opened = design.snapshot();
    assert_eq!(design.model().project.schema_version, Some(2));
    for (reference, role) in [
        ("R3", "reference"),
        ("R3", "value"),
        ("R3", "value"),
        ("R2", "reference"),
    ] {
        let sheet = design
            .model()
            .materialized_source_shard_value(SourceShardKind::SchematicSheet)
            .unwrap();
        let (id, symbol) = sheet["symbols"]
            .as_object()
            .unwrap()
            .iter()
            .find(|(_, s)| s["reference"] == reference)
            .unwrap();
        let previous = symbol.get("field_presentation").cloned();
        let mut next = previous.clone().unwrap_or_else(|| json!({}));
        let angle = (next[role]["rotation_deg"].as_i64().unwrap_or(0) + 90).rem_euclid(360);
        next[role]["rotation_deg"] = json!(angle);
        let op = Operation::SetSchematicFieldPresentation(SheetFieldLayout {
            sheet_id: serde_json::from_value(sheet["uuid"].clone()).unwrap(),
            symbol_id: id.parse().unwrap(),
            previous,
            presentation: Some(next),
        });
        design
            .edit(OperationBatch {
                batch_id: Uuid::new_v4(),
                expected_model_revision: Some(design.model().model_revision.clone()),
                provenance: provenance(),
                operations: vec![op],
            })
            .unwrap();
        let edited = design
            .model()
            .materialized_source_shard_value(SourceShardKind::SchematicSheet)
            .unwrap();
        assert_eq!(
            edited["symbols"][id]["field_presentation"][role]["rotation_deg"],
            angle
        );
    }
    let board = design
        .model()
        .materialized_source_shard_value(SourceShardKind::BoardRoot)
        .unwrap();
    let (id, package) = board["packages"]
        .as_object()
        .unwrap()
        .iter()
        .find(|(_, p)| p["reference"] == "R1")
        .unwrap();
    let before_angle = package["rotation"].as_i64().unwrap();
    let after_angle = (before_angle + 90).rem_euclid(360);
    let id = id.parse().unwrap();
    rotate(&mut design, id, after_angle as i32).unwrap();
    assert_eq!(angle(design.model(), id), after_angle);
    design.undo(provenance()).unwrap();
    assert_eq!(angle(design.model(), id), before_angle);
    design.redo(provenance()).unwrap();
    assert_eq!(angle(design.model(), id), after_angle);
    let mut projected_board = board.clone();
    eda_engine::pool::instance_delta::project_text(design.model(), &mut projected_board).unwrap();
    let reference_element = projected_board["component_silkscreen_texts"][id.to_string()]
        .as_array()
        .unwrap()
        .iter()
        .find_map(|row| row.get("placed_reference_element"))
        .expect("R1 reference element");
    let prepared = (eda_engine::api::native_write::registry::find_native_write_verb("datum.pcb.move_component").unwrap().build)(
        &eda_engine::api::native_write::registry::NativeWriteContext{model:design.model(), project_root:&root},
        eda_engine::api::native_write::WriteProvenance::new("tester", CommitSource::Manual, "rotate R1 reference"),
        json!({"component":id,"reference_element":reference_element,"reference_transform":"rotate_clockwise"}),
    ).unwrap();
    design.edit(prepared.batch).unwrap();
    assert_eq!(design.generation(), 8);
    let detached = ProjectResolver::new(&root).resolve().unwrap();
    assert_eq!(detached.journal, opened.model().journal);
    assert_eq!(detached.model_revision, opened.model().model_revision);
}

#[test]
fn save_writes_only_to_the_attached_copy_of_a_project() {
    let root = temp_project_root("working_save_origin");
    let copy = temp_project_root("working_save_copy");
    let project = Uuid::new_v4();
    let board = Uuid::new_v4();
    let package = Uuid::new_v4();
    for path in [&root, &copy] {
        write_project_with_board_package(path, project, board, package);
    }
    let mut design = WorkingDesign::open(&root).unwrap();
    rotate(&mut design, package, 90).unwrap();
    let snapshot = design.snapshot();
    assert!(snapshot.save(&copy).is_err());
    assert_eq!(
        angle(&ProjectResolver::new(&copy).resolve().unwrap(), package),
        0
    );
    snapshot.save(&root).unwrap();
    assert_eq!(
        angle(&ProjectResolver::new(&root).resolve().unwrap(), package),
        90
    );
    std::fs::remove_dir_all(root).unwrap();
    std::fs::remove_dir_all(copy).unwrap();
}

#[test]
fn reopening_a_checkpoint_preserves_each_gesture_and_its_redo() {
    let root = temp_project_root("working_cold_history");
    let package = Uuid::new_v4();
    write_project_with_board_package(&root, Uuid::new_v4(), Uuid::new_v4(), package);
    {
        let mut design = WorkingDesign::open(&root).unwrap();
        for angle in [90, 180, 270, 0] {
            rotate(&mut design, package, angle).unwrap();
        }
        design.snapshot().save(&root).unwrap();
    }
    let mut design = WorkingDesign::open(&root).unwrap();
    assert_eq!(design.model().journal.len(), 4);
    for expected in [270, 180, 90, 0] {
        design.undo(provenance()).unwrap();
        assert_eq!(angle(design.model(), package), expected);
    }
    for expected in [90, 180, 270, 0] {
        design.redo(provenance()).unwrap();
        assert_eq!(angle(design.model(), package), expected);
    }
    assert!(!design.is_dirty());
    assert_eq!(
        ProjectResolver::new(&root).resolve().unwrap().journal.len(),
        4
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn creating_and_deleting_a_sheet_note_and_track_keeps_each_gesture_undoable() {
    let root = temp_project_root("working_creation");
    let project = Uuid::new_v4();
    let sheet_id = Uuid::new_v5(&project, b"sheet");
    native_pose::write_minimal_project(&root, project, Uuid::new_v4());
    let mut design = WorkingDesign::open(&root).unwrap();
    let original = design.snapshot();
    let gesture = |design: &mut WorkingDesign, op| {
        design.edit(OperationBatch {
            batch_id: Uuid::new_v4(),
            expected_model_revision: Some(design.model().model_revision.clone()),
            provenance: provenance(),
            operations: vec![op],
        })
    };
    let text_id = Uuid::new_v4();
    let text = serde_json::json!({"uuid":text_id,"text":"Test point","position":{"x":0,"y":0},"rotation":0});
    let note = Operation::CreateSchematicText {
        sheet_id,
        text_id,
        text: text.clone(),
    };
    gesture(&mut design, note.clone()).unwrap();
    assert!(gesture(&mut design, note).is_err());
    let track_id = Uuid::new_v4();
    let track = serde_json::json!({"uuid":track_id,"net":Uuid::new_v4(),"from":{"x":0,"y":0},"to":{"x":100,"y":0},"width":10,"layer":0});
    gesture(
        &mut design,
        Operation::CreateBoardTrack {
            track_id,
            track: track.clone(),
        },
    )
    .unwrap();
    assert!(design.model().objects.contains_key(&text_id));
    assert!(design.model().objects.contains_key(&track_id));
    gesture(
        &mut design,
        Operation::DeleteSchematicText {
            sheet_id,
            text_id,
            text,
        },
    )
    .unwrap();
    gesture(&mut design, Operation::DeleteBoardTrack { track_id, track }).unwrap();
    assert!(!design.model().objects.contains_key(&track_id));
    assert!(!design.model().objects.contains_key(&text_id));
    design.undo(provenance()).unwrap();
    assert!(design.model().objects.contains_key(&track_id));
    design.undo(provenance()).unwrap();
    assert!(design.model().objects.contains_key(&text_id));
    design.redo(provenance()).unwrap();
    assert!(!design.model().objects.contains_key(&text_id));
    assert_eq!(design.generation(), 7);
    assert_eq!(
        ProjectResolver::new(&root)
            .resolve()
            .unwrap()
            .model_revision,
        original.model().model_revision
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn annotation_and_via_batches_restore_their_exact_updated_sources() {
    use serde_json::json;
    let root = temp_project_root("working_annotations");
    let project = Uuid::new_v4();
    let sheet_id = Uuid::new_v5(&project, b"sheet");
    native_pose::write_minimal_project(&root, project, Uuid::new_v4());
    let path = root.join("board/board.json");
    let mut board: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    board["dimensions"] = json!([]);
    board["texts"] = json!([]);
    native_pose::write_json(&path, board);
    let mut design = WorkingDesign::open(&root).unwrap();
    let drawing_id = Uuid::new_v4();
    let dimension_id = Uuid::new_v4();
    let via_id = Uuid::new_v4();
    let text_id = Uuid::new_v4();
    let net = Uuid::new_v4();
    let values = |n| {
        (
            json!({"Line":{"uuid":drawing_id,"from":{"x":0,"y":0},"to":{"x":n,"y":100}}}),
            json!({"uuid":dimension_id,"from":{"x":0,"y":0},"to":{"x":n,"y":100},"text":null}),
            json!({"uuid":via_id,"net":net,"position":{"x":n,"y":0},"drill":100,"diameter":300,"from_layer":0,"to_layer":1}),
            json!({"uuid":text_id,"text":"Keep clear","position":{"x":n,"y":0},"rotation":0,"layer":0}),
        )
    };
    let gesture = |design: &mut WorkingDesign, ops| {
        design.edit(OperationBatch {
            batch_id: Uuid::new_v4(),
            expected_model_revision: Some(design.model().model_revision.clone()),
            provenance: provenance(),
            operations: ops,
        })
    };
    let (drawing, dimension, via, text) = values(100);
    gesture(
        &mut design,
        vec![
            Operation::CreateSchematicDrawing {
                sheet_id,
                drawing_id,
                drawing,
            },
            Operation::CreateBoardDimension {
                dimension_id,
                dimension,
            },
            Operation::CreateBoardVia { via_id, via },
            Operation::CreateBoardText { text_id, text },
        ],
    )
    .unwrap();
    let (drawing, dimension, via, text) = values(200);
    gesture(
        &mut design,
        vec![
            Operation::SetSchematicDrawing {
                sheet_id,
                drawing_id,
                drawing: drawing.clone(),
            },
            Operation::SetBoardDimension {
                dimension_id,
                dimension: dimension.clone(),
            },
            Operation::SetBoardVia {
                via_id,
                via: via.clone(),
            },
            Operation::SetBoardText {
                text_id,
                text: text.clone(),
            },
        ],
    )
    .unwrap();
    let edited = design.snapshot();
    let stale = Operation::DeleteBoardVia {
        via_id,
        via: values(100).2,
    };
    assert!(gesture(&mut design, vec![stale]).is_err());
    gesture(
        &mut design,
        vec![
            Operation::DeleteSchematicDrawing {
                sheet_id,
                drawing_id,
                drawing,
            },
            Operation::DeleteBoardDimension {
                dimension_id,
                dimension,
            },
            Operation::DeleteBoardVia { via_id, via },
            Operation::DeleteBoardText { text_id, text },
        ],
    )
    .unwrap();
    design.undo(provenance()).unwrap();
    for kind in [SourceShardKind::SchematicSheet, SourceShardKind::BoardRoot] {
        assert_eq!(
            design
                .model()
                .materialized_source_shard_value(kind.clone())
                .unwrap(),
            edited
                .model()
                .materialized_source_shard_value(kind)
                .unwrap()
        );
    }
    // The production writer must calculate identical intermediate revisions,
    // inverse ordering and gesture identities for a mixed-sheet/board edit.
    let mut saved = ProjectResolver::new(&root).resolve().unwrap();
    for tx in design.model().journal.iter().take(3) {
        let canonical = saved
            .commit_journaled(
                &root,
                OperationBatch {
                    batch_id: tx.batch_id,
                    expected_model_revision: Some(saved.model_revision.clone()),
                    provenance: tx.provenance.clone(),
                    operations: tx.operations.clone(),
                },
            )
            .unwrap();
        assert_eq!(canonical.transaction, *tx);
    }
    let mut reopened = ProjectResolver::new(&root).resolve().unwrap();
    reopened.commit_journal_undo(&root, provenance()).unwrap();
    for kind in [SourceShardKind::SchematicSheet, SourceShardKind::BoardRoot] {
        assert_eq!(
            reopened
                .materialized_source_shard_value(kind.clone())
                .unwrap(),
            edited
                .model()
                .materialized_source_shard_value(kind)
                .unwrap()
        );
    }
    std::fs::remove_dir_all(root).unwrap();
}
