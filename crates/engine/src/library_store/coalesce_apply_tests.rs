//! End-to-end proof of the Coalesce apply on a small authored store: identical
//! padstack content under different provenance UUIDs collapses to one survivor,
//! footprints retarget, duplicates retire, the survivor is de-embedded, the
//! board-pin alias is retained, and the single journal transaction undoes
//! cleanly (PM068 A1/A2/A3 in miniature).
use super::tests::{fixture, request};
use super::*;
use crate::substrate::padstack_content_address::content_identity;
use serde_json::json;

#[path = "shared_padstack_edit_tests.rs"]
mod shared_edit;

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

fn create(db: &Path, store: Uuid, kind: &str, payload: &Value) -> Value {
    let expected = generation_of(db, store);
    request(
        db,
        json!({"action":"create","request_id":Uuid::new_v4(),"store_id":store,
            "expected_generation":expected,"kind":kind,
            "payload_json":serde_json::to_string(payload).unwrap(),
            "actor":"coalesce-test","purpose":"seed","changed_at":null}),
    )
    .unwrap()
}

fn head_payload(db: &Path, store: Uuid, asset: Uuid) -> Option<Value> {
    let conn = open(db, store, false).unwrap();
    let head = v2::current(&conn, asset).unwrap()?;
    drop(conn);
    let got = request(db, json!({"action":"get","store_id":store,"asset":head})).unwrap();
    Some(serde_json::from_str(got["payload_json"].as_str().unwrap()).unwrap())
}

/// Author package + two identical-content padstacks (distinct UUIDs) + two
/// footprints that each reference one. Returns (store db, store id, p1, p2,
/// footprint ids, survivor id).
fn seed() -> (super::tests::Fixture, Uuid, Uuid, Vec<Uuid>) {
    seed_with_footprint(baseline("footprints"))
}

fn seed_with_footprint(footprint: Value) -> (super::tests::Fixture, Uuid, Uuid, Vec<Uuid>) {
    let f = fixture();
    let package = baseline("packages");
    let padstack = baseline("padstacks");

    create(&f.db, f.store, "package", &package);

    let p1: Uuid = padstack["uuid"].as_str().unwrap().parse().unwrap();
    let p2 = Uuid::new_v4();
    let mut padstack2 = padstack.clone();
    padstack2["uuid"] = json!(p2); // identity differs
    padstack2["name"] = json!("other footprint pad 2 (1)"); // name differs; CONTENT identical
    create(&f.db, f.store, "padstack", &padstack);
    create(&f.db, f.store, "padstack", &padstack2);

    let package_id = package["uuid"].clone();
    let f1: Uuid = footprint["uuid"].as_str().unwrap().parse().unwrap();
    let f2 = Uuid::new_v4();
    // Pin both footprints to the package and padstacks we actually created, so
    // the test does not depend on read_dir ordering across the baseline pool.
    let mut footprint1 = footprint.clone();
    footprint1["package"] = package_id.clone();
    for pad in footprint1["pads"].as_object_mut().unwrap().values_mut() {
        pad["padstack"] = json!(p1);
    }
    let mut footprint2 = footprint.clone();
    footprint2["uuid"] = json!(f2);
    footprint2["package"] = package_id;
    for pad in footprint2["pads"].as_object_mut().unwrap().values_mut() {
        pad["padstack"] = json!(p2);
    }
    create(&f.db, f.store, "footprint", &footprint1);
    create(&f.db, f.store, "footprint", &footprint2);

    let survivor = content_identity(&padstack).unwrap().1;
    // identical content under both identities maps to the same survivor
    assert_eq!(survivor, content_identity(&padstack2).unwrap().1);
    (f, survivor, p1, vec![f1, f2])
}

#[test]
fn coalesce_collapses_duplicates_retargets_footprints_and_undoes() {
    let (f, survivor, p1, footprints) = seed();
    {
        // Pre-coalesce: the provenance padstack is a live head.
        let conn = open(&f.db, f.store, false).unwrap();
        assert!(v2::current(&conn, p1).unwrap().is_some());
    }

    let before = generation_of(&f.db, f.store);
    let out = request(
        &f.db,
        json!({"action":"coalesce","request_id":Uuid::new_v4(),"store_id":f.store,
            "expected_generation":before,"actor":"coalesce-test","purpose":"collapse","changed_at":null}),
    )
    .unwrap();

    // A1: one survivor, both provenance padstacks retired.
    assert_eq!(out["coalesce"]["survivors"], json!(1));
    assert_eq!(out["coalesce"]["retired_padstacks"], json!(2));
    assert_eq!(out["coalesce"]["retained_aliases"], json!(0));
    let transaction = out["transaction_id"].as_str().unwrap().to_owned();

    {
        let conn = open(&f.db, f.store, false).unwrap();
        // old provenance padstacks are gone; the content survivor is a head.
        assert!(v2::current(&conn, p1).unwrap().is_none());
        assert!(v2::current(&conn, survivor).unwrap().is_some());
    }
    // A1: survivor carries no embedded parent-footprint name.
    let survivor_payload = head_payload(&f.db, f.store, survivor).unwrap();
    assert!(
        survivor_payload
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .is_empty(),
        "survivor must be de-embedded"
    );
    // A2: every footprint pad now resolves to the single survivor.
    for fp in &footprints {
        let payload = head_payload(&f.db, f.store, *fp).unwrap();
        for pad in payload["pads"].as_object().unwrap().values() {
            assert_eq!(pad["padstack"].as_str().unwrap(), survivor.to_string());
        }
    }

    // A3: the single journal transaction undoes cleanly — the provenance
    // padstacks return and the footprints point back at them.
    let after = generation_of(&f.db, f.store);
    request(
        &f.db,
        json!({"action":"undo","request_id":Uuid::new_v4(),"store_id":f.store,
            "expected_generation":after,"transaction_id":transaction}),
    )
    .unwrap();
    {
        let conn = open(&f.db, f.store, false).unwrap();
        assert!(
            v2::current(&conn, p1).unwrap().is_some(),
            "undo restores P1"
        );
        assert!(
            v2::current(&conn, survivor).unwrap().is_none(),
            "undo removes the survivor"
        );
    }
    // A3: the footprint edges repoint to their provenance padstack, not just the
    // padstack head returning — the before-head footprint revision is restored.
    let f1_payload = head_payload(&f.db, f.store, footprints[0]).unwrap();
    for pad in f1_payload["pads"].as_object().unwrap().values() {
        assert_eq!(
            pad["padstack"].as_str().unwrap(),
            p1.to_string(),
            "undo repoints the footprint to its provenance padstack"
        );
    }
}

#[test]
fn coalesce_retains_a_board_pinned_alias() {
    let (f, survivor, p1, _footprints) = seed();
    let before = generation_of(&f.db, f.store);
    let out = request(
        &f.db,
        json!({"action":"coalesce","request_id":Uuid::new_v4(),"store_id":f.store,
            "expected_generation":before,"actor":"coalesce-test","purpose":"collapse",
            "changed_at":null,"aliases":[p1]}),
    )
    .unwrap();
    // One padstack retired (P2); P1 retained as an alias; one survivor minted.
    assert_eq!(out["coalesce"]["survivors"], json!(1));
    assert_eq!(out["coalesce"]["retained_aliases"], json!(1));
    assert_eq!(out["coalesce"]["retired_padstacks"], json!(1));

    let conn = open(&f.db, f.store, false).unwrap();
    // The alias keeps its ORIGINAL identity and head (board pins still resolve).
    assert!(
        v2::current(&conn, p1).unwrap().is_some(),
        "alias P1 head retained"
    );
    assert!(v2::current(&conn, survivor).unwrap().is_some());
    // The alias payload is unchanged — it still carries its original name, so a
    // pinned owner_value_hash over that payload still revalidates.
    drop(conn);
    let alias_payload = head_payload(&f.db, f.store, p1).unwrap();
    assert!(
        !alias_payload
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .is_empty(),
        "alias keeps its original name"
    );
}

#[test]
fn pinned_survivor_keeps_named_head_and_coalesce_retry_returns_the_same_result() {
    let (f, survivor, _, footprints) = seed();
    let mut already_addressed = baseline("padstacks");
    already_addressed["uuid"] = json!(survivor);
    already_addressed["name"] = json!("pinned manufacturing pad");
    create(&f.db, f.store, "padstack", &already_addressed);
    let before = v2::current(&open(&f.db, f.store, false).unwrap(), survivor)
        .unwrap()
        .unwrap();
    let input = json!({"action":"coalesce","request_id":Uuid::new_v4(),"store_id":f.store,
        "expected_generation":generation_of(&f.db,f.store),"actor":"designer","purpose":"share geometry","aliases":[survivor]});
    let result = request(&f.db, input.clone()).unwrap();
    assert_eq!(
        result["coalesce"],
        json!({"survivors":1,"retired_padstacks":2,"retained_aliases":1})
    );
    assert_eq!(result["coalesce_aliases"], json!([before]));
    assert_eq!(request(&f.db, input).unwrap(), result);
    assert_eq!(
        v2::current(&open(&f.db, f.store, false).unwrap(), survivor).unwrap(),
        Some(before)
    );
    assert_eq!(
        head_payload(&f.db, f.store, survivor).unwrap()["name"],
        "pinned manufacturing pad"
    );
    for id in footprints {
        let payload = head_payload(&f.db, f.store, id).unwrap();
        assert!(
            payload["pads"]
                .as_object()
                .unwrap()
                .values()
                .all(|p| p["padstack"] == json!(survivor))
        );
    }
}

#[test]
fn coalesce_refuses_distinct_raw_numbers_with_the_same_value_projection() {
    let (f, _, _, _) = seed();
    for token in ["0.1", "0.10000000000000001"] {
        let mut pad = baseline("padstacks");
        pad["uuid"] = json!(Uuid::new_v4());
        pad["vendor_fraction"] = json!("raw_number");
        let payload = serde_json::to_string(&pad)
            .unwrap()
            .replace("\"raw_number\"", token);
        request(&f.db,json!({"action":"create","request_id":Uuid::new_v4(),"store_id":f.store,
            "expected_generation":generation_of(&f.db,f.store),"kind":"padstack","payload_json":payload,
            "actor":"designer","purpose":"preserve process fraction"})).unwrap();
    }
    let before = generation_of(&f.db, f.store);
    for action in ["coalesce_plan", "coalesce"] {
        let input = if action == "coalesce" {
            json!({"action":action,"request_id":Uuid::new_v4(),"store_id":f.store,"expected_generation":before,"actor":"designer","purpose":"share geometry"})
        } else {
            json!({"action":action,"store_id":f.store})
        };
        let err = request(&f.db, input).unwrap_err();
        assert!(
            err.to_string().contains("loses exact authored values"),
            "{err}"
        );
        assert_eq!(generation_of(&f.db, f.store), before);
    }
}

#[test]
fn unknown_or_non_padstack_alias_refuses_without_journal_or_head_change() {
    let (f, _, known, footprints) = seed();
    let before = generation_of(&f.db, f.store);
    let state = |conn: &Connection| {
        conn.query_row("SELECT s.heads_digest,s.roots_digest,(SELECT count(*) FROM workspace_transactions),(SELECT count(*) FROM records),(SELECT count(*) FROM content) FROM head_state s",[],
        |r| Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,i64>(2)?,r.get::<_,i64>(3)?,r.get::<_,i64>(4)?))).unwrap()
    };
    let original = state(&open(&f.db, f.store, false).unwrap());
    for invalid in [Uuid::new_v4(), footprints[0]] {
        let err=request(&f.db,json!({"action":"coalesce","request_id":Uuid::new_v4(),"store_id":f.store,
            "expected_generation":before,"actor":"designer","purpose":"share geometry","aliases":[known,invalid]})).unwrap_err();
        assert!(
            err.to_string().contains("must be an active padstack head"),
            "{err}"
        );
        assert_eq!(generation_of(&f.db, f.store), before);
        assert_eq!(state(&open(&f.db, f.store, false).unwrap()), original);
    }
}

#[test]
fn preview_classes_match_apply_after_another_head_joins_a_process_class() {
    let (f, common, alias, _) = seed();
    let mut process = baseline("padstacks");
    process["uuid"] = json!(Uuid::new_v4());
    process["mask_policy"]["expansion_nm"] = json!(60000);
    let distinct = content_identity(&process).unwrap().1;
    assert_ne!(common, distinct);
    create(&f.db, f.store, "padstack", &process);

    let plan = request(&f.db, json!({"action":"coalesce_plan","store_id":f.store})).unwrap();
    assert_eq!(plan["head_padstacks"], 3);
    assert_eq!(plan["largest_classes"][0]["survivor_uuid"], json!(common));
    assert_eq!(plan["largest_classes"][1]["survivor_uuid"], json!(distinct));

    // This head was absent from the independent preview. The write transaction
    // must classify it from its own current input and retire it on this pass.
    let late = Uuid::new_v4();
    process["uuid"] = json!(late);
    create(&f.db, f.store, "padstack", &process);
    let alias_before = head_payload(&f.db, f.store, alias);
    let result = request(
        &f.db,
        json!({"action":"coalesce","request_id":Uuid::new_v4(),
        "store_id":f.store,"expected_generation":generation_of(&f.db,f.store),
        "actor":"designer","purpose":"share geometry","aliases":[alias]}),
    )
    .unwrap();
    assert_eq!(
        result["coalesce"],
        json!({"survivors":2,"retired_padstacks":3,"retained_aliases":1})
    );
    assert_eq!(head_payload(&f.db, f.store, alias), alias_before);
    assert!(head_payload(&f.db, f.store, late).is_none());
    for survivor in [common, distinct] {
        let payload = head_payload(&f.db, f.store, survivor).unwrap();
        assert_eq!(content_identity(&payload).unwrap().1, survivor);
    }
}
