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

struct Fixture {
    root: PathBuf,
    db: PathBuf,
    store: Uuid,
    asset: AssetRevisionRef,
    payload: Vec<u8>,
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn fixture() -> Fixture {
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
    request(&db,json!({"action":"initialize","request_id":Uuid::new_v4(),"store_id":store,"collection_id":Uuid::new_v4()})).unwrap();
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
    assert!(backup::backup(&conn, &bad, f.store).is_err());
    assert!(!bad.exists());
    let existing = f.root.join("sentinel.sqlite");
    std::fs::write(&existing, b"preserve me").unwrap();
    assert!(backup::backup(&conn, &existing, f.store).is_err());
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
