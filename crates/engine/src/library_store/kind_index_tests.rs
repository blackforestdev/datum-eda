//! Kind-scoped catalog listing answers through the asset_kind index (PM071).
//! Proves, on an authored schema2 store: (1) the real kind-listing query plan
//! flips from SCAN to SEARCH USING INDEX asset_kind, (2) an existing store with
//! the index dropped reacquires it through the explicit RefreshSearchMetadata
//! maintenance verb (the existing-store migration), and (3) the listing results
//! are byte-identical with and without the index.
use super::tests::{fixture, request};
use super::*;
use rusqlite::params;
use serde_json::json;

/// First authored baseline payload of a kind, from the shared test corpus.
fn baseline(kind: &str) -> Value {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../test-harness/testdata/library/native_authored_baseline_v1/pool")
        .join(kind);
    let file = std::fs::read_dir(root)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap()
}

fn generation_of(db: &Path, store: Uuid) -> u64 {
    request(db, json!({"action":"inspect","store_id":store})).unwrap()["generation"]
        .as_u64()
        .unwrap()
}

fn create(db: &Path, store: Uuid, kind: &str, payload: &Value) {
    let expected = generation_of(db, store);
    request(
        db,
        json!({"action":"create","request_id":Uuid::new_v4(),"store_id":store,
            "expected_generation":expected,"kind":kind,
            "payload_json":serde_json::to_string(payload).unwrap(),
            "actor":"kind-index-test","purpose":"seed","changed_at":null}),
    )
    .unwrap();
}

/// Author a store with two kinds present: three padstacks (the listed kind) and
/// one package (a non-matching kind, so `WHERE a.kind=?1` actually discriminates).
fn seed() -> super::tests::Fixture {
    let f = fixture();
    let package = baseline("packages");
    create(&f.db, f.store, "package", &package);
    let padstack = baseline("padstacks");
    for i in 0..3 {
        let mut p = padstack.clone();
        p["uuid"] = json!(Uuid::new_v4());
        p["name"] = json!(format!("kind index padstack {i}"));
        create(&f.db, f.store, "padstack", &p);
    }
    f
}

/// The kind-scoped catalog listing SQL, mirroring v2::search::all_kinds with a
/// literal kind (search.rs "start at asset kind" branch): it starts at `assets`
/// filtered by `kind`. Reuses the real VISIBLE_HEADS subquery so the plan's
/// join shape matches the engine's.
fn kind_listing_sql() -> String {
    let heads = super::retirement::VISIBLE_HEADS;
    format!(
        "SELECT s.asset_uuid,s.revision_digest,a.kind,s.name,s.description, \
         NULL AS source_key,NULL AS reason,('asset:'||s.asset_uuid) AS sort_key \
         FROM assets a CROSS JOIN {heads} h USING(asset_uuid) \
         JOIN search_documents s USING(asset_uuid,revision_digest) \
         WHERE a.kind=?1 AND (?2='' OR instr(lower(s.text),lower(?2))>0)"
    )
}

fn listing_plan(db: &Path, store: Uuid) -> String {
    let conn = open(db, store, false).unwrap();
    let sql = format!("EXPLAIN QUERY PLAN {}", kind_listing_sql());
    let mut stmt = conn.prepare(&sql).unwrap();
    let rows: Vec<String> = stmt
        .query_map(params!["padstack", ""], |r| r.get::<_, String>(3))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    rows.join("\n")
}

/// The `assets` access line in the plan (the step the index governs).
fn assets_step(plan: &str) -> String {
    plan.lines()
        .find(|line| line.contains(" a ") || line.ends_with(" a") || line.contains("assets"))
        .unwrap_or("")
        .to_owned()
}

#[test]
fn kind_listing_plan_uses_the_asset_kind_index_and_survives_a_dropped_index_via_refresh() {
    let f = seed();

    // A freshly authored schema2 store carries asset_kind (install_tables ensure):
    // the kind listing SEARCHes the index rather than scanning assets.
    let with_index = listing_plan(&f.db, f.store);
    assert!(
        assets_step(&with_index).contains("SEARCH") && with_index.contains("asset_kind"),
        "expected SEARCH USING INDEX asset_kind, got plan:\n{with_index}"
    );
    assert!(
        !assets_step(&with_index).contains("SCAN"),
        "assets must not be scanned when the index is present:\n{with_index}"
    );

    // Drop the index to reproduce a pre-index store: the listing falls back to a
    // full assets SCAN — i.e. the index is exactly what flips the plan.
    {
        let conn = open(&f.db, f.store, true).unwrap();
        conn.execute("DROP INDEX asset_kind", []).unwrap();
    }
    let without_index = listing_plan(&f.db, f.store);
    assert!(
        assets_step(&without_index).contains("SCAN"),
        "without the index the assets access must be a SCAN:\n{without_index}"
    );

    // Existing-store migration: the explicit RefreshSearchMetadata verb
    // reinstates the index with no engineering change.
    let expected = generation_of(&f.db, f.store);
    let refreshed = request(
        &f.db,
        json!({"action":"refresh_search_metadata","store_id":f.store,
            "expected_generation":expected}),
    )
    .unwrap();
    assert_eq!(refreshed["engineering_changed"], json!(false));
    let after_refresh = listing_plan(&f.db, f.store);
    assert!(
        assets_step(&after_refresh).contains("SEARCH") && after_refresh.contains("asset_kind"),
        "refresh must restore the asset_kind index plan:\n{after_refresh}"
    );
}

#[test]
fn kind_listing_results_are_identical_with_and_without_the_index() {
    let f = seed();

    let search = || {
        request(
            &f.db,
            json!({"action":"search","store_id":f.store,"query":"",
                "kind":"padstack","offset":0,"limit":100}),
        )
        .unwrap()
    };

    // With the index (present on a fresh store).
    let indexed = search();
    assert_eq!(
        indexed["results"].as_array().unwrap().len(),
        3,
        "the three authored padstacks must list"
    );

    // Without the index: same engine query, same deterministic ORDER BY.
    {
        let conn = open(&f.db, f.store, true).unwrap();
        conn.execute("DROP INDEX asset_kind", []).unwrap();
    }
    let scanned = search();

    assert_eq!(
        indexed["results"], scanned["results"],
        "kind-listing rows must be byte-identical regardless of the index"
    );
    assert_eq!(indexed["total_matches"], scanned["total_matches"]);
}
