//! New Unit pins retain the native canonical ownership admission in SQL authoring.
use super::*;
use crate::api::native_write::{
    WriteProvenance, commit_prepared,
    genesis::{GenesisSpec, bootstrap_native_project},
    library_gui,
    registry::NativeWriteContext,
};
use crate::substrate::{CommitSource, ProjectResolver};

#[test]
fn new_unit_cannot_reuse_another_units_pin_identity_in_native_or_sql() {
    let f = fixture();
    let pin = Uuid::new_v4();
    let fields = json!({"name":"First Unit","pins":{
        pin.to_string():{"name":"Sense","electrical_type":"Input"}
    }});
    let first = definition("units", Uuid::new_v4(), fields);
    let mut second = first.clone();
    second.object_id = Uuid::new_v4();
    second.fields["name"] = json!("Second Unit");
    let root = f.root.join("native-unit-identity");
    bootstrap_native_project(
        &root,
        GenesisSpec {
            project_name: "Unit ownership parity".into(),
            existing_ids: None,
        },
    )
    .unwrap();
    let mut model = ProjectResolver::new(&root).resolve().unwrap();
    let provenance = || {
        WriteProvenance::new(
            "native-authoring-test",
            CommitSource::Test,
            "Preserve native Unit pin ownership",
        )
    };
    let prepared = library_gui::build_definition(
        &NativeWriteContext {
            model: &model,
            project_root: &root,
        },
        provenance(),
        first.clone(),
        true,
    )
    .unwrap();
    commit_prepared(&mut model, &root, prepared).unwrap();
    let native_revision = model.model_revision.clone();
    let journal = crate::substrate::transaction_journal_path(&root);
    let native_before = std::fs::read(&journal).unwrap();
    let refused = match library_gui::build_definition(
        &NativeWriteContext {
            model: &model,
            project_root: &root,
        },
        provenance(),
        second.clone(),
        true,
    ) {
        Ok(prepared) => commit_prepared(&mut model, &root, prepared).map(|_| ()),
        Err(error) => Err(error),
    };
    assert!(refused.is_err());
    assert_eq!(model.model_revision, native_revision);
    assert_eq!(std::fs::read(journal).unwrap(), native_before);

    commit_form(&f, &first, None);
    let conn = open(&f.db, f.store, false).unwrap();
    let generation = generation(&conn).unwrap();
    let before = std::fs::read(&f.db).unwrap();
    let error = preview(&conn, generation, None, second.clone()).unwrap_err();
    assert!(error.to_string().contains("unowned"), "{error}");
    drop(conn);
    let error = super::super::super::tests::request(
        &f.db,
        json!({
            "action":"commit_definition","request_id":Uuid::new_v4(),"store_id":f.store,
            "expected_generation":generation,"base":null,"definition":second,
            "expected_preview_digest":format!("sha256:{}", "00".repeat(32)),
            "actor":"native-authoring-test","purpose":"Refuse an occupied logical pin",
            "changed_at":null,
        }),
    )
    .unwrap_err();
    assert!(error.to_string().contains("unowned"), "{error}");
    assert_eq!(std::fs::read(&f.db).unwrap(), before);

    let selected = super::super::super::tests::request(
        &f.db,
        json!({"action":"get","store_id":f.store,"asset":current(&f,first.object_id)}),
    )
    .unwrap();
    let owned: Value = serde_json::from_str(selected["payload_json"].as_str().unwrap()).unwrap();
    let mut borrowed = owned.clone();
    borrowed["uuid"] = json!(second.object_id);
    borrowed["name"] = json!("Raw creation cannot borrow another Unit pin");
    let error = super::super::super::tests::request(&f.db,
        json!({"action":"create","request_id":Uuid::new_v4(),"store_id":f.store,
            "expected_generation":generation,"kind":"unit","payload_json":serde_json::to_string(&borrowed).unwrap(),
            "actor":"native-authoring-test","purpose":"Refuse raw pin identity collision","changed_at":null})).unwrap_err();
    assert!(error.to_string().contains("unowned"), "{error}");
    assert_eq!(std::fs::read(&f.db).unwrap(), before);

    let mut target: Value = serde_json::from_slice(&f.payload).unwrap();
    target["pins"] = owned["pins"].clone();
    let error = super::super::super::tests::request(&f.db,
        json!({"action":"revise","request_id":Uuid::new_v4(),"store_id":f.store,
            "expected_generation":generation,"base":f.asset,"payload_json":serde_json::to_string(&target).unwrap(),
            "actor":"native-authoring-test","purpose":"Refuse raw pin addition collision","changed_at":null})).unwrap_err();
    assert!(error.to_string().contains("unowned"), "{error}");
    assert_eq!(std::fs::read(&f.db).unwrap(), before);

    let fresh = Uuid::new_v4();
    let mut compatible = owned.clone();
    let mut added = owned["pins"][pin.to_string()].clone();
    added["uuid"] = json!(fresh);
    added["name"] = json!("Fresh raw pin");
    compatible["pins"][fresh.to_string()] = added;
    let revised = super::super::super::tests::request(&f.db,
        json!({"action":"revise","request_id":Uuid::new_v4(),"store_id":f.store,
            "expected_generation":generation,"base":current(&f,first.object_id),
            "payload_json":serde_json::to_string(&compatible).unwrap(),"actor":"native-authoring-test",
            "purpose":"Keep own pin and add a fresh raw pin","changed_at":null})).unwrap();
    let saved = super::super::super::tests::request(
        &f.db,
        json!({"action":"get","store_id":f.store,"asset":current(&f,first.object_id)}),
    )
    .unwrap();
    let saved: Value = serde_json::from_str(saved["payload_json"].as_str().unwrap()).unwrap();
    assert_eq!(
        saved["pins"][pin.to_string()],
        owned["pins"][pin.to_string()]
    );
    assert_eq!(saved["pins"][fresh.to_string()]["uuid"], json!(fresh));
    let fresh_unit_id = Uuid::new_v4();
    let fresh_pin = Uuid::new_v4();
    let mut fresh_unit = owned.clone();
    let mut fresh_row = owned["pins"][pin.to_string()].clone();
    fresh_row["uuid"] = json!(fresh_pin);
    fresh_unit["uuid"] = json!(fresh_unit_id);
    fresh_unit["pins"] = json!({fresh_pin.to_string():fresh_row});
    super::super::super::tests::request(&f.db,
        json!({"action":"create","request_id":Uuid::new_v4(),"store_id":f.store,
            "expected_generation":revised["generation"],"kind":"unit",
            "payload_json":serde_json::to_string(&fresh_unit).unwrap(),"actor":"native-authoring-test",
            "purpose":"Create a Unit with a fresh raw pin","changed_at":null})).unwrap();
    assert_eq!(current(&f, fresh_unit_id).asset_id, fresh_unit_id);
}
