//! Candidate acquisition reconciles exact roots without adopting definitions.
use super::*;
use crate::api::native_write::{
    WriteProvenance, commit_prepared,
    genesis::{GenesisSpec, bootstrap_native_project},
    library, library_assets, library_store as acquisition,
    registry::NativeWriteContext,
};
use crate::substrate::{CommitSource, ProjectResolver, library_asset_resolver as resolver};

fn provenance() -> WriteProvenance {
    WriteProvenance::new(
        "acquisition-test",
        CommitSource::Test,
        "Acquire exact candidate",
    )
}
fn current(f: &Fixture, id: Uuid) -> AssetRevisionRef {
    v2::current(&open(&f.db, f.store, false).unwrap(), id)
        .unwrap()
        .unwrap()
}
fn create(f: &Fixture, kind: &str, payload: Value) -> AssetRevisionRef {
    let conn = open(&f.db, f.store, false).unwrap();
    let expected = generation(&conn).unwrap();
    drop(conn);
    request(&f.db, json!({"action":"create","request_id":Uuid::new_v4(),
        "store_id":f.store,"expected_generation":expected,"kind":kind,
        "payload_json":payload.to_string(),"actor":"acquisition-test","purpose":"Native definition"})).unwrap();
    current(f, serde_json::from_value(payload["uuid"].clone()).unwrap())
}
fn prepare(
    f: &Fixture,
    context: &NativeWriteContext<'_>,
    roots: &[AssetRevisionRef],
) -> Result<crate::api::native_write::PreparedWrite, EngineError> {
    let conn = open(&f.db, f.store, false).unwrap();
    let expected = generation(&conn).unwrap();
    drop(conn);
    let state =
        resolver::read_state(context.project_root, resolver::server_policy().unwrap()).unwrap();
    let catalog: LibraryDiscovery = serde_json::from_slice(&state.catalog).unwrap();
    acquisition::prepare_acquisition(
        context,
        provenance(),
        json!({
            "store_path":f.db,"store_id":f.store,"expected_generation":expected,
            "expected_catalog":catalog.manifest_ref,"roots":roots,
        }),
    )
}

#[test]
fn acquisition_replaces_conflicting_candidate_basis_but_preserves_active_and_history() {
    let f = fixture();
    let first = create(
        &f,
        "symbol",
        library::pool_symbol_payload(Uuid::new_v4(), f.asset.asset_id, "First"),
    );
    let second = create(
        &f,
        "symbol",
        library::pool_symbol_payload(Uuid::new_v4(), f.asset.asset_id, "Second"),
    );
    let mut unrelated: Value = serde_json::from_slice(&f.payload).unwrap();
    unrelated["uuid"] = json!(Uuid::new_v4());
    unrelated["name"] = json!("Unrelated Unit");
    let unrelated = create(&f, "unit", unrelated);
    let root = f.root.join("native-acquisition");
    bootstrap_native_project(
        &root,
        GenesisSpec {
            project_name: "Exact candidate acquisition".into(),
            existing_ids: None,
        },
    )
    .unwrap();
    let mut model = ProjectResolver::new(&root).resolve().unwrap();
    let limits = resolver::server_policy().unwrap();
    let prepared = library_assets::prepare_profile_adoption(
        &NativeWriteContext {
            model: &model,
            project_root: &root,
        },
        provenance(),
        limits,
    )
    .unwrap();
    commit_prepared(&mut model, &root, prepared).unwrap();
    let prepared = prepare(
        &f,
        &NativeWriteContext {
            model: &model,
            project_root: &root,
        },
        &[
            f.asset.clone(),
            first.clone(),
            second.clone(),
            unrelated.clone(),
        ],
    )
    .unwrap();
    commit_prepared(&mut model, &root, prepared).unwrap();
    let state = resolver::read_state(&root, limits).unwrap();
    let catalog: LibraryDiscovery = serde_json::from_slice(&state.catalog).unwrap();
    let adoption = library_assets::prepare_library_change(&NativeWriteContext { model: &model, project_root: &root }, provenance(), json!({
        "action":"adopt","request":{"expected_catalog":catalog.manifest_ref,"roots":[first,second],"physical_geometry":null}
    })).unwrap();
    commit_prepared(&mut model, &root, adoption.prepared).unwrap();
    let before = resolver::read_state(&root, limits).unwrap();
    let old = resolver::resolve_state(&root, &before, &BTreeMap::new(), limits).unwrap();
    let pool = root.join(format!("pool/units/{}.json", f.asset.asset_id));
    let active_payload = std::fs::read(&pool).unwrap();
    let retained = old
        .manifest()
        .objects
        .iter()
        .map(|entry| {
            let path = root.join(format!(
                "library/objects/sha256/{}.json",
                entry.digest.hex()
            ));
            let bytes = std::fs::read(&path).unwrap();
            (path, bytes)
        })
        .chain(old.manifest().blobs.iter().map(|entry| {
            let path = root.join(format!("library/blobs/sha256/{}", entry.digest.hex()));
            let bytes = std::fs::read(&path).unwrap();
            (path, bytes)
        }))
        .collect::<Vec<_>>();

    let mut revised: Value = serde_json::from_slice(&f.payload).unwrap();
    revised["name"] = json!("Revised shared Unit");
    let conn = open(&f.db, f.store, false).unwrap();
    let expected = generation(&conn).unwrap();
    drop(conn);
    request(
        &f.db,
        json!({"action":"revise","request_id":Uuid::new_v4(),"store_id":f.store,
        "expected_generation":expected,"base":f.asset,"payload_json":revised.to_string(),
        "actor":"acquisition-test","purpose":"Revise shared dependency"}),
    )
    .unwrap();
    let incoming = current(&f, first.asset_id);
    let revised_unit = current(&f, f.asset.asset_id);
    assert_ne!(incoming, first);
    assert_ne!(revised_unit, f.asset);
    let prepared = prepare(
        &f,
        &NativeWriteContext {
            model: &model,
            project_root: &root,
        },
        std::slice::from_ref(&incoming),
    )
    .unwrap();
    // Preparation and Cancel have no persistence effects.
    assert_eq!(
        resolver::read_state(&root, limits).unwrap().catalog,
        before.catalog
    );
    assert_eq!(std::fs::read(&pool).unwrap(), active_payload);
    commit_prepared(&mut model, &root, prepared).unwrap();
    let cold = ProjectResolver::new(&root).resolve().unwrap();
    let after = resolver::read_state(&root, limits).unwrap();
    let snapshot = resolver::resolve_state(&root, &after, &BTreeMap::new(), limits).unwrap();
    let roots = &snapshot.manifest().roots;
    assert!(roots.contains(&incoming));
    assert!(roots.contains(&revised_unit));
    assert!(roots.contains(&unrelated));
    assert!(!roots.contains(&second));
    assert!(!roots.contains(&first));
    assert!(!roots.contains(&f.asset));
    assert!(snapshot.assets().contains_key(&second));
    assert!(snapshot.assets().contains_key(&first));
    assert!(snapshot.assets().contains_key(&f.asset));
    assert!(
        !snapshot
            .assets()
            .contains_key(&current(&f, second.asset_id))
    );
    assert_eq!(after.lock, before.lock);
    assert_eq!(std::fs::read(&pool).unwrap(), active_payload);
    for (path, bytes) in retained {
        assert_eq!(std::fs::read(path).unwrap(), bytes);
    }
    assert!(
        inspect_closure(
            roots,
            snapshot.assets(),
            ClosureLimits {
                max_nodes: limits.files,
                max_depth: limits.depth
            }
        )
        .unwrap()
        .graph_report()
        .valid
    );
    // Mutually selected incompatible exact roots still refuse without writes.
    assert!(
        prepare(
            &f,
            &NativeWriteContext {
                model: &cold,
                project_root: &root
            },
            &[incoming, second]
        )
        .is_err()
    );
    assert_eq!(
        resolver::read_state(&root, limits).unwrap().catalog,
        after.catalog
    );
    assert_eq!(
        resolver::read_state(&root, limits).unwrap().lock,
        before.lock
    );
}

#[test]
fn named_sql_prepares_from_single_source_and_project_basis_and_retains_exact_offline_bytes() {
    use crate::api::native_write::library_acquisition::{
        LibraryAcquisitionRequest, build_acquisition,
    };
    let f = fixture();
    let root = f.root.join("named-acquisition");
    bootstrap_native_project(
        &root,
        GenesisSpec {
            project_name: "Named acquisition".into(),
            existing_ids: None,
        },
    )
    .unwrap();
    let mut model = ProjectResolver::new(&root).resolve().unwrap();
    let limits = resolver::server_policy().unwrap();
    let context = NativeWriteContext {
        model: &model,
        project_root: &root,
    };
    let mut named = LibraryAcquisitionRequest {
        source_format: "datum_sql".into(),
        source_path: f.db.clone(),
        symbol_name: "malformed".into(),
        expected_source_hash: "stale".into(),
    };
    assert!(
        build_acquisition(&context, provenance(), named.clone())
            .unwrap_err()
            .to_string()
            .contains("separately adopt")
    );
    let adoption =
        library_assets::prepare_profile_adoption(&context, provenance(), limits).unwrap();
    commit_prepared(&mut model, &root, adoption).unwrap();
    let context = NativeWriteContext {
        model: &model,
        project_root: &root,
    };
    let expected = generation(&open(&f.db, f.store, false).unwrap()).unwrap();
    let (_, preview) =
        reader::selected(&f.db, f.store, expected, std::slice::from_ref(&f.asset)).unwrap();
    let locator = |generation| {
        json!({"store_id": f.store, "expected_generation": generation, "root": f.asset}).to_string()
    };
    let journal = crate::substrate::transaction_journal_path(&root);
    let previous_journal = std::fs::read(&journal).unwrap();
    let previous_state = resolver::read_state(&root, limits).unwrap();
    let counts = || {
        (
            reader::SELECTION_READS.get(),
            resolver::PROJECT_STATE_READS.get(),
            resolver::PROJECT_BASIS_RESOLVES.get(),
        )
    };

    named.symbol_name = locator(expected + 1);
    let (sources, reads, resolves) = counts();
    assert!(
        build_acquisition(&context, provenance(), named.clone())
            .unwrap_err()
            .to_string()
            .contains("library generation changed")
    );
    assert_eq!(counts(), (sources + 1, reads, resolves));
    named.symbol_name = locator(expected);
    assert!(
        build_acquisition(&context, provenance(), named.clone())
            .unwrap_err()
            .to_string()
            .contains("SQL library closure changed")
    );
    assert_eq!(counts(), (sources + 2, reads, resolves));
    let wrong_catalog = AssetDigest::blob(b"wrong project catalog");
    let direct = json!({"store_path":f.db,"store_id":f.store,"expected_generation":expected+1,
                        "expected_catalog":wrong_catalog,"roots":[f.asset]});
    assert!(
        acquisition::prepare_acquisition(&context, provenance(), direct)
            .unwrap_err()
            .to_string()
            .contains("project catalog changed")
    );
    assert_eq!(counts(), (sources + 2, reads + 1, resolves + 1));
    assert_eq!(std::fs::read(&journal).unwrap(), previous_journal);
    assert_eq!(resolver::read_state(&root, limits).unwrap(), previous_state);

    named.expected_source_hash = preview.manifest.closure_digest.as_str().into();
    let (sources, reads, resolves) = counts();
    let prepared = build_acquisition(&context, provenance(), named).unwrap();
    assert_eq!(counts(), (sources + 1, reads + 1, resolves + 1));
    assert_eq!(std::fs::read(&journal).unwrap(), previous_journal);
    commit_prepared(&mut model, &root, prepared).unwrap();
    std::fs::rename(&f.db, f.root.join("detached.sqlite")).unwrap();
    ProjectResolver::new(&root).resolve().unwrap();
    let state = resolver::read_state(&root, limits).unwrap();
    assert_eq!(state.lock, previous_state.lock);
    let snapshot = resolver::resolve_state(&root, &state, &BTreeMap::new(), limits).unwrap();
    let asset = &snapshot.assets()[&f.asset];
    assert_eq!(
        std::fs::read(
            root.join("library/blobs/sha256")
                .join(asset.revision().payload_ref.hex())
        )
        .unwrap(),
        f.payload
    );
}
