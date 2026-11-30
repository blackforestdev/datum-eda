//! Reuse must preserve generation/corruption refusals and complete filtering.
use super::*;
use crate::library_store::tests::{fixture, request};

fn search(store: Uuid) -> Value {
    json!({"action":"search","store_id":store,"query":"r","kind":"unit",
        "offset":0,"limit":32,"include_unavailable":false})
}

#[test]
fn repeated_search_reuses_only_unchanged_verified_connection() {
    let fixture = fixture();
    let mut reader = SearchReader::default();
    let request = search(fixture.store);
    let first = reader.request(&fixture.db, request.clone()).unwrap();
    assert_eq!(first["total_matches"], 1);
    assert_eq!(reader.request(&fixture.db, request.clone()).unwrap(), first);
    assert_eq!(reader.verifications, 1);
    // Same-generation tampering must still invalidate verification credit.
    let writer = Connection::open(&fixture.db).unwrap();
    writer.execute("DELETE FROM search_documents", []).unwrap();
    assert!(reader.request(&fixture.db, request.clone()).is_err());
    assert_eq!(reader.verifications, 2);
    assert!(reader.request(&fixture.db, request).is_err());
    assert_eq!(
        reader.verifications, 3,
        "a failed verification is never cached"
    );
}

#[test]
fn replaced_database_never_inherits_a_connection_witness() {
    let fixture = fixture();
    let mut reader = SearchReader::default();
    let value = search(fixture.store);
    reader.request(&fixture.db, value.clone()).unwrap();
    let copy = fixture.root.join("replacement.sqlite");
    std::fs::copy(&fixture.db, &copy).unwrap();
    std::fs::rename(&copy, &fixture.db).unwrap();
    reader.request(&fixture.db, value).unwrap();
    assert_eq!(reader.verifications, 2);
}

#[test]
fn availability_is_filtered_before_paging_and_counted_over_all_matches() {
    let fixture = fixture();
    let conn = Connection::open(&fixture.db).unwrap();
    conn.execute_batch(
        "CREATE TABLE migration_job(singleton INTEGER PRIMARY KEY,phase TEXT);
        INSERT INTO migration_job VALUES(1,'complete');
        CREATE TABLE migration_inventory(entry TEXT,status TEXT,refusal TEXT);",
    )
    .unwrap();
    for index in 0..40 {
        conn.execute("INSERT INTO migration_inventory VALUES(?1,'refused','unsupported source')",
            [json!({"kind":"unit","name":format!("+r{index:02}"),"source_key":format!("refused-{index}")}).to_string()]).unwrap();
    }
    let mut reader = SearchReader::default();
    let mut value = search(fixture.store);
    let supported = reader.request(&fixture.db, value.clone()).unwrap();
    assert_eq!(supported["results"].as_array().unwrap().len(), 1);
    assert_eq!(supported["results"][0]["status"], "supported");
    assert_eq!(supported["total_matches"], 1);
    assert!(supported["next_offset"].is_null());
    value["include_unavailable"] = json!(true);
    let mixed = reader.request(&fixture.db, value.clone()).unwrap();
    assert_eq!(mixed["results"].as_array().unwrap().len(), 32);
    assert_eq!(mixed["total_matches"], 41);
    assert_eq!(mixed["next_offset"], 32);
    assert!(
        mixed["results"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["status"] == "unavailable")
    );
    // Compatibility callers retain refusal inspection without a new flag.
    value.as_object_mut().unwrap().remove("include_unavailable");
    assert_eq!(
        request(&fixture.db, value.clone()).unwrap()["total_matches"],
        41
    );
    value["expected_generation"] = mixed["generation"].clone();
    value["offset"] = json!(32);
    let last = reader.request(&fixture.db, value.clone()).unwrap();
    assert_eq!(last["results"].as_array().unwrap().len(), 9);
    assert_eq!(last["total_matches"], 41);
    assert!(last["next_offset"].is_null());
    value["offset"] = json!(999);
    let empty = reader.request(&fixture.db, value).unwrap();
    assert!(empty["results"].as_array().unwrap().is_empty());
    assert_eq!(
        empty["total_matches"], 41,
        "an empty page is not an empty catalog"
    );
}

#[test]
fn wal_commit_and_stale_generation_cannot_reuse_old_verification() {
    let fixture = fixture();
    let writer = Connection::open(&fixture.db).unwrap();
    writer.pragma_update(None, "journal_mode", "WAL").unwrap();
    let mut reader = SearchReader::default();
    let mut value = search(fixture.store);
    let first = reader.request(&fixture.db, value.clone()).unwrap();
    value["expected_generation"] = first["generation"].clone();
    writer
        .execute("UPDATE store_metadata SET generation=generation+1", [])
        .unwrap();
    let error = reader
        .request(&fixture.db, value.clone())
        .unwrap_err()
        .to_string();
    assert!(error.contains("generation changed"), "{error}");
    value.as_object_mut().unwrap().remove("expected_generation");
    assert!(
        reader.request(&fixture.db, value).is_err(),
        "the stale sealed projection is not trusted"
    );
}

#[test]
fn replacement_between_connection_selection_and_snapshot_is_refused() {
    let fixture = fixture();
    let mut reader = SearchReader::default();
    let value = search(fixture.store);
    reader.request(&fixture.db, value.clone()).unwrap();
    let replacement = fixture.root.join("new-file.sqlite");
    std::fs::copy(&fixture.db, &replacement).unwrap();
    let error = reader
        .request_at_snapshot(&fixture.db, value, || {
            std::fs::rename(&replacement, &fixture.db).unwrap();
        })
        .unwrap_err()
        .to_string();
    assert!(error.contains("replaced"), "{error}");
    assert!(reader.entry.as_ref().unwrap().verified.is_none());
}

#[test]
fn reopened_footprint_search_combines_terms_across_name_and_description() {
    let f = fixture();
    let pool = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../test-harness/testdata/library/native_authored_baseline_v1/pool");
    let mut generation = 1;
    let mut create = |kind: &str, payload: Value| {
        let result = request(&f.db, json!({"action":"create","store_id":f.store,
            "request_id":Uuid::new_v4(),"expected_generation":generation,"kind":kind,
            "payload_json":payload.to_string(),"actor":"designer","purpose":"Author footprint fixture"})).unwrap();
        generation = result["generation"].as_u64().unwrap();
    };
    let baseline = |directory: &str| -> Value {
        let file = std::fs::read_dir(pool.join(directory))
            .unwrap()
            .next()
            .unwrap()
            .unwrap();
        serde_json::from_slice(&std::fs::read(file.path()).unwrap()).unwrap()
    };
    create("package", baseline("packages"));
    create("padstack", baseline("padstacks"));
    for pitch in ["1.27", "2.54"] {
        let mut payload = baseline("footprints");
        payload["uuid"] = json!(Uuid::new_v4());
        payload["name"] = json!(format!("Header P{pitch}"));
        payload["description"] = json!("Latching connector");
        if pitch == "2.54" {
            payload["library_family"] = json!("Connector_IDC");
            payload["tags"] = json!(["étage"]);
        }
        create("footprint", payload);
    }
    let mut reader = SearchReader::default();
    let mut query = json!({"action":"search","store_id":f.store,"kind":"footprint",
        "query":"LATCH  2.54 header","offset":0,"limit":1,"expected_generation":generation});
    let page = reader.request(&f.db, query.clone()).unwrap();
    assert_eq!(page["total_matches"], 1);
    assert_eq!(page["results"][0]["name"], "Header P2.54");
    query["offset"] = json!(1);
    let empty = reader.request(&f.db, query).unwrap();
    assert_eq!(empty["total_matches"], 1);
    assert_eq!(empty["results"], json!([]));

    let db = open(&f.db, f.store, true).unwrap();
    let search = json!({"action":"search","store_id":f.store,"query":"ÉTAGE IDC",
        "kind":"footprint","offset":0,"limit":1,"expected_generation":generation});
    let original = reader.request(&f.db, search.clone()).unwrap();
    assert_eq!(original["total_matches"], 1);
    let refresh = json!({"action":"refresh_search_metadata","store_id":f.store,
                         "expected_generation":generation});
    for damage in [
        "UPDATE footprint_meta SET library_family='Wrong family'",
        "DELETE FROM footprint_meta",
        "DROP TRIGGER project_native_footprint",
    ] {
        db.execute_batch(damage).unwrap();
        assert!(reader.request(&f.db, search.clone()).is_err());
        assert_eq!(
            request(&f.db, refresh.clone()).unwrap()["generation"],
            generation
        );
        assert_eq!(reader.request(&f.db, search.clone()).unwrap(), original);
    }
    // Prior schema-2 stores have engineering records but no footprint projection.
    db.execute_batch(
        "DROP TRIGGER project_native_footprint; DROP TABLE footprint_meta;
                      DROP TABLE footprint_projection_state",
    )
    .unwrap();
    // On a legacy V2 store, opening the first page must not decode any
    // engineering payload, including footprints that are off screen.
    let page_request = json!({"action":"search","store_id":f.store,"kind":"footprint",
        "query":"","offset":0,"limit":1,"expected_generation":generation});
    let mut browser = SearchReader::default();
    browser.request(&f.db, self::search(f.store)).unwrap();
    let conn = &browser.entry.as_ref().unwrap().conn;
    conn.execute_batch(
        "CREATE TEMP VIEW content AS SELECT digest,media_type,byte_length,
        json_extract('unreadable engineering payload','$') AS bytes FROM main.content",
    )
    .unwrap();
    assert!(
        conn.query_row::<String, _, _>("SELECT bytes FROM content LIMIT 1", [], |r| r.get(0))
            .is_err()
    );
    let opened = browser.request(&f.db, page_request).unwrap();
    assert_eq!(opened["total_matches"], 2);
    assert_eq!(opened["results"][0]["name"], "Header P1.27");
    assert_eq!(opened["next_offset"], 1);
    assert_eq!(reader.request(&f.db, search.clone()).unwrap(), original);
    request(&f.db, refresh).unwrap();
    assert_eq!(reader.request(&f.db, search).unwrap(), original);
}

#[test]
fn symbol_search_refreshes_cached_terms_after_an_intervening_other_kind() {
    let f = fixture();
    let pool = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../test-harness/testdata/library/native_authored_baseline_v1/pool");
    let load = |kind: &str| -> Value {
        let file = std::fs::read_dir(pool.join(kind))
            .unwrap()
            .next()
            .unwrap()
            .unwrap();
        serde_json::from_slice(&std::fs::read(file.path()).unwrap()).unwrap()
    };
    let create = |kind: &str, payload: &Value, generation: u64| {
        request(
            &f.db,
            json!({"action":"create","store_id":f.store,"request_id":Uuid::new_v4(),
            "expected_generation":generation,"kind":kind,"payload_json":payload.to_string(),
            "actor":"designer","purpose":"Author searchable component"}),
        )
        .unwrap()
    };
    let unit = create("unit", &load("units"), 1);
    let mut symbol = load("symbols");
    symbol["name"] = json!("Probe");
    symbol["keywords"] = json!("Präzision");
    symbol["fields"] = json!([
        {"key":"ki_keywords","value":"shadowed","position":{"x":0,"y":0},"visible":false},
        {"key":"ki_fp_filters","value":"Fixture_*","position":{"x":0,"y":0},"visible":false}
    ]);
    let authored = create("symbol", &symbol, unit["generation"].as_u64().unwrap());
    let query = |kind, text| {
        json!({"action":"search","store_id":f.store,
        "kind":kind,"query":text,"offset":0,"limit":32,"include_unavailable":false})
    };
    let old = query("symbol", "PRÄZISION probe");
    let mut reader = SearchReader::default();
    let first = reader.request(&f.db, old.clone()).unwrap();
    assert_eq!(first["results"][0]["asset"], authored["changed_assets"][0]);
    assert_eq!(reader.request(&f.db, old.clone()).unwrap(), first);
    symbol["keywords"] = json!("precision");
    let revised = request(
        &f.db,
        json!({"action":"revise","store_id":f.store,
        "base":authored["changed_assets"][0],"request_id":Uuid::new_v4(),
        "expected_generation":authored["generation"],"payload_json":symbol.to_string(),
        "actor":"designer","purpose":"Revise search terms"}),
    )
    .unwrap();
    reader.request(&f.db, query("footprint", "probe")).unwrap();
    assert_eq!(reader.request(&f.db, old).unwrap()["total_matches"], 0);
    let current = query("symbol", "precision probe");
    let result = reader.request(&f.db, current.clone()).unwrap();
    assert_eq!(result["results"][0]["asset"], revised["changed_assets"][0]);

    // An old-format store must return the same complete ranked page.
    let db = Connection::open(&f.db).unwrap();
    db.execute_batch("DROP TRIGGER project_native_symbol; DROP TABLE symbol_meta")
        .unwrap();
    assert_eq!(reader.request(&f.db, current).unwrap(), result);
    let legacy = reader
        .request(&f.db, query("symbol", "Fixture_* probe"))
        .unwrap();
    assert_eq!(legacy["results"], result["results"]);
    let shadowed = reader.request(&f.db, query("symbol", "shadowed")).unwrap();
    assert_eq!(shadowed["total_matches"], 0);
}
