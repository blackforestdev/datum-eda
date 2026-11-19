//! Real baseline dependencies seal before a lexically earlier blocked Footprint.
use super::*;

fn baseline(kind: &str) -> Vec<u8> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../test-harness/testdata/library/native_authored_baseline_v1/pool")
        .join(kind);
    let file = std::fs::read_dir(directory)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    std::fs::read(file).unwrap()
}

fn setup(f: &Fixture, mode: &str) -> (PathBuf, Uuid, Vec<(String, Vec<u8>)>) {
    let source = f.root.join(format!("dependency-source-{mode}"));
    let mut inputs = vec![
        ("packages".to_owned(), baseline("packages")),
        ("footprints".to_owned(), baseline("footprints")),
    ];
    if mode == "valid" {
        inputs.push(("padstacks".into(), baseline("padstacks")));
    }
    if mode == "wrong-kind" {
        let mut unit: Value = serde_json::from_slice(&baseline("units")).unwrap();
        let stack: Value = serde_json::from_slice(&baseline("padstacks")).unwrap();
        unit["uuid"] = stack["uuid"].clone();
        inputs.push(("units".into(), serde_json::to_vec(&unit).unwrap()));
    }
    for (kind, bytes) in &inputs {
        let directory = source.join(kind);
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join("source.json"), bytes).unwrap();
    }
    let private = f.root.join(format!("dependency-{mode}.sqlite"));
    let store = Uuid::new_v4();
    library_store::tests::request(
        &private,
        json!({"action":"initialize","request_id":store,
        "store_id":store,"collection_id":Uuid::new_v4(),"schema_version":2}),
    )
    .unwrap();
    library_store::tests::request(
        &private,
        json!({"action":"migration_begin","job_id":store,
        "store_id":store,"sources":[{"kind":"native_pool","path":source}],
        "actor":"designer","purpose":"Preserve real baseline dependency order"}),
    )
    .unwrap();
    for _ in 0..=inputs.len() {
        let state = step(&private, store).unwrap();
        if state["phase"] == "sealing" {
            assert_eq!(state["sealed_assets"], 0);
            assert_eq!(state["staged_assets"], inputs.len() as u64);
            return (private, store, inputs);
        }
    }
    panic!("finite inventory did not reach sealing");
}

fn step(path: &Path, store: Uuid) -> Result<Value, crate::error::EngineError> {
    library_store::tests::request(
        path,
        json!({"action":"migration_step","store_id":store,
        "job_id":store,"max_items":1}),
    )
}

fn status(path: &Path, store: Uuid) -> Value {
    library_store::tests::request(
        path,
        json!({"action":"migration_status","store_id":store,
        "job_id":store}),
    )
    .unwrap()
}

fn retained(path: &Path, store: Uuid) -> Vec<String> {
    let conn = library_store::open(path, store, false).unwrap();
    let mut statement = conn
        .prepare("SELECT asset_uuid FROM revisions ORDER BY asset_uuid")
        .unwrap();
    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap()
}

#[test]
fn lexically_blocked_footprint_waits_for_real_owners_across_reopened_checkpoints() {
    let f = fixture();
    let (private, store, inputs) = setup(&f, "valid");
    let id = |kind: &str| {
        serde_json::from_slice::<Value>(&baseline(kind)).unwrap()["uuid"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let package = id("packages");
    let footprint = id("footprints");
    let stack = id("padstacks");
    assert!(package < footprint && footprint < stack);
    assert_eq!(step(&private, store).unwrap()["sealed_assets"], 1);
    assert_eq!(retained(&private, store), vec![package.clone()]);
    let checkpoint = std::fs::read(&private).unwrap();
    let recorded = status(&private, store);
    assert_eq!(status(&private, store), recorded);
    assert_eq!(std::fs::read(&private).unwrap(), checkpoint);
    assert_eq!(step(&private, store).unwrap()["sealed_assets"], 2);
    assert_eq!(
        retained(&private, store),
        vec![package.clone(), stack.clone()]
    );
    assert_eq!(step(&private, store).unwrap()["sealed_assets"], 3);
    assert_eq!(step(&private, store).unwrap()["phase"], "ready");
    let destination = f.root.join("dependency-published.sqlite");
    let published = library_store::tests::request(
        &private,
        json!({"action":"migration_finish",
        "store_id":store,"job_id":store,"destination":destination}),
    )
    .unwrap();
    assert_eq!(published["active_assets"], 3);
    let inspected =
        library_store::tests::request(&destination, json!({"action":"inspect","store_id":store}))
            .unwrap();
    let reference = inspected["roots"]
        .as_array()
        .unwrap()
        .iter()
        .find(|reference| reference["asset_id"] == footprint)
        .unwrap();
    let selected = library_store::tests::request(
        &destination,
        json!({"action":"get","store_id":store,"asset":reference}),
    )
    .unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(selected["payload_json"].as_str().unwrap()).unwrap(),
        serde_json::from_slice::<Value>(&baseline("footprints")).unwrap()
    );
    let source = f.root.join("dependency-source-valid");
    for (kind, bytes) in inputs {
        assert_eq!(
            std::fs::read(source.join(kind).join("source.json")).unwrap(),
            bytes
        );
    }
}

#[test]
fn missing_or_wrong_kind_owner_preserves_explicit_dependency_wait_checkpoint() {
    let f = fixture();
    for mode in ["missing", "wrong-kind"] {
        let (private, store, inputs) = setup(&f, mode);
        let mut refusal = None;
        for _ in 0..=inputs.len() {
            match step(&private, store) {
                Ok(state) => assert_eq!(state["phase"], "sealing"),
                Err(error) => {
                    refusal = Some(error.to_string());
                    break;
                }
            }
        }
        let refusal = refusal.expect("unresolved dependency must refuse explicitly");
        assert!(
            refusal.contains("missing, conflicting or cyclic"),
            "{refusal}"
        );
        let checkpoint = std::fs::read(&private).unwrap();
        let recorded = status(&private, store);
        assert_eq!(recorded["phase"], "sealing");
        assert_eq!(recorded["sealed_assets"], inputs.len() as u64 - 1);
        assert!(
            !retained(&private, store).contains(&"60000000-0000-4000-8000-000000000001".into())
        );
        for _ in 0..2 {
            assert_eq!(step(&private, store).unwrap_err().to_string(), refusal);
            assert_eq!(status(&private, store), recorded);
            assert_eq!(std::fs::read(&private).unwrap(), checkpoint);
        }
        let destination = f
            .root
            .join(format!("dependency-{mode}-never-published.sqlite"));
        assert!(
            library_store::tests::request(
                &private,
                json!({"action":"migration_finish",
            "store_id":store,"job_id":store,"destination":destination})
            )
            .is_err()
        );
        assert!(!destination.exists());
        assert_eq!(std::fs::read(&private).unwrap(), checkpoint);
    }
}
