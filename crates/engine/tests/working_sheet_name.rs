use eda_engine::api::native_write::{
    WriteProvenance, schematic_sheets::build_rename_schematic_sheet,
};
use eda_engine::substrate::{CommitSource, SourceShardKind, WorkingDesign};
use uuid::Uuid;

#[allow(dead_code)]
#[path = "support/native_pose.rs"]
mod native_pose;

#[test]
fn sheet_rename_preserves_the_saved_sheet_until_save_and_can_be_undone_after_open() {
    let root = native_pose::temp_project_root("working_sheet_name");
    let project = Uuid::new_v4();
    native_pose::write_minimal_project(&root, project, Uuid::new_v4());
    let sheet = Uuid::new_v5(&project, b"sheet");
    let path = root.join("schematic/sheets/main.json");
    let before = std::fs::read(&path).unwrap();
    let mut design = WorkingDesign::open(&root).unwrap();
    let provenance = WriteProvenance::new("designer", CommitSource::Manual, "rename sheet");
    let prepared =
        build_rename_schematic_sheet(design.model(), provenance, sheet, "Amplifier").unwrap();
    let history_actor = prepared.batch.provenance.clone();
    design.edit(prepared.batch).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), before);
    let name = |design: &WorkingDesign| {
        design
            .model()
            .materialized_source_shard_value(SourceShardKind::SchematicSheet)
            .unwrap()["name"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    assert_eq!(name(&design), "Amplifier");
    design.snapshot().save(&root).unwrap();
    let mut reopened = WorkingDesign::open(&root).unwrap();
    assert_eq!(name(&reopened), "Amplifier");
    reopened.undo(history_actor).unwrap();
    assert_eq!(name(&reopened), "Main");
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn rule_edits_use_the_working_preimage_through_save_and_undo() {
    use eda_engine::api::native_write::project::{
        build_create_project_rule, build_delete_project_rule,
    };
    use serde_json::json;
    let root = native_pose::temp_project_root("working_rule");
    native_pose::write_minimal_project(&root, Uuid::new_v4(), Uuid::new_v4());
    let file = root.join("rules/rules.json");
    native_pose::write_json(
        &file,
        json!({"schema_version":1, "uuid":Uuid::new_v4(), "object_revision":0, "rules":[]}),
    );
    let before = std::fs::read(&file).unwrap();
    let id = Uuid::new_v4();
    let rule = json!({"uuid":id,"name":"Clearance","scope":"All","priority":10,"enabled":true,"rule_type":"clearance_copper","params":{"min_nm":175000}});
    let mut working = WorkingDesign::open(&root).unwrap();
    let provenance = || WriteProvenance::new("designer", CommitSource::Manual, "edit clearance");
    let (create, _) = build_create_project_rule(working.model(), provenance(), rule).unwrap();
    working.edit(create.batch).unwrap();
    let (delete, prior) = build_delete_project_rule(working.model(), provenance(), id).unwrap();
    assert_eq!(prior["params"]["min_nm"], 175000);
    working.edit(delete.batch).unwrap();
    assert_eq!(before, std::fs::read(&file).unwrap());
    working.snapshot().save(&root).unwrap();
    let mut reopened = WorkingDesign::open(&root).unwrap();
    reopened.undo(provenance().into()).unwrap();
    let restored = reopened
        .model()
        .materialized_source_shard_value(SourceShardKind::RulesRoot)
        .unwrap();
    assert_eq!(restored["rules"][0]["uuid"], json!(id));
    assert_eq!(restored["rules"][0]["params"]["min_nm"], 175000);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn board_header_requires_the_board_identity_and_survives_save() {
    use eda_engine::substrate::{Operation, OperationBatch};
    let root = native_pose::temp_project_root("working_board_name");
    let board_id = Uuid::new_v4();
    let package_id = Uuid::new_v4();
    native_pose::write_project_with_board_package(&root, Uuid::new_v4(), board_id, package_id);
    let mut design = WorkingDesign::open(&root).unwrap();
    let batch = |id, design: &WorkingDesign| OperationBatch {
        batch_id: Uuid::new_v4(),
        expected_model_revision: Some(design.model().model_revision.clone()),
        provenance: WriteProvenance::new("designer", CommitSource::Manual, "rename board").into(),
        operations: vec![Operation::SetBoardName {
            board_id: id,
            name: "Amp".into(),
        }],
    };
    assert!(design.edit(batch(package_id, &design)).is_err());
    let before = std::fs::read(root.join("board/board.json")).unwrap();
    design.edit(batch(board_id, &design)).unwrap();
    assert_eq!(
        std::fs::read(root.join("board/board.json")).unwrap(),
        before
    );
    design.snapshot().save(&root).unwrap();
    let reopened = WorkingDesign::open(&root).unwrap();
    assert_eq!(
        reopened
            .model()
            .materialized_source_shard_value(SourceShardKind::BoardRoot)
            .unwrap()["name"],
        "Amp"
    );
    std::fs::remove_dir_all(root).unwrap();
}
