//! Cross-batch regression controls for the PM071 streamed-resolution fixes:
//! operation-wide admission accounting and prospective (proposed-head) contextual
//! owner selection must hold across validate_streaming's bounded batches, not
//! restart or fall back per batch.
use super::*;

#[path = "streaming_slot_tests.rs"]
mod slots;

fn make_unit(f: &Fixture, index: usize) -> AssetRevisionRef {
    // Independent single-asset Unit (empty closure): one distinct validation root.
    let pins = json!({
        Uuid::new_v4().to_string(): {"name": format!("P{index}"), "electrical_type": "Output"}
    });
    let uid = Uuid::new_v4();
    commit_form(
        f,
        &definition(
            "units",
            uid,
            json!({"name": format!("admission-unit-{index}"), "pins": pins}),
        ),
        None,
    );
    current(f, uid)
}

fn limits() -> crate::substrate::library_asset_resolver::LibraryAssetLimits {
    crate::substrate::library_asset_resolver::LibraryAssetLimits {
        metadata_bytes: 1_000_000,
        blob_bytes: 1_000_000,
        files: 1000,
        depth: 100,
        total_bytes: 10_000_000,
    }
}

#[test]
fn operation_wide_admission_rejects_more_distinct_roots_than_files_across_batches() {
    // 25 independent valid roots, files = 20. validate_streaming chunks into
    // 16-root batches: batch 1 (16) and batch 2 (9) each fit the limit alone, so
    // per-batch admission (the cross-batch defect) would accept. The shared
    // StreamAccount counts distinct assets operation-wide and must reject.
    let f = fixture();
    let roots: Vec<AssetRevisionRef> = (0..25).map(|index| make_unit(&f, index)).collect();
    let conn = open(&f.db, f.store, false).unwrap();
    let narrow = crate::substrate::library_asset_resolver::LibraryAssetLimits {
        files: 20,
        ..limits()
    };
    let error = super::closure::validate_streaming(
        &conn,
        &roots,
        &std::collections::BTreeMap::new(),
        narrow,
    )
    .expect_err("operation-wide admission must reject 25 distinct roots over files=20");
    assert!(
        error.to_string().contains("exceeds host policy")
            || error.to_string().contains("bounded explicit roots"),
        "unexpected error: {error}"
    );
    super::closure::validate_streaming(&conn, &roots, &std::collections::BTreeMap::new(), limits())
        .expect("25 distinct roots are admitted under files=1000");
}

// Adversarial construction (PM-approved): a Part revision whose Package has no
// terminals invalidates its non-default Map, but standalone commit refuses it (the
// Map gate), so it is staged RAW past that gate — exactly the historical /
// mid-operation state undo staging and bulk validation must still handle.
fn stage_part_pointing_at(
    f: &Fixture,
    base: &AssetRevisionRef,
    package_id: Uuid,
) -> AssetRevisionRef {
    use crate::library_assets::{
        AssetDigest, AssetKind, AssetRevision, Dependency, decode_metadata, encode_metadata,
        payload_reference_slots,
    };
    let conn = open(&f.db, f.store, true).unwrap();
    let mut used = 0usize;
    let rev_bytes = crate::library_store::reader::read(
        &conn,
        "records",
        base.revision_id.as_str(),
        1_000_000,
        &mut used,
        10_000_000,
    )
    .unwrap();
    let base_rev: AssetRevision = decode_metadata(&rev_bytes, 1_000_000).unwrap();
    let mut used2 = 0usize;
    let payload_bytes = crate::library_store::reader::read(
        &conn,
        "content",
        base_rev.payload_ref.as_str(),
        1_000_000,
        &mut used2,
        10_000_000,
    )
    .unwrap();
    let mut payload: Value = serde_json::from_slice(&payload_bytes).unwrap();
    payload["package"] = json!(package_id.to_string());
    let new_payload = serde_json::to_vec(&payload).unwrap();
    let payload_ref = AssetDigest::blob(&new_payload);
    let dependencies: Vec<Dependency> = payload_reference_slots(AssetKind::Part, &payload)
        .unwrap()
        .into_iter()
        .map(|slot| Dependency {
            role: slot.path.last().unwrap().clone(),
            payload_path: slot.path,
            target: v2::current(&conn, slot.target_id).unwrap().unwrap(),
        })
        .collect();
    let revision = AssetRevision {
        schema_version: base_rev.schema_version,
        asset_id: base_rev.asset_id,
        kind: AssetKind::Part,
        payload_schema_version: base_rev.payload_schema_version,
        payload_ref: payload_ref.clone(),
        parents: vec![base.clone()],
        dependencies,
        provenance_ref: base_rev.provenance_ref.clone(),
        extensions: None,
    };
    let revision_bytes = encode_metadata(&revision).unwrap();
    let new_ref = revision.reference().unwrap();
    crate::library_store::writer::retain_content(
        &conn,
        payload_ref.as_str(),
        "application/octet-stream",
        &new_payload,
    )
    .unwrap();
    crate::library_store::writer::retain_record(
        &conn,
        new_ref.revision_id.as_str(),
        "asset_revision",
        &revision_bytes,
    )
    .unwrap();
    let verified = super::closure::exact(&conn, &new_ref, limits(), &mut 0).unwrap();
    crate::library_store::writer::projection::retain(
        &conn,
        &BTreeMap::from([(new_ref.clone(), verified.asset)]),
    )
    .unwrap();
    new_ref
}

// Full native graph + a non-default Map M owned by Part P, and an empty-terminal
// Package invalid for M. Returns (f, part_id, M ref, bad package id).
fn graph_fixture() -> (Fixture, Uuid, AssetRevisionRef, Uuid) {
    let f = fixture();
    let (raw, requests) = native_forms();
    let id = |kind: &str| serde_json::from_value::<Uuid>(raw[kind]["uuid"].clone()).unwrap();
    for form in &requests {
        commit_form(&f, form, None);
    }
    commit_form(
        &f,
        &definition(
            "pin_pad_maps",
            id("pin_pad_maps"),
            json!({"part":id("parts"),"footprint":id("footprints"),
                "mappings":raw["pin_pad_maps"]["mappings"],"assign_default":false}),
        ),
        None,
    );
    let map_ref = current(&f, id("pin_pad_maps"));
    let mut bad_pkg = requests
        .iter()
        .find(|form| form.kind == "packages")
        .unwrap()
        .clone();
    bad_pkg.object_id = Uuid::new_v4();
    bad_pkg.fields.insert(
        "name".into(),
        json!("Empty-terminal package invalid for the map"),
    );
    bad_pkg.fields.insert("terminals".into(), json!({}));
    commit_form(&f, &bad_pkg, None);
    (f, id("parts"), map_ref, bad_pkg.object_id)
}

#[test]
fn cross_batch_owner_selection_refuses_map_against_proposed_invalid_part() {
    // False-accept guard: Map M (batch 0) and its proposed invalid Part (batch 1).
    // With the proposed-head map M's batch selects the proposed Part and REFUSES;
    // the pre-fix per-batch fallback to the installed valid Part would accept.
    let (f, part_id, map_ref, bad_pkg) = graph_fixture();
    let good_part = current(&f, part_id);
    let bad_part = stage_part_pointing_at(&f, &good_part, bad_pkg);
    let fillers: Vec<AssetRevisionRef> = (0..16).map(|i| make_unit(&f, 100 + i)).collect();
    let fillers2: Vec<AssetRevisionRef> = (0..16).map(|i| make_unit(&f, 200 + i)).collect();
    let conn = open(&f.db, f.store, false).unwrap();

    let mut roots = vec![map_ref.clone()];
    roots.extend(fillers);
    roots.push(bad_part.clone());
    let proposed = std::collections::BTreeMap::from([(part_id, bad_part)]);
    let error = super::closure::validate_streaming(&conn, &roots, &proposed, limits())
        .expect_err("proposed invalid Part must make the Map's batch refuse");
    let lower = error.to_string().to_lowercase();
    assert!(
        lower.contains("invalid") || lower.contains("graph"),
        "{error}"
    );

    let mut ok_roots = vec![map_ref];
    ok_roots.extend(fillers2);
    super::closure::validate_streaming(
        &conn,
        &ok_roots,
        &std::collections::BTreeMap::new(),
        limits(),
    )
    .expect("installed valid Part validates the Map");
}

#[test]
fn cross_batch_owner_selection_accepts_map_against_proposed_valid_part() {
    // False-refusal guard: installed Part is the invalid one (adversarial head
    // reachable by undo), proposed Part is valid. With the proposed-head map M's
    // batch selects the proposed valid Part and ACCEPTS; the pre-fix fallback to
    // the installed invalid Part would refuse.
    let (f, part_id, map_ref, bad_pkg) = graph_fixture();
    let good_part = current(&f, part_id);
    let bad_part = stage_part_pointing_at(&f, &good_part, bad_pkg);
    let fillers: Vec<AssetRevisionRef> = (0..16).map(|i| make_unit(&f, 300 + i)).collect();
    let conn = open(&f.db, f.store, true).unwrap();
    conn.execute(
        "UPDATE workspace_heads SET revision_digest=?1 WHERE asset_uuid=?2",
        rusqlite::params![bad_part.revision_id.as_str(), part_id.to_string()],
    )
    .unwrap();

    let mut control = vec![map_ref.clone()];
    control.extend(fillers.clone());
    super::closure::validate_streaming(
        &conn,
        &control,
        &std::collections::BTreeMap::new(),
        limits(),
    )
    .expect_err("installed invalid Part must make the Map refuse");

    let mut roots = vec![map_ref];
    roots.extend(fillers);
    roots.push(good_part.clone());
    let proposed = std::collections::BTreeMap::from([(part_id, good_part)]);
    super::closure::validate_streaming(&conn, &roots, &proposed, limits())
        .expect("proposed valid Part validates the Map across batches");
}

#[test]
fn coalesce_undo_matches_joint_byte_boundary_and_preserves_history_on_refusal() {
    use crate::library_store::tests::request;

    let f = fixture();
    let mut conn = open(&f.db, f.store, true).unwrap();
    let package = baseline("packages");
    let padstack = baseline("padstacks");
    let mut footprint = baseline("footprints");
    footprint["package"] = package["uuid"].clone();
    for pad in footprint["pads"].as_object_mut().unwrap().values_mut() {
        pad["padstack"] = padstack["uuid"].clone();
    }
    let create = |kind: &str, payload: &Value| {
        request(
            &f.db,
            json!({"action":"create", "store_id":f.store, "request_id":Uuid::new_v4(),
                "expected_generation":generation(&conn).unwrap(), "kind":kind,
                "payload_json":serde_json::to_string_pretty(payload).unwrap(),
                "actor":"designer", "purpose":"Author library for coalesce"}),
        )
        .unwrap();
        current(&f, serde_json::from_value(payload["uuid"].clone()).unwrap())
    };
    let package_ref = create("package", &package);
    let mut originals = vec![create("padstack", &padstack)];
    for _ in 0..17 {
        footprint["uuid"] = json!(Uuid::new_v4());
        originals.push(create("footprint", &footprint));
    }
    originals.sort();
    let joined = super::closure::resolve(&conn, &originals, limits()).unwrap();
    assert!(joined.assets.contains_key(&package_ref));
    assert!(!originals.contains(&package_ref));
    let sample = originals.first().unwrap().clone();
    let original_raw = joined.blobs[&joined.assets[&sample].revision().payload_ref].clone();

    // These authored revisions have no reviews or retained external evidence.
    // The catalog, exact reads and the real encoded manifest determine the limit.
    let mut total = 0;
    for reference in joined.assets.keys() {
        super::closure::exact(&conn, reference, limits(), &mut total).unwrap();
    }
    let catalog: String = conn
        .query_row("SELECT catalog FROM store_metadata", [], |r| r.get(0))
        .unwrap();
    total += catalog.len() + joined.manifest_bytes.len();
    drop(joined);
    let admitted = LibraryAssetLimits {
        total_bytes: total,
        ..limits()
    };
    let refused = LibraryAssetLimits {
        total_bytes: total - 1,
        ..limits()
    };
    assert!(super::closure::resolve(&conn, &originals, admitted).is_ok());
    assert!(super::closure::resolve(&conn, &originals, refused).is_err());

    let coalesced = request(
        &f.db,
        json!({"action":"coalesce","store_id":f.store,
        "request_id":Uuid::new_v4(),"expected_generation":generation(&conn).unwrap(),
        "actor":"designer","purpose":"Share footprint padstacks"}),
    )
    .unwrap();
    let transaction = &coalesced["transaction_id"];
    let after: Vec<AssetRevisionRef> =
        serde_json::from_value(coalesced["changed_assets"].clone()).unwrap();
    let before_undo = response(&conn).unwrap();
    let journal_len = |conn: &Connection| -> u64 {
        conn.query_row("SELECT count(*) FROM workspace_transactions", [], |r| {
            r.get(0)
        })
        .unwrap()
    };
    let count = journal_len(&conn);
    let mut undo = json!({"action":"undo","request_id":Uuid::new_v4(),"store_id":f.store,
        "expected_generation":coalesced["generation"],"transaction_id":transaction});
    let parsed: Request = serde_json::from_value(undo.clone()).unwrap();
    let retry: Request = serde_json::from_value(undo.clone()).unwrap();
    undo["commit_source"] = json!(crate::substrate::CommitSource::Test);
    let error = v2::request(&mut conn, parsed, &undo, refused).unwrap_err();
    assert!(error.to_string().contains("policy"), "{error}");
    assert_eq!(before_undo, response(&conn).unwrap());
    assert_eq!(journal_len(&conn), count);
    for reference in &after {
        assert_eq!(current(&f, reference.asset_id), *reference);
    }

    let undone = v2::request(&mut conn, retry, &undo, admitted).unwrap();
    assert_eq!(undone["redo_transaction_id"], *transaction);
    for reference in &originals {
        assert_eq!(current(&f, reference.asset_id), *reference);
    }
    let got = request(
        &f.db,
        json!({"action":"get","store_id":f.store,"asset":sample}),
    )
    .unwrap();
    assert_eq!(
        got["payload_json"].as_str().unwrap().as_bytes(),
        original_raw
    );
    let redone = request(&f.db, json!({"action":"redo","request_id":Uuid::new_v4(),
        "store_id":f.store,"expected_generation":undone["generation"],"transaction_id":transaction})).unwrap();
    assert_eq!(redone["undo_transaction_id"], *transaction);
    assert_eq!(journal_len(&conn), count + 2);
    for reference in &after {
        assert_eq!(current(&f, reference.asset_id), *reference);
    }
}

#[test]
fn completed_unit_revisit_and_last_review_follow_joint_admission() {
    use crate::library_assets::review::AssetReview;
    let f = fixture();
    let (_, forms) = native_forms();
    for form in &forms[..2] {
        commit_form(&f, form, None);
    }
    let unit = current(&f, forms[0].object_id);
    let symbol = current(&f, forms[1].object_id);
    let mut roots = vec![unit];
    roots.extend((0..15).map(|i| make_unit(&f, i)));
    roots.push(symbol.clone());
    let conn = open(&f.db, f.store, true).unwrap();
    let parity = |roots: &[AssetRevisionRef], bounds, accepts| {
        assert_eq!(
            super::closure::resolve(&conn, roots, bounds).is_ok(),
            accepts
        );
        assert_eq!(
            super::closure::validate_streaming(&conn, roots, &BTreeMap::new(), bounds).is_ok(),
            accepts
        );
    };
    let shallow = LibraryAssetLimits {
        depth: 1,
        ..limits()
    };
    parity(&roots, shallow, true);
    roots.reverse();
    parity(&roots, shallow, false);
    roots.reverse();

    let joint = super::closure::resolve(&conn, &roots, limits()).unwrap();
    let files = joint.objects.len();
    let review: AssetReview = serde_json::from_value(json!({
        "schema_version":1,"review_id":Uuid::new_v4(),"subject":symbol,
        "closure_digest":joint.manifest.closure_digest,
        "reviewer":{"recorded_id":null,"display_name":"Reviewer","verification_evidence":[]},
        "evidence":[],"rule_profile_refs":[],"result":"needs_review",
        "recorded_at":null,"supersedes":[],"disposition_refs":[]
    }))
    .unwrap();
    let digest = review.fingerprint().unwrap();
    crate::library_store::writer::retain_record(
        &conn,
        digest.as_str(),
        "review",
        &encode_metadata(&review).unwrap(),
    )
    .unwrap();
    conn.execute(
        "INSERT INTO review_subjects VALUES(?1,?2,?3)",
        rusqlite::params![
            digest.as_str(),
            symbol.asset_id.to_string(),
            symbol.revision_id.as_str()
        ],
    )
    .unwrap();
    parity(&roots, LibraryAssetLimits { files, ..limits() }, false);
    parity(
        &roots,
        LibraryAssetLimits {
            files: files + 1,
            ..limits()
        },
        true,
    );
}

#[test]
fn map_owner_already_reached_as_dependency_does_not_enlarge_manifest() {
    use crate::library_store::tests::request;
    let (f, owner, map, _) = graph_fixture();
    let conn = open(&f.db, f.store, false).unwrap();
    let owner = current(&f, owner);
    let mut derived = super::closure::exact(&conn, &owner, limits(), &mut 0)
        .unwrap()
        .asset
        .payload()
        .value()
        .clone();
    let id = Uuid::new_v4();
    derived["uuid"] = json!(id);
    derived["base"] = json!(owner.asset_id);
    request(
        &f.db,
        json!({"action":"create","store_id":f.store,"request_id":Uuid::new_v4(),
        "expected_generation":generation(&conn).unwrap(),"kind":"part",
        "payload_json":serde_json::to_string(&derived).unwrap(),"actor":"designer",
        "purpose":"Create derived part"}),
    )
    .unwrap();
    let mut roots = vec![map];
    roots.extend((0..15).map(|i| make_unit(&f, i)));
    roots.push(current(&f, id));
    let joint = super::closure::resolve(&conn, &roots, limits()).unwrap();
    assert!(joint.assets.contains_key(&owner));
    assert!(!joint.manifest.roots.contains(&owner));
    let bounds = LibraryAssetLimits {
        metadata_bytes: joint.manifest_bytes.len(),
        ..limits()
    };
    super::closure::resolve(&conn, &roots, bounds).unwrap();
    super::closure::validate_streaming(&conn, &roots, &BTreeMap::new(), bounds).unwrap();
}
