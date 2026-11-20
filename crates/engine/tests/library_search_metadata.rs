//! Search repair cannot become an automated engineering-write capability.
use eda_engine::{api::Engine, substrate::CommitSource};
use serde_json::json;
use uuid::Uuid;

#[test]
fn search_metadata_repair_requires_manual_origin_and_exact_generation() {
    if let Some(root) = std::env::var_os("DATUM_METADATA_TEST_CHILD_ROOT") {
        eda_engine::api::native_write::library_assets::initialize_library_service_from_environment(
        )
        .unwrap();
        check_repair(std::path::Path::new(&root));
        return;
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/test-artifacts")
        .join(format!("search-metadata-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&root).unwrap();
    let policy = root.join("test-policy.json");
    std::fs::write(
        &policy,
        serde_json::to_vec(&json!({
        "metadata_bytes":65536,"blob_bytes":65536,"files":16,"depth":4,
        "total_bytes":262144}))
        .unwrap(),
    )
    .unwrap();
    // A fresh test process owns the trusted fixture policy. No unsafe mutation
    // of the test harness environment or owner's cached configuration is needed.
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "search_metadata_repair_requires_manual_origin_and_exact_generation",
            "--nocapture",
        ])
        .env("DATUM_METADATA_TEST_CHILD_ROOT", &root)
        .env("DATUM_LIBRARY_RESOURCE_POLICY_FILE", &policy)
        .status()
        .unwrap();
    assert!(status.success());
    std::fs::remove_dir_all(root).unwrap();
}

fn check_repair(root: &std::path::Path) {
    let path = root.join("library.sqlite");
    let store = Uuid::new_v4();
    let call = |value, source| Engine::library_store_request_with_source(&path, value, source);
    call(
        json!({"action":"initialize","request_id":Uuid::new_v4(),
        "store_id":store,"collection_id":Uuid::new_v4(),"schema_version":2}),
        CommitSource::Test,
    )
    .unwrap();
    let request = json!({"action":"refresh_search_metadata","store_id":store,
        "expected_generation":0});
    assert!(call(request.clone(), CommitSource::Tool).is_err());
    assert!(call(request.clone(), CommitSource::Assistant).is_err());
    let mut stale = request.clone();
    stale["expected_generation"] = json!(1);
    assert!(call(stale, CommitSource::Cli).is_err());
    for _ in 0..2 {
        let result = call(request.clone(), CommitSource::Cli).unwrap();
        assert_eq!(result["generation"], 0);
        assert_eq!(result["search_metadata_updated"], 0);
        assert_eq!(result["engineering_changed"], false);
    }
}
