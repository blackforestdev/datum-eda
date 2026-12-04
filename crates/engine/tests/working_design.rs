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
    assert_eq!(design.generation(), 7);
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
