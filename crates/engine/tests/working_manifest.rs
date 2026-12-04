//! Project name and working units use the same editable, undoable manifest as native saving.
use eda_engine::api::native_write::{
    WriteProvenance, project::build_initialize_project_display_units,
};
use eda_engine::ir::units::{PreFeatureProjectUnitsMigration, migrate_pre_feature_project_units};
use eda_engine::substrate::*;
use std::path::Path;
use uuid::Uuid;
#[allow(dead_code)]
#[path = "support/native_pose.rs"]
mod native_pose;

fn batch(design: &WorkingDesign, operations: Vec<Operation>) -> OperationBatch {
    OperationBatch {
        batch_id: Uuid::new_v4(),
        expected_model_revision: Some(design.model().model_revision.clone()),
        provenance: CommitProvenance {
            actor: "designer".into(),
            source: CommitSource::Manual,
            reason: "edit project settings".into(),
        },
        operations,
    }
}

fn rename_and_change_units(root: &Path, design: &mut WorkingDesign) {
    let saved_bytes = std::fs::read(root.join("project.json")).unwrap();
    let original = design.model().project.clone();
    let original_manifest = design
        .model()
        .materialized_source_shard_value(SourceShardKind::ProjectManifest)
        .unwrap();
    let project_id = original.project_id;
    let mut profile = original.project_display_units.clone().unwrap();
    profile["system"] = if profile["system"] == "metric" {
        "imperial"
    } else {
        "metric"
    }
    .into();
    let edit = batch(
        design,
        vec![
            Operation::SetProjectName {
                project_id,
                name: "Renamed board".into(),
            },
            Operation::SetProjectDisplayUnits {
                project_id,
                profile: profile.clone(),
            },
        ],
    );
    design.edit(edit).unwrap();
    let mut expected_manifest = original_manifest.clone();
    expected_manifest["name"] = "Renamed board".into();
    expected_manifest["project_display_units"] = profile.clone();
    assert_eq!(
        design
            .model()
            .materialized_source_shard_value(SourceShardKind::ProjectManifest)
            .unwrap(),
        expected_manifest
    );
    let renamed = design.model().project.clone();
    assert_eq!(renamed.name, "Renamed board");
    assert_eq!(renamed.project_display_units, Some(profile));
    assert_eq!(
        renamed.project_units_seed_receipt,
        original.project_units_seed_receipt
    );
    design
        .undo(WriteProvenance::new("designer", CommitSource::Manual, "undo").into())
        .unwrap();
    assert_eq!(design.model().project, original);
    assert_eq!(
        design
            .model()
            .materialized_source_shard_value(SourceShardKind::ProjectManifest)
            .unwrap(),
        original_manifest
    );
    design
        .redo(WriteProvenance::new("designer", CommitSource::Manual, "redo").into())
        .unwrap();
    assert_eq!(design.model().project, renamed);
    let forged = batch(
        design,
        vec![Operation::SetProjectName {
            project_id: Uuid::new_v4(),
            name: "foreign".into(),
        }],
    );
    assert!(design.edit(forged).is_err());
    assert_eq!(design.model().project, renamed);
    assert_eq!(
        std::fs::read(root.join("project.json")).unwrap(),
        saved_bytes
    );
}

#[test]
fn initialized_working_units_and_name_survive_undo_and_redo() {
    let root = native_pose::temp_project_root("working_manifest");
    native_pose::write_minimal_project(&root, Uuid::new_v4(), Uuid::new_v4());
    let mut design = WorkingDesign::open(&root).unwrap();
    let PreFeatureProjectUnitsMigration::Create { profile, receipt } =
        migrate_pre_feature_project_units(None).unwrap()
    else {
        panic!("fresh project")
    };
    let initialize = build_initialize_project_display_units(
        design.model(),
        WriteProvenance::new("designer", CommitSource::Manual, "initialize"),
        profile,
        &receipt,
    )
    .unwrap();
    design.edit(initialize.batch).unwrap();
    design
        .undo(WriteProvenance::new("designer", CommitSource::Manual, "undo").into())
        .unwrap();
    assert!(design.model().project.project_units_seed_receipt.is_none());
    design
        .redo(WriteProvenance::new("designer", CommitSource::Manual, "redo").into())
        .unwrap();
    rename_and_change_units(&root, &mut design);
    std::fs::remove_dir_all(root).unwrap();
}
#[test]
#[ignore = "uses the private managed QA Project"]
fn managed_rename_and_unit_edit_preserve_the_verified_library_closure() {
    let root = std::env::var_os("DATUM_WORKING_QA_PROJECT").unwrap();
    let root = Path::new(&root);
    assert!(
        eda_engine::api::native_write::library_assets::initialize_library_service_from_environment(
        )
        .unwrap()
    );
    let mut design = WorkingDesign::open(root).unwrap();
    assert_eq!(design.model().project.schema_version, Some(2));
    rename_and_change_units(root, &mut design);
}
