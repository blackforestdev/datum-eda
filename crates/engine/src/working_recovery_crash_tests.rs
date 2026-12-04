use super::*;
use crate::substrate::ModelRevision;
use std::os::unix::process::ExitStatusExt;

const CHILD: &str = "DATUM_TEST_RECOVERY_CRASH_ROOT";
const VERSION: &str = "DATUM_TEST_RECOVERY_CRASH_SESSION";

pub(super) fn interrupt_pending_recovery(id: Uuid) {
    if std::env::var(VERSION).ok().as_deref() == Some(id.to_string().as_str()) {
        std::process::Command::new("kill")
            .args(["-KILL", &std::process::id().to_string()])
            .status()
            .unwrap();
        unreachable!("child must be killed before SQLite commits the replacement");
    }
}

fn version(session: Uuid, generation: u64) -> RecoveryVersion {
    RecoveryVersion {
        session,
        project: session,
        generation,
        base_revision: ModelRevision("base".into()),
        base_tip: None,
        records: vec![],
    }
}

#[test]
fn interruption_preserves_the_preceding_complete_recovery_version() {
    if let Some(root) = std::env::var_os(CHILD) {
        let root = std::path::PathBuf::from(root);
        let session = std::env::var(VERSION).unwrap().parse().unwrap();
        let mut store = RecoveryStore::open(&root).unwrap();
        store.publish(&root, &version(session, 2), 1).unwrap();
        panic!("child crossed the recovery commit boundary");
    }
    let session = Uuid::new_v4();
    let root = std::env::temp_dir().join(format!("datum-recovery-crash-{session}"));
    {
        let mut store = RecoveryStore::open(&root).unwrap();
        store.publish(&root, &version(session, 1), 1).unwrap();
    }
    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "working_recovery::crash_tests::interruption_preserves_the_preceding_complete_recovery_version"])
        .env(CHILD, &root).env(VERSION, session.to_string()).status().unwrap();
    assert_eq!(child.signal(), Some(9));
    let mut reopened = RecoveryStore::open(&root).unwrap();
    assert_eq!(
        reopened.latest(&root, session).unwrap().unwrap().generation,
        1
    );
    reopened.publish(&root, &version(session, 2), 1).unwrap();
    assert_eq!(
        reopened.latest(&root, session).unwrap().unwrap().generation,
        2
    );
    drop(reopened);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn full_recovery_store_preserves_last_version_and_accepts_retry() {
    let session = Uuid::new_v4();
    let root = std::env::temp_dir().join(format!("datum-recovery-full-{session}"));
    let mut store = RecoveryStore::open(&root).unwrap();
    store.publish(&root, &version(session, 1), 1).unwrap();
    // Constrain this database only. SQLite reports the same SQLITE_FULL result
    // as a full volume without consuming disk space shared with other tests.
    let pages: u32 = store
        .0
        .query_row("PRAGMA page_count", [], |r| r.get(0))
        .unwrap();
    let limit = |store: &RecoveryStore, n: u32| -> u32 {
        store
            .0
            .query_row(&format!("PRAGMA max_page_count={n}"), [], |r| r.get(0))
            .unwrap()
    };
    assert_eq!(limit(&store, pages), pages);
    let mut next = version(session, 2);
    next.base_revision = ModelRevision("a".repeat(256 * 1024));
    let error = store.publish(&root, &next, 1).unwrap_err();
    assert!(
        error.to_string().contains("database or disk is full"),
        "{error}"
    );
    assert_eq!(store.latest(&root, session).unwrap().unwrap().generation, 1);
    assert_eq!(limit(&store, pages + 2048), pages + 2048);
    store.publish(&root, &next, 1).unwrap();
    drop(store);
    let reopened = RecoveryStore::open(&root).unwrap();
    assert_eq!(
        reopened.latest(&root, session).unwrap().unwrap().generation,
        2
    );
    drop(reopened);
    std::fs::remove_dir_all(root).unwrap();
}
