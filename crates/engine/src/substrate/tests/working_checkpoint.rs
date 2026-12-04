use super::*;
use std::{os::unix::process::ExitStatusExt, process::Command, sync::Arc};

const MANIFEST: &str = "project.json";
const BOARD: &str = "board/board.json";
const SHEET: &str = "schematic/sheets/main.json";

fn provenance() -> CommitProvenance {
    CommitProvenance {
        actor: "designer".into(),
        source: CommitSource::Test,
        reason: "edit project".into(),
    }
}

fn edit(model: &mut DesignModel, root: &Path, operations: Vec<Operation>) {
    model
        .commit_journaled(
            root,
            OperationBatch {
                batch_id: Uuid::new_v4(),
                expected_model_revision: Some(model.model_revision.clone()),
                provenance: provenance(),
                operations,
            },
        )
        .unwrap();
}

struct Fixture {
    base: DesignModel,
    edited: DesignModel,
    images: Vec<BTreeMap<String, Arc<serde_json::Value>>>,
    root: PathBuf,
    reference: PathBuf,
    package: Uuid,
}

impl Fixture {
    fn new(root: PathBuf) -> Self {
        let project = Uuid::new_v4();
        let board = Uuid::new_v4();
        let package = Uuid::new_v4();
        let text = Uuid::new_v4();
        let reference = root.join("reference-fixture");
        for path in [&root, &reference] {
            write_project_with_board_package(path, project, board, package);
        }
        let base = ProjectResolver::new(&root).resolve().unwrap();
        let mut edited = ProjectResolver::new(&reference).resolve().unwrap();
        let mut images = Vec::new();
        for (operations, relative) in [
            (
                vec![Operation::SetBoardPackageValue {
                    package_id: package,
                    value: "first".into(),
                }],
                BOARD,
            ),
            (
                vec![Operation::SetProjectName {
                    project_id: project,
                    name: "Renamed".into(),
                }],
                MANIFEST,
            ),
            (
                vec![Operation::CreateSchematicText {
                    sheet_id: Uuid::new_v5(&project, b"sheet"),
                    text_id: text,
                    text: serde_json::json!({"uuid":text,"text":"VIN","position":{"x":150,"y":160},"rotation":90}),
                }],
                SHEET,
            ),
        ] {
            edit(&mut edited, &reference, operations);
            images.push(BTreeMap::from([(
                relative.to_string(),
                Arc::new(read_json_value(&reference.join(relative)).unwrap()),
            )]));
        }
        Self {
            base,
            edited,
            images,
            root,
            reference,
            package,
        }
    }

    fn publish(&self) -> Result<(), EngineError> {
        crate::revision::save_working_checkpoint(
            &self.root,
            &self.base,
            &self.edited,
            self.edited.journal.iter().zip(&self.images),
        )
    }
}

fn assert_captured(root: &Path) -> DesignModel {
    let reopened = ProjectResolver::new(root).resolve().unwrap();
    let reference = root.join("reference-fixture");
    let expected = ProjectResolver::new(&reference).resolve().unwrap();
    assert_eq!(reopened.journal, expected.journal);
    assert_eq!(reopened.journal_cursor, expected.journal_cursor);
    assert_eq!(reopened.model_revision, expected.model_revision);
    for relative in [BOARD, MANIFEST, SHEET] {
        assert_eq!(
            std::fs::read(root.join(relative)).unwrap(),
            std::fs::read(reference.join(relative)).unwrap()
        );
    }
    assert!(
        reopened
            .diagnostics
            .iter()
            .all(|d| d.code != "revision_integrity_unavailable")
    );
    reopened
}

#[test]
fn working_checkpoint_reopens_with_each_captured_gesture() {
    let fixture = Fixture::new(temp_project_root("working_checkpoint"));
    fixture.publish().unwrap();
    let mut reopened = assert_captured(&fixture.root);
    fixture.publish().unwrap();
    let undo = reopened
        .commit_journal_undo(&fixture.root, provenance())
        .unwrap();
    assert_eq!(
        undo.transaction.undo_of,
        Some(fixture.edited.journal.last().unwrap().transaction_id)
    );
    assert!(
        read_json_value(&fixture.root.join(SHEET)).unwrap()["texts"]
            .as_object()
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        std::fs::read(fixture.root.join(BOARD)).unwrap(),
        std::fs::read(fixture.reference.join(BOARD)).unwrap()
    );
}

#[test]
fn working_checkpoint_preserves_concurrent_writer() {
    let fixture = Fixture::new(temp_project_root("working_checkpoint_conflict"));
    let mut peer = ProjectResolver::new(&fixture.root).resolve().unwrap();
    edit(
        &mut peer,
        &fixture.root,
        vec![Operation::SetBoardPackageValue {
            package_id: fixture.package,
            value: "external".into(),
        }],
    );
    assert!(
        fixture
            .publish()
            .unwrap_err()
            .to_string()
            .contains("persisted Project changed")
    );
    assert_eq!(
        ProjectResolver::new(&fixture.root)
            .resolve()
            .unwrap()
            .journal,
        peer.journal
    );
}

#[test]
fn working_checkpoint_process_interruption() {
    const ROOT: &str = "DATUM_TEST_CHECKPOINT_ROOT";
    if let Some(root) = std::env::var_os(ROOT) {
        let fixture = Fixture::new(PathBuf::from(root));
        fixture.publish().unwrap();
        panic!("writer passed the requested interruption point");
    }
    for point in [
        "prepared",
        "first_projection",
        "manifest_projection",
        "all_projections",
    ] {
        let root = temp_project_root("working_checkpoint_kill");
        let status = Command::new(std::env::current_exe().unwrap())
            .arg("--exact")
            .arg("substrate::tests::revision_integrity::working_checkpoint::working_checkpoint_process_interruption")
            .env(ROOT, &root)
            .env("DATUM_TEST_CHECKPOINT_STOP", point)
            .status()
            .unwrap();
        assert_eq!(status.signal(), Some(9), "fault point {point}");
        if point == "prepared" {
            let old = ProjectResolver::new(&root).resolve().unwrap();
            assert!(old.journal.is_empty());
            assert_eq!(old.project.name, "resolver-test");
            assert!(
                read_json_value(&root.join(SHEET)).unwrap()["texts"]
                    .as_object()
                    .unwrap()
                    .is_empty()
            );
            assert!(
                read_json_value(&root.join(BOARD)).unwrap()["packages"]
                    .as_object()
                    .unwrap()
                    .values()
                    .all(|p| p["value"] == "OLD")
            );
        } else {
            assert_captured(&root);
        }
    }
}

#[test]
fn working_checkpoint_extends_existing_native_history() {
    let mut fixture = Fixture::new(temp_project_root("working_checkpoint_extend"));
    fixture.publish().unwrap();
    let base = assert_captured(&fixture.root);
    edit(
        &mut fixture.edited,
        &fixture.reference,
        vec![Operation::SetBoardPackageValue {
            package_id: fixture.package,
            value: "next".into(),
        }],
    );
    let image = BTreeMap::from([(
        BOARD.to_string(),
        Arc::new(read_json_value(&fixture.reference.join(BOARD)).unwrap()),
    )]);
    let record = fixture.edited.journal.last().unwrap();
    crate::revision::save_working_checkpoint(
        &fixture.root,
        &base,
        &fixture.edited,
        std::iter::once((record, &image)),
    )
    .unwrap();
    assert_captured(&fixture.root);
}

#[test]
fn working_checkpoint_retries_after_unavailable_history_directory() {
    let fixture = Fixture::new(temp_project_root("working_checkpoint_target_error"));
    let blobs = fixture.root.join(".datum/revision/v1/blobs");
    std::fs::create_dir_all(blobs.parent().unwrap()).unwrap();
    std::fs::write(&blobs, "unavailable target").unwrap();
    assert!(fixture.publish().is_err());
    assert_eq!(
        ProjectResolver::new(&fixture.root)
            .resolve()
            .unwrap()
            .journal,
        fixture.base.journal
    );
    assert!(!fixture.root.join(".datum/revision/write.lock").exists());
    std::fs::remove_file(blobs).unwrap();
    fixture.publish().unwrap();
    assert_captured(&fixture.root);
}

#[test]
fn working_checkpoint_preserves_header_outside_the_typed_edit() {
    let mut fixture = Fixture::new(temp_project_root("working_manifest_mismatch"));
    let captured = fixture
        .images
        .iter_mut()
        .find_map(|images| images.get_mut(MANIFEST))
        .unwrap();
    Arc::make_mut(captured)["schematic"] = serde_json::json!("schematic/other.json");
    assert!(
        fixture
            .publish()
            .unwrap_err()
            .to_string()
            .contains("manifest postimage differs")
    );
    let reopened = ProjectResolver::new(&fixture.root).resolve().unwrap();
    assert_eq!(reopened.journal, fixture.base.journal);
    assert_eq!(reopened.project, fixture.base.project);
}

#[test]
fn working_checkpoint_creates_and_deletes_source_shards_with_history() {
    const ROOT: &str = "DATUM_TEST_SHARD_CHECKPOINT_ROOT";
    if let Some(root) = std::env::var_os(ROOT) {
        save_lifecycle(PathBuf::from(root), false, false);
        panic!("source lifecycle interruption did not fire");
    }
    save_lifecycle(
        temp_project_root("working_checkpoint_lifecycle"),
        true,
        false,
    );
    save_lifecycle(
        temp_project_root("working_checkpoint_transient_source"),
        false,
        true,
    );
    for point in [
        "birth_projection",
        "v2_prepared",
        "v2_decided",
        "deletion_projection",
        "v2_installed",
        "v2_retired",
    ] {
        let root = temp_project_root("working_checkpoint_lifecycle_kill");
        let status=Command::new(std::env::current_exe().unwrap()).arg("--exact")
            .arg("substrate::tests::revision_integrity::working_checkpoint::working_checkpoint_creates_and_deletes_source_shards_with_history")
            .env(ROOT,&root).env("DATUM_TEST_CHECKPOINT_STOP",point).status().unwrap();
        assert_eq!(status.signal(), Some(9), "{point}");
        if matches!(point, "v2_decided" | "deletion_projection" | "v2_installed") {
            assert!(
                root.join(".datum/revision/write.lock/working-checkpoint-v2.json")
                    .is_file()
            );
            assert!(
                !root
                    .join(".datum/revision/write.lock/working-checkpoint-v1.json")
                    .exists()
            );
        }
        if matches!(point, "v2_prepared" | "v2_retired") {
            assert!(!root.join(".datum/revision/write.lock").exists());
        }
        let saved = ProjectResolver::new(&root).resolve().unwrap();
        if point == "v2_prepared" {
            assert_eq!(saved.journal.len(), 1);
            assert!(root.join("schematic/sheets/child.json").is_file());
            continue;
        }
        let reference = ProjectResolver::new(root.join("reference-fixture"))
            .resolve()
            .unwrap();
        assert_eq!(saved.journal, reference.journal);
        assert_eq!(saved.model_revision, reference.model_revision);
        assert_eq!(
            root.join("schematic/sheets/child.json").is_file(),
            point == "birth_projection"
        );
    }
}

fn save_lifecycle(root: PathBuf, check_collision: bool, combined: bool) {
    use crate::revision::working_checkpoint::WorkingShardChange;
    let project = Uuid::new_v4();
    let board = Uuid::new_v4();
    let reference = root.join("reference-fixture");
    for path in [&root, &reference] {
        write_minimal_project(path, project, board);
    }
    let child = "schematic/sheets/child.json";
    let sheet_id = Uuid::new_v4();
    let schematic_id = Uuid::new_v5(&project, b"schematic");
    let mut sheet = read_json_value(&root.join(SHEET)).unwrap();
    sheet["uuid"] = serde_json::json!(sheet_id);
    let path = "sheets/child.json";
    let mut edited = ProjectResolver::new(&reference).resolve().unwrap();
    let mut pending = Vec::new();
    for op in [
        Operation::CreateSchematicSheet {
            schematic_id,
            sheet_id,
            relative_path: path.into(),
            sheet: sheet.clone(),
        },
        Operation::DeleteSchematicSheet {
            schematic_id,
            sheet_id,
            relative_path: path.into(),
            sheet,
        },
    ] {
        let base = ProjectResolver::new(&root).resolve().unwrap();
        let create = matches!(&op, Operation::CreateSchematicSheet { .. });
        edit(&mut edited, &reference, vec![op]);
        let images = BTreeMap::from([
            (
                "schematic/schematic.json".into(),
                WorkingShardChange {
                    kind: SourceShardKind::SchematicRoot,
                    value: Some(Arc::new(
                        read_json_value(&reference.join("schematic/schematic.json")).unwrap(),
                    )),
                },
            ),
            (
                child.into(),
                WorkingShardChange {
                    kind: SourceShardKind::SchematicSheet,
                    value: create
                        .then(|| Arc::new(read_json_value(&reference.join(child)).unwrap())),
                },
            ),
        ]);
        pending.push(images);
        if combined && create {
            continue;
        }
        let publish = || {
            crate::revision::working_checkpoint::save_working_checkpoint_changes(
                &root,
                &base,
                &edited,
                edited.journal[base.journal.len()..]
                    .iter()
                    .zip(pending.iter().cloned())
                    .map(Ok),
            )
        };
        if create && check_collision {
            std::fs::write(root.join(child), b"external bytes").unwrap();
            assert!(publish().is_err());
            assert_eq!(std::fs::read(root.join(child)).unwrap(), b"external bytes");
            std::fs::remove_file(root.join(child)).unwrap();
        }
        publish().unwrap();
        pending.clear();
        let reopened = ProjectResolver::new(&root).resolve().unwrap();
        assert_eq!(reopened.journal, edited.journal);
        assert_eq!(root.join(child).exists(), create);
        assert_eq!(
            reopened
                .source_shards
                .iter()
                .any(|s| s.relative_path == child),
            create
        );
    }
    let mut reopened = ProjectResolver::new(&root).resolve().unwrap();
    reopened.commit_journal_undo(&root, provenance()).unwrap();
    assert!(root.join(child).is_file());
}

#[test]
fn working_checkpoint_releases_each_gesture_before_requesting_the_next() {
    use crate::revision::working_checkpoint::{
        WorkingShardChange, save_working_checkpoint_changes,
    };
    let fixture = Fixture::new(temp_project_root("working_checkpoint_stream"));
    let mut last: std::sync::Weak<serde_json::Value> = std::sync::Weak::new();
    let generations = fixture
        .edited
        .journal
        .iter()
        .zip(&fixture.images)
        .map(|(tx, images)| {
            assert!(
                last.upgrade().is_none(),
                "writer retained the previous gesture's source payload"
            );
            let mut changes = BTreeMap::new();
            for (path, source) in images {
                let value = Arc::new(source.as_ref().clone());
                last = Arc::downgrade(&value);
                let kind = fixture
                    .edited
                    .source_shards
                    .iter()
                    .find(|s| &s.relative_path == path)
                    .unwrap()
                    .kind
                    .clone();
                changes.insert(
                    path.clone(),
                    WorkingShardChange {
                        kind,
                        value: Some(value),
                    },
                );
            }
            Ok((tx, changes))
        });
    save_working_checkpoint_changes(&fixture.root, &fixture.base, &fixture.edited, generations)
        .unwrap();
    assert!(last.upgrade().is_none());
    assert_captured(&fixture.root);
}
