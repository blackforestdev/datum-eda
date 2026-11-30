//! A retained nondefault Map constrains its current owner's engineering edits.
use super::*;

fn refuses_without_writes(f: &Fixture, form: LibraryDefinitionRequest, expected: Option<&str>) {
    let base = current(f, form.object_id);
    let before = std::fs::read(&f.db).unwrap();
    let conn = open(&f.db, f.store, false).unwrap();
    let generation = generation(&conn).unwrap();
    let error = preview(&conn, generation, Some(base.clone()), form.clone()).unwrap_err();
    if let Some(expected) = expected {
        assert!(error.to_string().contains(expected), "{error}");
    }
    drop(conn);
    let input = json!({"action":"commit_definition","request_id":Uuid::new_v4(),
        "store_id":f.store,"expected_generation":generation,"base":base,
        "definition":form,"expected_preview_digest":AssetDigest::blob(b"unavailable invalid preview"),
        "actor":"native-authoring-test","purpose":"Refuse incompatible retained map"});
    let error = super::super::super::tests::request(&f.db, input).unwrap_err();
    if let Some(expected) = expected {
        assert!(error.to_string().contains(expected), "{error}");
    }
    let selected = super::super::super::tests::request(
        &f.db,
        json!({"action":"get","store_id":f.store,"asset":base}),
    )
    .unwrap();
    let mut raw: Value = serde_json::from_str(selected["payload_json"].as_str().unwrap()).unwrap();
    if form.kind == "units" {
        for pin in form.fields["pin_removals"].as_array().unwrap() {
            raw["pins"]
                .as_object_mut()
                .unwrap()
                .remove(pin.as_str().unwrap());
        }
    } else {
        for (key, value) in &form.fields {
            if value.is_null() {
                raw.as_object_mut().unwrap().remove(key);
            } else {
                raw[key] = value.clone();
            }
        }
    }
    let error = super::super::super::tests::request(&f.db,
        json!({"action":"revise","request_id":Uuid::new_v4(),"store_id":f.store,
            "expected_generation":generation,"base":base,"payload_json":serde_json::to_string(&raw).unwrap(),
            "actor":"native-authoring-test","purpose":"Refuse the same raw revision bypass","changed_at":null})).unwrap_err();
    assert!(error.to_string().to_lowercase().contains("map"), "{error}");
    assert_eq!(std::fs::read(&f.db).unwrap(), before);
}

#[test]
fn nondefault_map_remains_authority_for_part_entity_and_unit_edits() {
    let f = fixture();
    let (raw, requests) = native_forms();
    let id = |kind: &str| serde_json::from_value::<Uuid>(raw[kind]["uuid"].clone()).unwrap();
    for form in &requests {
        commit_form(&f, form, None);
    }
    let map = definition(
        "pin_pad_maps",
        id("pin_pad_maps"),
        json!({"part":id("parts"),
        "footprint":id("footprints"),"mappings":raw["pin_pad_maps"]["mappings"],"assign_default":false}),
    );
    commit_form(&f, &map, None);
    let selected = super::super::super::tests::request(
        &f.db,
        json!({"action":"get","store_id":f.store,"asset":current(&f,map.object_id)}),
    )
    .unwrap();
    let mut raw_map: Value =
        serde_json::from_str(selected["payload_json"].as_str().unwrap()).unwrap();
    let raw_map_id = Uuid::new_v4();
    raw_map["uuid"] = json!(raw_map_id);
    let conn = open(&f.db, f.store, false).unwrap();
    let map_generation = generation(&conn).unwrap();
    drop(conn);
    super::super::super::tests::request(&f.db,
        json!({"action":"create","request_id":Uuid::new_v4(),"store_id":f.store,
            "expected_generation":map_generation,"kind":"pin_pad_map","payload_json":serde_json::to_string(&raw_map).unwrap(),
            "actor":"native-authoring-test","purpose":"Create a raw Map with its existing Part context","changed_at":null})).unwrap();
    assert_eq!(current(&f, raw_map_id).asset_id, raw_map_id);
    let harmless = definition(
        "parts",
        id("parts"),
        json!({"description":"Metadata keeps the nondefault map"}),
    );
    let previewed = preview_form(&f, &harmless, Some(current(&f, id("parts"))));
    let related = previewed["affected_users"].as_array().unwrap();
    assert_eq!(previewed["affected_user_count"], related.len() as u64);
    for map_id in [map.object_id, raw_map_id] {
        let row = related
            .iter()
            .find(|row| row["asset"]["asset_id"] == json!(map_id))
            .unwrap();
        assert_eq!(row["asset"], json!(current(&f, map_id)));
        assert_eq!(row["kind"], "pin_pad_map");
        assert!(
            row["name"]
                .as_str()
                .is_some_and(|name| !name.trim().is_empty())
        );
    }
    assert!(
        related
            .iter()
            .all(|row| row["asset"]["asset_id"] != json!(id("parts")))
    );
    commit_form(&f, &harmless, Some(current(&f, id("parts"))));
    let harmless_unit = definition(
        "units",
        id("units"),
        json!({"name":"Compatible Unit metadata edit"}),
    );
    commit_form(&f, &harmless_unit, Some(current(&f, id("units"))));

    let mut package = requests
        .iter()
        .find(|form| form.kind == "packages")
        .unwrap()
        .clone();
    package.object_id = Uuid::new_v4();
    package
        .fields
        .insert("name".into(), json!("Different valid named package"));
    package.fields.insert("terminals".into(), json!({}));
    commit_form(&f, &package, None);
    refuses_without_writes(
        &f,
        definition(
            "parts",
            id("parts"),
            json!({"package":package.object_id,
        "default_footprint":null,"default_pin_pad_map":null}),
        ),
        Some("Retained Map Footprint"),
    );

    let mut entity = requests
        .iter()
        .find(|form| form.kind == "entities")
        .unwrap()
        .clone();
    entity.object_id = Uuid::new_v4();
    let gate = Uuid::new_v4();
    entity
        .fields
        .insert("name".into(), json!("Different valid named entity"));
    entity.fields.insert(
        "gates".into(),
        json!({gate.to_string():{"uuid":gate,"name":"B",
        "unit":id("units"),"symbol":id("symbols")}}),
    );
    commit_form(&f, &entity, None);
    refuses_without_writes(
        &f,
        definition("parts", id("parts"), json!({"entity":entity.object_id})),
        Some("Mapped Entity Gate"),
    );

    // Keep another valid gate so removing the mapped gate reaches the retained
    // Part/Map relationship check on the prospective Entity.
    let added_gate = Uuid::new_v4();
    let add = definition(
        "entities",
        id("entities"),
        json!({"gate_additions":{
            added_gate.to_string():{"uuid":added_gate,"name":"B","unit":id("units"),"symbol":id("symbols")}
        }}),
    );
    commit_form(&f, &add, Some(current(&f, id("entities"))));
    let mapped_gate = raw["entities"]["gates"]
        .as_object()
        .unwrap()
        .keys()
        .next()
        .unwrap();
    let remove = definition(
        "entities",
        id("entities"),
        json!({"gate_removals":[mapped_gate]}),
    );
    let conn = open(&f.db, f.store, false).unwrap();
    let before = std::fs::read(&f.db).unwrap();
    let error = preview(
        &conn,
        generation(&conn).unwrap(),
        Some(current(&f, id("entities"))),
        remove,
    )
    .unwrap_err();
    assert!(
        error.to_string().contains("Mapped Gate is missing"),
        "{error}"
    );
    assert_eq!(std::fs::read(&f.db).unwrap(), before);

    let mapped = raw["pin_pad_maps"]["mappings"]
        .as_object()
        .unwrap()
        .values()
        .find(|mapping| {
            !raw["symbols"]["pin_anchors"]
                .as_array()
                .unwrap()
                .iter()
                .any(|anchor| anchor["pin"] == mapping["pin"])
        })
        .unwrap();
    refuses_without_writes(
        &f,
        definition(
            "units",
            id("units"),
            json!({"pin_removals":[mapped["pin"]]}),
        ),
        None,
    );
}

#[test]
fn compatible_package_form_and_raw_revision_keep_exact_extension_and_refuse_stale_writes() {
    use crate::library_store::tests::request;

    let f = fixture();
    let (_, mut forms) = native_forms();
    let form = forms.iter_mut().find(|form| form.kind == "parts").unwrap();
    form.fields.remove("default_footprint");
    let part = form.object_id;
    for form in &forms {
        commit_form(&f, form, None);
    }
    let mut package = forms
        .iter()
        .find(|form| form.kind == "packages")
        .unwrap()
        .clone();
    let old_package = package.object_id;
    package.object_id = Uuid::new_v4();
    let terminal = Uuid::new_v4();
    package.fields["terminals"] =
        json!({terminal.to_string():{"uuid":terminal,"name":"1","role":"gull_wing"}});
    commit_form(&f, &package, None);
    let get = |db: &Path, reference: &AssetRevisionRef| {
        request(
            db,
            json!({"action":"get","store_id":f.store,"asset":reference}),
        )
        .unwrap()["payload_json"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let revise = |base: &AssetRevisionRef, expected_generation: u64, payload: &str| {
        json!({"action":"revise","request_id":Uuid::new_v4(),"store_id":f.store,
            "expected_generation":expected_generation,"base":base,"payload_json":payload,
            "actor":"designer","purpose":"Revise selected Part"})
    };
    let current_generation = || generation(&open(&f.db, f.store, false).unwrap()).unwrap();
    let base = current(&f, part);
    let precise = r#""vendor_extension":{"gain":0.12345678901234567890123456789}"#;
    let seeded = get(&f.db, &base).replacen('{', &format!("{{{precise},"), 1);
    request(&f.db, revise(&base, current_generation(), &seeded)).unwrap();
    let base = current(&f, part);
    let initial = current_generation();
    let raw_db = f.root.join("raw-revision.sqlite");
    std::fs::copy(&f.db, &raw_db).unwrap();

    let form = definition("parts", part, json!({"package":package.object_id}));
    let preview = preview_form(&f, &form, Some(base.clone()));
    let form_request = json!({"action":"commit_definition","request_id":Uuid::new_v4(),
        "store_id":f.store,"expected_generation":initial,"base":base,"definition":form,
        "expected_preview_digest":preview["preview_digest"],"actor":"designer","purpose":"Change Package"});
    let raw_payload = seeded.replace(&old_package.to_string(), &package.object_id.to_string());
    let raw_request = revise(&base, initial, &raw_payload);
    for (db, mut intent) in [(&f.db, form_request), (&raw_db, raw_request)] {
        let before = std::fs::read(db).unwrap();
        intent["expected_generation"] = json!(initial - 1);
        let error = request(db, intent.clone()).unwrap_err();
        assert!(error.to_string().contains("stale"), "{error}");
        assert_eq!(std::fs::read(db).unwrap(), before);
        intent["expected_generation"] = json!(initial);
        request(db, intent).unwrap();
        let conn = open(db, f.store, false).unwrap();
        assert_eq!(generation(&conn).unwrap(), initial + 1);
        let revised = v2::current(&conn, part).unwrap().unwrap();
        assert_ne!(revised, base);
        let saved = get(db, &revised);
        assert!(saved.contains(precise), "{saved}");
        assert!(
            crate::library_assets::payload_edit::same_payload(
                saved.as_bytes(),
                raw_payload.as_bytes()
            )
            .unwrap()
        );
        if db == &raw_db {
            assert_eq!(saved, raw_payload);
        }
    }
}
