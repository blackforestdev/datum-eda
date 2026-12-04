//! The Preferences builder must retain source field presence and validate margins in a working session.
use eda_engine::api::native_write::{
    WriteProvenance,
    process::{FabricationSettings, build_set_fabrication_settings},
};
use eda_engine::substrate::*;
use uuid::Uuid;
#[allow(dead_code)]
#[path = "support/native_pose.rs"]
mod native_pose;

fn provenance() -> WriteProvenance {
    WriteProvenance::new(
        "designer",
        CommitSource::Manual,
        "adjust board fabrication settings",
    )
}

#[test]
fn preferences_fabrication_is_undoable_and_preserves_prior_field_presence() {
    let root = native_pose::temp_project_root("working_fabrication");
    native_pose::write_minimal_project(&root, Uuid::new_v4(), Uuid::new_v4());
    let mut working = WorkingDesign::open(&root).unwrap();
    let board = |design: &DesignModel| {
        design
            .materialized_source_shard_value(SourceShardKind::BoardRoot)
            .unwrap()
    };
    let original = board(working.model());
    let settings = FabricationSettings {
        mask_nm: 42_000,
        thickness_nm: 127_000,
        ..FabricationSettings::FACTORY
    };
    let prepared = build_set_fabrication_settings(working.model(), provenance(), settings).unwrap();
    let mut detached = ProjectResolver::new(&root).resolve().unwrap();
    let canonical = prepared.batch.clone();
    let accepted = working.edit(prepared.batch).unwrap();
    assert_eq!(
        FabricationSettings::read(&board(working.model())).unwrap(),
        settings
    );
    assert_eq!(board(&detached), original);
    let changed = board(working.model());
    working.undo(provenance().into()).unwrap();
    assert_eq!(board(working.model()), original);
    working.redo(provenance().into()).unwrap();
    assert_eq!(board(working.model()), changed);
    // Submit the original authored field preimage at the current revision.
    // A new batch identity prevents the receipt deduplicator from masking a stale preimage.
    let mut stale = canonical.clone();
    stale.batch_id = Uuid::new_v4();
    stale.expected_model_revision = Some(working.model().model_revision.clone());
    stale
        .operations
        .retain(|op| !matches!(op, Operation::GuardObjectRevision { .. }));
    let mut noop = stale.clone();
    noop.batch_id = Uuid::new_v4();
    let Operation::Process {
        operation:
            process_operations::ProcessOperation::SetFabricationSettings {
                previous, settings, ..
            },
    } = &mut noop.operations[0]
    else {
        panic!("fabrication edit")
    };
    *previous = *settings;
    assert!(
        working
            .edit(noop)
            .unwrap_err()
            .to_string()
            .contains("invalid fabrication settings edit")
    );
    assert!(working.edit(stale).is_err());
    assert_eq!(working.generation(), 3);
    assert_eq!(
        detached
            .commit_journaled(&root, canonical)
            .unwrap()
            .transaction,
        accepted.transaction
    );
    std::fs::remove_dir_all(root).unwrap();
}
