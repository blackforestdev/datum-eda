//! Persistence/retry/history/identity controls; ordinary-family proof is separate.
use super::*;
use crate::{
    library_assets::{
        Actor, AssetKind, AssetProvenance, AssetRevision, ClosureLimits, LocalCounters, PROFILE,
        VerifiedAsset, encode_metadata, inspect_closure,
        manifest::{BlobEntry, LibraryDiscovery, LibraryReleaseManifest, ObjectEntry, ObjectKind},
    },
    substrate::library_asset_resolver::{LibraryAssetLimits, configure_server_policy},
};
use std::collections::BTreeMap;

pub(super) fn request(path: &Path, value: Value) -> Result<Value, EngineError> {
    request_with_source(path, value, crate::substrate::CommitSource::Test)
}

pub(super) struct Fixture {
    pub(super) root: PathBuf,
    pub(super) db: PathBuf,
    pub(super) store: Uuid,
    pub(super) asset: AssetRevisionRef,
    pub(super) payload: Vec<u8>,
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

pub(super) fn fixture() -> Fixture {
    fixture_schema(2)
}

pub(super) fn fixture_schema(version: u32) -> Fixture {
    configure_server_policy(LibraryAssetLimits {
        metadata_bytes: 1_000_000,
        blob_bytes: 1_000_000,
        files: 1000,
        depth: 100,
        total_bytes: 10_000_000,
    })
    .unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.datum/scratch/library-sql-core-proof/tests")
        .join(Uuid::new_v4().to_string());
    let candidate = root.join("candidate");
    std::fs::create_dir_all(candidate.join("objects/sha256")).unwrap();
    std::fs::create_dir_all(candidate.join("blobs/sha256")).unwrap();
    let payload=format!("{{ \"schema_version\":1,\"uuid\":\"{}\",\"name\":\"Precision native resistor pins\",\"manufacturer\":\"\",\"pins\":{{}},\"tags\":[\"resistor\"],\"unknown_vendor\":{{\"ordered\":[3,2,1]}} }}\n",Uuid::new_v4()).into_bytes();
    let provenance:AssetProvenance=serde_json::from_value(json!({"schema_version":1,"authors":[],"created_at":null,"change_actor":null,"changed_at":null,"change_summary":null,"origin_kind":"native","source_assets":[],"sources":[],"rights":{"license_expression":null,"attribution":[],"restrictions":[],"evidence":[]},"evidence":[]})).unwrap();
    let value: Value = serde_json::from_slice(&payload).unwrap();
    let revision = AssetRevision {
        schema_version: 1,
        asset_id: serde_json::from_value(value["uuid"].clone()).unwrap(),
        kind: AssetKind::Unit,
        payload_schema_version: 1,
        payload_ref: AssetDigest::blob(&payload),
        parents: vec![],
        dependencies: vec![],
        provenance_ref: provenance.fingerprint().unwrap(),
        extensions: None,
    };
    let asset = revision.reference().unwrap();
    let revision_bytes = encode_metadata(&revision).unwrap();
    let provenance_bytes = encode_metadata(&provenance).unwrap();
    let verified = VerifiedAsset::read(
        &asset,
        &revision_bytes,
        &provenance_bytes,
        &payload,
        1_000_000,
        LocalCounters::default(),
    )
    .unwrap();
    let assets = BTreeMap::from([(asset.clone(), verified)]);
    let closure = inspect_closure(
        std::slice::from_ref(&asset),
        &assets,
        ClosureLimits {
            max_nodes: 100,
            max_depth: 100,
        },
    )
    .unwrap();
    let collection = Uuid::new_v4();
    let manifest = LibraryReleaseManifest {
        schema_version: 1,
        collection_id: collection,
        release_id: Uuid::new_v4(),
        publisher: Actor {
            recorded_id: None,
            display_name: None,
            verification_evidence: vec![],
        },
        profile: PROFILE.into(),
        roots: vec![asset.clone()],
        closure_digest: closure.digest().clone(),
        objects: vec![
            ObjectEntry {
                digest: asset.revision_id.clone(),
                kind: ObjectKind::AssetRevision,
            },
            ObjectEntry {
                digest: revision.provenance_ref.clone(),
                kind: ObjectKind::Provenance,
            },
        ],
        blobs: vec![BlobEntry {
            digest: revision.payload_ref.clone(),
            byte_length: payload.len() as u64,
            media_type: "application/json".into(),
        }],
        publication_record_refs: vec![],
        extensions: None,
    };
    let mut manifest = manifest;
    manifest.objects.sort_by(|a, b| a.digest.cmp(&b.digest));
    for (digest, bytes) in [
        (asset.revision_id.clone(), revision_bytes),
        (revision.provenance_ref.clone(), provenance_bytes),
        (
            manifest.fingerprint().unwrap(),
            encode_metadata(&manifest).unwrap(),
        ),
    ] {
        std::fs::write(
            candidate.join(format!("objects/sha256/{}.json", digest.hex())),
            bytes,
        )
        .unwrap();
    }
    std::fs::write(
        candidate.join(format!("blobs/sha256/{}", revision.payload_ref.hex())),
        &payload,
    )
    .unwrap();
    let discovery = LibraryDiscovery {
        schema_version: 1,
        collection_id: collection,
        profile: PROFILE.into(),
        manifest_ref: manifest.fingerprint().unwrap(),
    };
    std::fs::write(
        candidate.join("library.json"),
        encode_metadata(&discovery).unwrap(),
    )
    .unwrap();
    let db = root.join("library.sqlite");
    let store = Uuid::new_v4();
    request(&db,json!({"action":"initialize","request_id":Uuid::new_v4(),"store_id":store,"collection_id":Uuid::new_v4(),"schema_version":version})).unwrap();
    request(&db,json!({"action":"import","request_id":Uuid::new_v4(),"store_id":store,"expected_generation":0,"candidate":candidate})).unwrap();
    Fixture {
        root,
        db,
        store,
        asset,
        payload,
    }
}

#[test]
fn selected_sql_reads_do_not_touch_unrelated_corrupt_or_oversize_payloads() {
    let f = fixture();
    let other = fixture();
    request(&f.db,json!({"action":"import","request_id":Uuid::new_v4(),"store_id":f.store,"expected_generation":1,"candidate":other.root.join("candidate")})).unwrap();
    let conn = open(&f.db, f.store, true).unwrap();
    conn.execute(
        "UPDATE content SET byte_length=1000001,bytes=zeroblob(1000001) WHERE digest=?1",
        [AssetDigest::blob(&other.payload).as_str()],
    )
    .unwrap();
    drop(conn);
    let first = request(
        &f.db,
        json!({"action":"get","store_id":f.store,"asset":f.asset}),
    )
    .unwrap();
    assert_eq!(
        first["payload_json"].as_str().unwrap().as_bytes(),
        f.payload
    );
    let resolved = request(
        &f.db,
        json!({"action":"resolve","store_id":f.store,"expected_generation":2,"roots":[f.asset]}),
    )
    .unwrap();
    assert_eq!(resolved["assets"].as_array().unwrap().len(), 1);
    assert_eq!(resolved["assets"][0]["asset"], json!(f.asset));
    assert!(
        request(
            &f.db,
            json!({"action":"get","store_id":f.store,"asset":other.asset})
        )
        .is_err()
    );
}

#[test]
fn owned_pin_occupancy_follows_current_heads_and_survives_schema_upgrade() {
    for version in [1, 2] {
        let f = fixture_schema(version);
        let pin = Uuid::new_v4();
        let mut payload: Value = serde_json::from_slice(&f.payload).unwrap();
        payload["pins"][pin.to_string()] = json!({"uuid":pin,"name":"1",
            "direction":"Passive","swap_group":0,"alternates":[]});
        let edited = request(
            &f.db,
            json!({"action":"revise",
            "request_id":Uuid::new_v4(),"store_id":f.store,"expected_generation":1,
            "base":f.asset,"payload_json":payload.to_string(),
            "actor":"designer","purpose":"Add logical pin"}),
        )
        .unwrap();
        if version == 1 {
            request(
                &f.db,
                json!({"action":"upgrade","request_id":Uuid::new_v4(),
                "store_id":f.store,"expected_generation":2}),
            )
            .unwrap();
        }
        let conn = open(&f.db, f.store, false).unwrap();
        assert!(v2::identity_occupied(&conn, f.asset.asset_id).unwrap());
        assert!(v2::identity_occupied(&conn, pin).unwrap());
        assert!(!v2::identity_occupied(&conn, Uuid::new_v4()).unwrap());
        drop(conn);
        request(
            &f.db,
            json!({"action":"undo","request_id":Uuid::new_v4(),
            "store_id":f.store,"expected_generation":2,
            "transaction_id":edited["transaction_id"]}),
        )
        .unwrap();
        let conn = open(&f.db, f.store, false).unwrap();
        assert!(!v2::identity_occupied(&conn, pin).unwrap());
    }
}

#[test]
fn history_keeps_recorded_change_metadata_without_reading_geometry_and_rejects_misbound_provenance()
{
    let f = fixture();
    let mut payload: Value = serde_json::from_slice(&f.payload).unwrap();
    payload["name"] = json!("Recorded successor");
    let result = request(
        &f.db,
        json!({"action":"revise","request_id":Uuid::new_v4(),
        "store_id":f.store,"expected_generation":1,"base":f.asset,
        "payload_json":payload.to_string(),"actor":"designer",
        "purpose":"Preserve recorded author intent"}),
    )
    .unwrap();
    let selected: AssetRevisionRef =
        serde_json::from_value(result["changed_assets"][0].clone()).unwrap();
    let conn = open(&f.db, f.store, true).unwrap();
    let digest: String = conn
        .query_row(
            "SELECT payload_digest FROM revisions WHERE revision_digest=?1",
            [selected.revision_id.as_str()],
            |r| r.get(0),
        )
        .unwrap();
    conn.execute(
        "UPDATE content SET bytes=zeroblob(2000000),byte_length=2000000 WHERE digest=?1",
        [digest],
    )
    .unwrap();
    let history = request(
        &f.db,
        json!({"action":"history","store_id":f.store,
        "asset_id":f.asset.asset_id,"offset":0,"limit":20}),
    )
    .unwrap();
    let entry = history["revisions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["revision_id"] == json!(selected.revision_id))
        .unwrap();
    assert_eq!(entry["purpose"], "Preserve recorded author intent");
    assert_eq!(entry["actor"], "designer");
    assert_eq!(entry["parents"], json!([f.asset]));
    assert!(
        request(
            &f.db,
            json!({"action":"get","store_id":f.store,"asset":selected})
        )
        .is_err()
    );
    // Both provenance records remain individually valid; substituting the old
    // one must still fail the selected revision's immutable metadata binding.
    let old_provenance: String = conn
        .query_row(
            "SELECT provenance_digest FROM revisions WHERE revision_digest=?1",
            [f.asset.revision_id.as_str()],
            |r| r.get(0),
        )
        .unwrap();
    conn.execute(
        "UPDATE revisions SET provenance_digest=?1 WHERE revision_digest=?2",
        rusqlite::params![old_provenance, selected.revision_id.as_str()],
    )
    .unwrap();
    assert!(
        request(
            &f.db,
            json!({"action":"history","store_id":f.store,
        "asset_id":f.asset.asset_id,"offset":0,"limit":20})
        )
        .is_err()
    );
}

#[test]
fn durable_cursor_supports_two_edits_two_undos_and_redos_after_reopen() {
    let f = fixture();
    let mut value: Value = serde_json::from_slice(&f.payload).unwrap();
    let mut base = f.asset.clone();
    let mut edits = Vec::new();
    for (generation, name) in [(1, "First correction"), (2, "Second correction")] {
        value["name"] = json!(name);
        let result=request(&f.db,json!({"action":"revise","request_id":Uuid::new_v4(),"store_id":f.store,"expected_generation":generation,"base":base,"payload_json":serde_json::to_string(&value).unwrap(),"actor":"designer","purpose":name})).unwrap();
        base = serde_json::from_value(result["changed_assets"][0].clone()).unwrap();
        edits.push(result["transaction_id"].clone());
    }
    for (generation, target, next) in [(3, &edits[1], Some(&edits[0])), (4, &edits[0], None)] {
        let result=request(&f.db,json!({"action":"undo","request_id":Uuid::new_v4(),"store_id":f.store,"expected_generation":generation,"transaction_id":target})).unwrap();
        assert_eq!(result["redo_transaction_id"], *target);
        if let Some(next) = next {
            assert_eq!(result["undo_transaction_id"], *next);
        }
    }
    let reopened = request(&f.db, json!({"action":"describe"})).unwrap();
    assert_eq!(reopened["redo_transaction_id"], edits[0]);
    assert_eq!(
        request(
            &f.db,
            json!({"action":"get","store_id":f.store,"asset":f.asset})
        )
        .unwrap()["payload_json"]
            .as_str()
            .unwrap()
            .as_bytes(),
        f.payload
    );
    for (generation, target) in [(5, &edits[0]), (6, &edits[1])] {
        request(&f.db,json!({"action":"redo","request_id":Uuid::new_v4(),"store_id":f.store,"expected_generation":generation,"transaction_id":target})).unwrap();
    }
    let reopened = request(&f.db, json!({"action":"describe"})).unwrap();
    assert_eq!(reopened["undo_transaction_id"], edits[1]);
    assert!(reopened["redo_transaction_id"].is_null());
    let value: Value = serde_json::from_str(
        request(
            &f.db,
            json!({"action":"get","store_id":f.store,"asset":base}),
        )
        .unwrap()["payload_json"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(value["name"], "Second correction");
}

#[test]
fn explicit_schema_upgrade_preserves_legacy_bytes_and_navigable_history() {
    let f = fixture_schema(1);
    let conn = open(&f.db, f.store, false).unwrap();
    let before: Vec<(String, Vec<u8>)> = conn
        .prepare("SELECT digest,bytes FROM content ORDER BY digest")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    drop(conn);
    assert_eq!(
        request(&f.db, json!({"action":"describe"})).unwrap()["schema_version"],
        1
    );
    request(&f.db,json!({"action":"upgrade","request_id":Uuid::new_v4(),"store_id":f.store,"expected_generation":1})).unwrap();
    let after = request(&f.db, json!({"action":"describe"})).unwrap();
    assert_eq!(after["schema_version"], 2);
    assert_eq!(after["generation"], 1);
    assert_eq!(after["store_id"], json!(f.store));
    let conn = open(&f.db, f.store, false).unwrap();
    let bytes: Vec<(String, Vec<u8>)> = conn
        .prepare("SELECT digest,bytes FROM content ORDER BY digest")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(before, bytes);
    drop(conn);
    request(&f.db,json!({"action":"undo","request_id":Uuid::new_v4(),"store_id":f.store,"expected_generation":1,"transaction_id":after["undo_transaction_id"]})).unwrap();
    assert_eq!(
        request(&f.db, json!({"action":"inspect","store_id":f.store})).unwrap()["active_assets"],
        0
    );
    assert_eq!(
        request(
            &f.db,
            json!({"action":"get","store_id":f.store,"asset":f.asset})
        )
        .unwrap()["payload_json"]
            .as_str()
            .unwrap()
            .as_bytes(),
        f.payload
    );
}

#[test]
fn importing_a_shared_dependency_preserves_its_existing_root_membership() {
    use crate::library_assets::{Dependency, RecordDomain};
    let f = fixture();
    let candidate = f.root.join("candidate");
    let discovery: LibraryDiscovery = crate::library_assets::decode_metadata(
        &std::fs::read(candidate.join("library.json")).unwrap(),
        1_000_000,
    )
    .unwrap();
    let mut manifest: LibraryReleaseManifest = crate::library_assets::decode_metadata(
        &std::fs::read(candidate.join(format!(
            "objects/sha256/{}.json",
            discovery.manifest_ref.hex()
        )))
        .unwrap(),
        1_000_000,
    )
    .unwrap();
    let unit_bytes =
        std::fs::read(candidate.join(format!("objects/sha256/{}.json", f.asset.revision_id.hex())))
            .unwrap();
    let unit: AssetRevision =
        crate::library_assets::decode_metadata(&unit_bytes, 1_000_000).unwrap();
    let id = Uuid::new_v4();
    let payload=format!("{}\n",serde_json::to_string(&json!({"schema_version":1,"uuid":id,"name":"Shared Unit Symbol","unit":f.asset.asset_id})).unwrap()).into_bytes();
    let revision = AssetRevision {
        schema_version: 1,
        asset_id: id,
        kind: AssetKind::Symbol,
        payload_schema_version: 1,
        payload_ref: AssetDigest::blob(&payload),
        parents: vec![],
        dependencies: vec![Dependency {
            role: "unit".into(),
            payload_path: vec!["unit".into()],
            target: f.asset.clone(),
        }],
        provenance_ref: unit.provenance_ref,
        extensions: None,
    };
    let symbol = revision.reference().unwrap();
    std::fs::write(
        candidate.join(format!("blobs/sha256/{}", revision.payload_ref.hex())),
        &payload,
    )
    .unwrap();
    std::fs::write(
        candidate.join(format!("objects/sha256/{}.json", symbol.revision_id.hex())),
        encode_metadata(&revision).unwrap(),
    )
    .unwrap();
    manifest.objects.push(ObjectEntry {
        digest: symbol.revision_id.clone(),
        kind: ObjectKind::AssetRevision,
    });
    manifest.objects.sort_by(|a, b| a.digest.cmp(&b.digest));
    manifest.blobs.push(BlobEntry {
        digest: revision.payload_ref,
        byte_length: payload.len() as u64,
        media_type: "application/json".into(),
    });
    manifest.blobs.sort_by(|a, b| a.digest.cmp(&b.digest));
    manifest.roots = vec![symbol.clone()];
    manifest.release_id = Uuid::new_v4();
    let mut closure = vec![f.asset.clone(), symbol.clone()];
    closure.sort();
    manifest.closure_digest =
        AssetDigest::record(RecordDomain::Closure, &encode_metadata(&closure).unwrap());
    let digest = manifest.fingerprint().unwrap();
    std::fs::write(
        candidate.join(format!("objects/sha256/{}.json", digest.hex())),
        encode_metadata(&manifest).unwrap(),
    )
    .unwrap();
    let discovery = LibraryDiscovery {
        manifest_ref: digest,
        ..discovery
    };
    std::fs::write(
        candidate.join("library.json"),
        encode_metadata(&discovery).unwrap(),
    )
    .unwrap();
    request(&f.db,json!({"action":"import","request_id":Uuid::new_v4(),"store_id":f.store,"expected_generation":1,"candidate":candidate})).unwrap();
    let inspected = request(&f.db, json!({"action":"inspect","store_id":f.store})).unwrap();
    let roots = inspected["roots"].as_array().unwrap();
    assert!(roots.contains(&json!(f.asset)));
    assert!(roots.contains(&json!(symbol)));
    assert_eq!(roots.len(), 2);
}

#[test]
fn persisted_revision_retry_undo_and_backup_keep_exact_content_offline() {
    let f = fixture();
    std::fs::remove_dir_all(f.root.join("candidate")).unwrap();
    let get = |asset: &AssetRevisionRef| {
        request(
            &f.db,
            json!({"action":"get","store_id":f.store,"asset":asset}),
        )
        .unwrap()
    };
    assert_eq!(
        get(&f.asset)["payload_json"].as_str().unwrap().as_bytes(),
        f.payload
    );
    let mut value: Value = serde_json::from_slice(&f.payload).unwrap();
    value["name"] = json!("Revised resistor pins");
    let revise = json!({"action":"revise","request_id":Uuid::new_v4(),"store_id":f.store,"expected_generation":1,"base":f.asset,"payload_json":serde_json::to_string(&value).unwrap(),"actor":"designer","purpose":"Correct name"});
    let committed = request(&f.db, revise.clone()).unwrap();
    assert_eq!(committed, request(&f.db, revise.clone()).unwrap());
    let search = request(
        &f.db,
        json!({"action":"search","store_id":f.store,"query":"Revised","offset":0,"limit":10}),
    )
    .unwrap();
    let newer: AssetRevisionRef =
        serde_json::from_value(search["results"][0]["asset"].clone()).unwrap();
    assert_ne!(f.asset, newer);
    let new_value: Value =
        serde_json::from_str(get(&newer)["payload_json"].as_str().unwrap()).unwrap();
    assert_eq!(new_value["unknown_vendor"], value["unknown_vendor"]);
    let undo=request(&f.db,json!({"action":"undo","request_id":Uuid::new_v4(),"store_id":f.store,"expected_generation":2,"transaction_id":committed["transaction_id"]})).unwrap();
    assert_eq!(undo["generation"], 3);
    assert_eq!(get(&newer)["asset"], json!(newer));
    let history = request(
        &f.db,
        json!({"action":"history","store_id":f.store,"asset_id":f.asset.asset_id}),
    )
    .unwrap();
    assert_eq!(history["revisions"].as_array().unwrap().len(), 2);
    request(&f.db,json!({"action":"redo","request_id":Uuid::new_v4(),"store_id":f.store,"expected_generation":3,"transaction_id":committed["transaction_id"]})).unwrap();
    let backup = f.root.join("backup.sqlite");
    request(
        &f.db,
        json!({"action":"backup","store_id":f.store,"destination":backup}),
    )
    .unwrap();
    std::fs::remove_file(&f.db).unwrap();
    let restored = request(
        &backup,
        json!({"action":"get","store_id":f.store,"asset":newer}),
    )
    .unwrap();
    assert_eq!(restored["payload_json"], get_payload(&new_value));
}

fn get_payload(value: &Value) -> Value {
    json!(format!(
        "{}\n",
        crate::ir::serialization::to_json_deterministic(value).unwrap()
    ))
}

#[test]
fn stale_identity_invalid_revision_and_corrupt_content_refuse_without_adoption() {
    let f = fixture();
    assert!(request(&f.db, json!({"action":"inspect","store_id":Uuid::new_v4()})).is_err());
    let before = request(&f.db, json!({"action":"inspect","store_id":f.store})).unwrap();
    let mut payload: Value = serde_json::from_slice(&f.payload).unwrap();
    payload["uuid"] = json!(Uuid::new_v4());
    let invalid = json!({"action":"revise","request_id":Uuid::new_v4(),"store_id":f.store,"expected_generation":1,"base":f.asset,"payload_json":serde_json::to_string(&payload).unwrap(),"actor":"designer","purpose":"invalid identity"});
    assert!(request(&f.db, invalid).is_err());
    assert_eq!(
        before,
        request(&f.db, json!({"action":"inspect","store_id":f.store})).unwrap()
    );
    assert!(
        request(
            &f.db,
            json!({"action":"search","store_id":f.store,"query":"","offset":1,"limit":10})
        )
        .is_err()
    );
    assert!(request(&f.db,json!({"action":"search","store_id":f.store,"query":"","offset":0,"limit":10,"expected_generation":0})).is_err());
    let conn = open(&f.db, f.store, true).unwrap();
    let digest = AssetDigest::blob(&f.payload);
    let altered = vec![b' '; f.payload.len()];
    conn.execute(
        "UPDATE content SET bytes=?1 WHERE digest=?2",
        rusqlite::params![altered, digest.as_str()],
    )
    .unwrap();
    drop(conn);
    assert!(
        request(
            &f.db,
            json!({"action":"get","store_id":f.store,"asset":f.asset})
        )
        .is_err()
    );
}

#[test]
fn idempotency_collision_and_legacy_index_cannot_become_native_store() {
    let f = fixture();
    let id = Uuid::new_v4();
    let mut value: Value = serde_json::from_slice(&f.payload).unwrap();
    value["name"] = json!("Changed once");
    let mut write = json!({"action":"revise","request_id":id,"store_id":f.store,"expected_generation":1,"base":f.asset,"payload_json":serde_json::to_string(&value).unwrap(),"actor":"designer","purpose":"First correction"});
    request(&f.db, write.clone()).unwrap();
    write["purpose"] = json!("Different request");
    assert!(request(&f.db, write).is_err());
    let legacy = f.root.join("old-index.sqlite");
    let conn = Connection::open(&legacy).unwrap();
    conn.execute("CREATE TABLE legacy(value TEXT)", []).unwrap();
    drop(conn);
    let before = std::fs::read(&legacy).unwrap();
    assert!(request(&legacy,json!({"action":"initialize","request_id":Uuid::new_v4(),"store_id":Uuid::new_v4(),"collection_id":Uuid::new_v4()})).is_err());
    assert_eq!(before, std::fs::read(&legacy).unwrap());
}

#[test]
fn initialize_retry_and_backup_refusal_preserve_published_store() {
    use std::os::unix::ffi::OsStringExt;
    let f = fixture();
    let db = f.root.join("retry.sqlite");
    let init = json!({"action":"initialize","request_id":Uuid::new_v4(),"store_id":Uuid::new_v4(),"collection_id":Uuid::new_v4()});
    let first = request(&db, init.clone()).unwrap();
    assert_eq!(first, request(&db, init.clone()).unwrap());
    let mut other = init;
    other["request_id"] = json!(Uuid::new_v4());
    assert!(request(&db, other).is_err());
    let bad = f.root.join(std::ffi::OsString::from_vec(vec![b'b', 0xff]));
    let conn = open(&f.db, f.store, false).unwrap();
    assert!(backup::backup(&conn, &bad, f.store, false).is_err());
    assert!(!bad.exists());
    let existing = f.root.join("sentinel.sqlite");
    std::fs::write(&existing, b"preserve me").unwrap();
    assert!(backup::backup(&conn, &existing, f.store, false).is_err());
    assert_eq!(std::fs::read(&existing).unwrap(), b"preserve me");
    assert!(!std::fs::read_dir(&f.root).unwrap().any(|e| {
        e.unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".datum-library-")
    }));
}

#[test]
fn incomplete_search_projection_refuses_instead_of_hiding_assets() {
    let f = fixture();
    let conn = open(&f.db, f.store, true).unwrap();
    conn.execute("DELETE FROM search_documents", []).unwrap();
    drop(conn);
    assert!(
        request(
            &f.db,
            json!({"action":"search","store_id":f.store,"query":"","offset":0,"limit":10})
        )
        .is_err()
    );
    let conn = open(&f.db, f.store, true).unwrap();
    conn.execute("DELETE FROM workspace_heads", []).unwrap();
    drop(conn);
    // Two empty derived tables must not disguise a nonempty SQL library.
    assert!(
        request(
            &f.db,
            json!({"action":"search","store_id":f.store,"query":"","offset":0,"limit":10})
        )
        .is_err()
    );
}

#[path = "acquisition_tests.rs"]
mod acquisition;
