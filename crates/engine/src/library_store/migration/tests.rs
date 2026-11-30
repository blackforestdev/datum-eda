//! Checkpoint/reopen, stale-source and non-overwrite controls. Full real-library
//! migration and ordinary designer workflow proof remain separate acceptance.
use crate::library_store::{
    self,
    tests::{Fixture, fixture},
};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use uuid::Uuid;
#[path = "ready_tests.rs"]
mod readiness;

fn prepare(f: &Fixture) -> (PathBuf, PathBuf, Uuid) {
    let source = f.root.join("source-pool");
    std::fs::create_dir_all(source.join("units")).unwrap();
    std::fs::write(source.join("units/unit.json"), &f.payload).unwrap();
    let private = f.root.join("private.sqlite");
    let store = Uuid::new_v4();
    library_store::tests::request(
        &private,
        json!({"action":"initialize","request_id":store,
        "store_id":store,"collection_id":Uuid::new_v4(),"schema_version":2}),
    )
    .unwrap();
    let begin = json!({"action":"migration_begin","store_id":store,"job_id":store,
        "sources":[{"kind":"native_pool","path":source}],"actor":"designer",
        "purpose":"Preserve native library"});
    library_store::tests::request(&private, begin.clone()).unwrap();
    library_store::tests::request(&private, begin).unwrap();
    (source, private, store)
}

fn ready(private: &Path, store: Uuid) {
    for _ in 0..8 {
        // Every service call opens a new connection, including after each
        // single-item checkpoint: no in-memory continuation is available.
        let state = library_store::tests::request(
            private,
            json!({"action":"migration_step",
            "store_id":store,"job_id":store,"max_items":1}),
        )
        .unwrap();
        if state["phase"] == "ready" {
            return;
        }
    }
    panic!("single-unit migration did not reach ready");
}

#[test]
fn resumes_checkpoints_preserves_unknown_values_and_publishes_idempotently() {
    let f = fixture();
    let (source, private, store) = prepare(&f);
    ready(&private, store);
    let before =
        library_store::tests::request(&private, json!({"action":"inspect","store_id":store}))
            .unwrap();
    assert_eq!(before["active_assets"], 0);
    let destination = f.root.join("published.sqlite");
    let finish = json!({"action":"migration_finish","store_id":store,"job_id":store,"destination":destination});
    let result = library_store::tests::request(&private, finish.clone()).unwrap();
    assert_eq!(result["outcome"], "published");
    assert_eq!(result["active_assets"], 1);
    assert_eq!(
        result["source_coverage"],
        json!({"complete":true, "by_kind":{"unit":{"total":1,"imported":1,"refused":0}}})
    );
    let description = library_store::tests::request(
        &destination,
        json!({"action":"describe","include_source_coverage":true}),
    )
    .unwrap();
    assert_eq!(description["source_coverage"], result["source_coverage"]);
    assert!(
        library_store::tests::request(&destination, json!({"action":"describe"}))
            .unwrap()
            .get("source_coverage")
            .is_none()
    );
    assert_eq!(
        library_store::tests::request(&private, finish).unwrap()["outcome"],
        "already_published"
    );
    let inspected =
        library_store::tests::request(&destination, json!({"action":"inspect","store_id":store}))
            .unwrap();
    let reference = inspected["roots"][0].clone();
    let asset = library_store::tests::request(
        &destination,
        json!({"action":"get","store_id":store,"asset":reference}),
    )
    .unwrap();
    let migrated: Value = serde_json::from_str(asset["payload_json"].as_str().unwrap()).unwrap();
    assert_eq!(
        migrated,
        serde_json::from_slice::<Value>(&f.payload).unwrap()
    );
    assert_eq!(
        std::fs::read(source.join("units/unit.json")).unwrap(),
        f.payload
    );
}

#[test]
fn completed_search_pages_working_and_refused_sources_without_exposing_private_inventory() {
    let f = fixture();
    let source = f.root.join("unavailable-footprints");
    std::fs::create_dir_all(&source).unwrap();
    let file = source.join("AAA_unavailable.kicad_mod");
    let raw=b"(footprint AAA_unavailable (layer F.Cu) (pad 1 smd unsupported_shape (at 0 0) (size 1 1) (layers F.Cu)))";
    std::fs::write(&file, raw).unwrap();
    let native = f.root.join("search-native");
    std::fs::create_dir_all(native.join("units")).unwrap();
    std::fs::write(native.join("units/unit.json"), &f.payload).unwrap();
    let private = f.root.join("search-private.sqlite");
    let store = Uuid::new_v4();
    library_store::tests::request(
        &private,
        json!({"action":"initialize","request_id":store,
        "store_id":store,"collection_id":Uuid::new_v4(),"schema_version":2}),
    )
    .unwrap();
    library_store::tests::request(&private,json!({"action":"migration_begin","store_id":store,
        "job_id":store,"sources":[{"kind":"native_pool","path":native},
        {"kind":"installed_footprints","path":source}],"actor":"designer","purpose":"Account for unavailable sources"})).unwrap();
    let state = library_store::tests::request(
        &private,
        json!({"action":"migration_step","store_id":store,
        "job_id":store,"max_items":1000}),
    )
    .unwrap();
    assert_eq!(state["phase"], "ready");
    let search = |db: &Path, offset, expected, kind| {
        library_store::tests::request(
            db,
            json!({"action":"search",
        "store_id":store,"query":"","offset":offset,"limit":1,"expected_generation":expected,"kind":kind}),
        )
    };
    assert!(
        search(&private, 0, Value::Null, Value::Null).unwrap()["results"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let published = f.root.join("search-published.sqlite");
    let publication = library_store::tests::request(
        &private,
        json!({"action":"migration_finish","store_id":store,
        "job_id":store,"destination":published}),
    )
    .unwrap();
    assert_eq!(
        publication["source_coverage"],
        json!({"complete":false,"by_kind":{
            "unit":{"total":1,"imported":1,"refused":0},
            "footprint":{"total":1,"imported":0,"refused":1}
        }})
    );
    let first = search(&published, 0, Value::Null, Value::Null).unwrap();
    assert!(first["results"][0]["asset"].is_null());
    assert_eq!(first["results"][0]["source_key"], json!(file));
    assert_eq!(first["results"][0]["status"], "unavailable");
    assert!(
        first["results"][0]["reason"]
            .as_str()
            .is_some_and(|s| !s.is_empty())
    );
    assert!(search(&published, 1, Value::Null, Value::Null).is_err());
    assert!(search(&published, 1, json!(0), Value::Null).is_err());
    let second = search(&published, 1, json!(1), Value::Null).unwrap();
    assert_eq!(
        second["results"][0]["asset"]["asset_id"],
        json!(f.asset.asset_id)
    );
    assert_eq!(
        search(&published, 0, json!(1), json!("unit")).unwrap()["results"][0]["asset"]["asset_id"],
        json!(f.asset.asset_id)
    );
    let conn = library_store::open(&published, store, false).unwrap();
    let digest = crate::library_assets::AssetDigest::blob(raw);
    let bytes: Vec<u8> = conn
        .query_row(
            "SELECT bytes FROM content WHERE digest=?1",
            [digest.as_str()],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(bytes, raw);
}

#[test]
fn refuses_changed_source_and_preserves_private_checkpoint_and_destination() {
    let f = fixture();
    let (source, private, store) = prepare(&f);
    ready(&private, store);
    let file = source.join("units/unit.json");
    let mut changed: Value = serde_json::from_slice(&f.payload).unwrap();
    changed["name"] = json!("Source changed after inventory");
    std::fs::write(&file, changed.to_string()).unwrap();
    let destination = f.root.join("published.sqlite");
    let finish = json!({"action":"migration_finish","store_id":store,"job_id":store,"destination":destination});
    assert!(library_store::tests::request(&private, finish.clone()).is_err());
    assert!(!destination.exists());
    assert_eq!(
        library_store::tests::request(
            &private,
            json!({"action":"migration_status","store_id":store,"job_id":store})
        )
        .unwrap()["phase"],
        "ready"
    );
    assert_eq!(
        library_store::tests::request(&private, json!({"action":"inspect","store_id":store}))
            .unwrap()["active_assets"],
        0
    );
    std::fs::write(&file, &f.payload).unwrap();
    std::fs::write(&destination, b"existing unrelated data").unwrap();
    assert!(library_store::tests::request(&private, finish).is_err());
    assert_eq!(
        std::fs::read(&destination).unwrap(),
        b"existing unrelated data"
    );
}

#[test]
fn legacy_active_identity_refuses_each_checkpoint_phase_and_preserves_rows() {
    let f = fixture();
    let (source, private, store) = prepare(&f);
    let begin = json!({"action":"migration_begin","store_id":store,"job_id":store,
        "sources":[{"kind":"native_pool","path":source}],"actor":"designer",
        "purpose":"Preserve native library"});
    let step = json!({"action":"migration_step","store_id":store,"job_id":store,"max_items":1});
    let conn = rusqlite::Connection::open(&private).unwrap();
    conn.execute(
        "UPDATE migration_job SET request=json_remove(request,'$.adapter_identity_version')",
        [],
    )
    .unwrap();
    for phase in [
        "history",
        "history_headers",
        "history_relations",
        "history_select",
        "inventory",
        "sealing",
        "ready",
    ] {
        conn.execute("UPDATE migration_job SET phase=?1", [phase])
            .unwrap();
        for action in [&begin, &step] {
            let error = library_store::tests::request(&private, action.clone()).unwrap_err();
            assert!(
                error
                    .to_string()
                    .contains("legacy or unsupported conversion identity"),
                "{error}"
            );
        }
        let status = library_store::tests::request(
            &private,
            json!({"action":"migration_status","job_id":store,"store_id":store}),
        )
        .unwrap();
        assert_eq!(status["phase"], phase);
        assert_eq!(status["adapter_matches"], false);
        assert_eq!(status["staged_assets"], 0);
        assert_eq!(status["sealed_assets"], 0);
    }
    let destination = f.root.join("unexpected.sqlite");
    let error = library_store::tests::request(&private,json!({"action":"migration_finish","store_id":store,"job_id":store,"destination":destination})).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("legacy or unsupported conversion identity")
    );
    assert!(!destination.exists());
}
