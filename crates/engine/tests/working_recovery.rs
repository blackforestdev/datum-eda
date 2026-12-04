use eda_engine::{
    substrate::ModelRevision,
    working_recovery::{RecoveryStore, RecoveryVersion},
};
use uuid::Uuid;

#[test]
fn late_snapshots_cannot_resurrect_discarded_or_saved_edits() {
    let dir = std::env::temp_dir().join(Uuid::new_v4().to_string());
    let mut store = RecoveryStore::open(&dir).unwrap();
    let session = Uuid::new_v4();
    let mut version = RecoveryVersion {
        session,
        project: Uuid::new_v4(),
        generation: 3,
        base_revision: ModelRevision("saved".into()),
        base_tip: None,
        records: vec![],
    };
    store.publish(&dir, &version, 2).unwrap();
    store.retire_saved(session, 2).unwrap();
    version.generation = 2;
    store.publish(&dir, &version, 2).unwrap();
    assert_eq!(
        store
            .latest(&dir, version.project)
            .unwrap()
            .unwrap()
            .generation,
        3
    );
    store.retire_saved(session, 3).unwrap();
    version.generation = 3;
    store.publish(&dir, &version, 2).unwrap();
    assert!(store.latest(&dir, version.project).unwrap().is_none());
    store.discard(session).unwrap();
    version.generation = 4;
    store.publish(&dir, &version, 2).unwrap();
    assert!(store.latest(&dir, version.project).unwrap().is_none());
    drop(store);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn open_editors_and_copies_of_a_project_have_separate_recovery() {
    let dir = std::env::temp_dir().join(Uuid::new_v4().to_string());
    let mut store = RecoveryStore::open(&dir).unwrap();
    let copy = dir.join("copy");
    std::fs::create_dir(&copy).unwrap();
    let version = RecoveryVersion {
        session: Uuid::new_v4(),
        project: Uuid::new_v4(),
        generation: 1,
        base_revision: ModelRevision("saved".into()),
        base_tip: None,
        records: vec![],
    };
    let lease = store.try_own(version.session).unwrap().unwrap();
    store.publish(&dir, &version, 1).unwrap();
    assert!(store.latest(&dir, version.project).unwrap().is_none());
    drop(lease);
    assert_eq!(
        store
            .latest(&dir, version.project)
            .unwrap()
            .unwrap()
            .session,
        version.session
    );
    assert!(store.latest(&copy, version.project).unwrap().is_none());
    assert!(store.claim_version(&copy, &version).is_err());
    let other_editor = RecoveryStore::open(&dir).unwrap();
    let claim = store.claim_version(&dir, &version).unwrap();
    assert!(other_editor.claim_version(&dir, &version).is_err());
    store.discard(version.session).unwrap();
    drop(claim);
    assert!(other_editor.claim_version(&dir, &version).is_err());
    drop(other_editor);
    drop(store);
    std::fs::remove_dir_all(dir).unwrap();
}
