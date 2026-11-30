//! Focused native-form/SQL parity and compound planning; ordinary UI proof is separate.
use super::*;
use crate::library_store::tests::{Fixture, fixture};
#[path = "authoring_context_tests.rs"]
mod contextual;
#[path = "authoring_identity_tests.rs"]
mod identity;
#[path = "streaming_batch_tests.rs"]
mod streaming_batch;

fn current(f: &Fixture, id: Uuid) -> AssetRevisionRef {
    v2::current(&open(&f.db, f.store, false).unwrap(), id)
        .unwrap()
        .unwrap()
}

fn preview_form(
    f: &Fixture,
    definition: &LibraryDefinitionRequest,
    base: Option<AssetRevisionRef>,
) -> Value {
    let conn = open(&f.db, f.store, false).unwrap();
    preview(&conn, generation(&conn).unwrap(), base, definition.clone())
        .unwrap_or_else(|error| panic!("{} native form preview failed: {error}", definition.kind))
}

fn commit_form(
    f: &Fixture,
    definition: &LibraryDefinitionRequest,
    base: Option<AssetRevisionRef>,
) -> Value {
    let preview = preview_form(f, definition, base.clone());
    let input = json!({"action":"commit_definition","request_id":Uuid::new_v4(),
        "store_id":f.store,"expected_generation":preview["generation"],"base":base,
        "definition":definition,"expected_preview_digest":preview["preview_digest"],
        "actor":"native-authoring-test","purpose":"Save native definition","changed_at":null});
    let committed = super::super::tests::request(&f.db, input.clone()).unwrap();
    assert_eq!(
        super::super::tests::request(&f.db, input).unwrap(),
        committed
    );
    committed
}

fn definition(kind: &str, id: Uuid, fields: Value) -> LibraryDefinitionRequest {
    LibraryDefinitionRequest {
        kind: kind.into(),
        object_id: id,
        pool_path: "pool".into(),
        fields: fields.as_object().unwrap().clone(),
    }
}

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

fn native_forms() -> (BTreeMap<&'static str, Value>, Vec<LibraryDefinitionRequest>) {
    let mut raw = BTreeMap::new();
    for kind in [
        "units",
        "symbols",
        "entities",
        "packages",
        "padstacks",
        "footprints",
        "parts",
        "pin_pad_maps",
    ] {
        raw.insert(kind, baseline(kind));
    }
    let id = |kind: &str| serde_json::from_value::<Uuid>(raw[kind]["uuid"].clone()).unwrap();
    let pins: serde_json::Map<String, Value> = raw["units"]["pins"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(id, pin)| {
            (
                id.clone(),
                json!({"name":pin["name"],"electrical_type":pin.get("electrical_type").unwrap_or(&pin["direction"])}),
            )
        })
        .collect();
    let requests = vec![
        definition(
            "units",
            id("units"),
            json!({"name":raw["units"]["name"],"pins":pins}),
        ),
        // The native creation form supports its existing rectangular body template.
        definition(
            "symbols",
            id("symbols"),
            json!({"name":raw["symbols"]["name"],"unit":id("units"),
            "drawings":[{"Rect":{"min":{"x":-1_000_000,"y":-1_000_000},
                "max":{"x":1_000_000,"y":1_000_000},"width":100_000}}],
            "pin_anchors":raw["symbols"]["pin_anchors"]}),
        ),
        definition(
            "entities",
            id("entities"),
            json!({"name":raw["entities"]["name"],
            "prefix":raw["entities"]["prefix"],"manufacturer":raw["entities"]["manufacturer"],
            "gates":raw["entities"]["gates"],"tags":raw["entities"]["tags"]}),
        ),
        definition(
            "packages",
            id("packages"),
            json!({"name":raw["packages"]["name"],
            "package_family":raw["packages"]["package_family"],"package_code":raw["packages"]["package_code"],
            "mounting_type":raw["packages"]["mounting_type"],"body_dimensions":raw["packages"]["body_dimensions"],
            "terminals":raw["packages"]["terminals"]}),
        ),
        definition(
            "padstacks",
            id("padstacks"),
            json!({"name":raw["padstacks"]["name"],
            "aperture":raw["padstacks"]["aperture"],"drill_nm":raw["padstacks"]["drill_nm"],
            "plated":raw["padstacks"]["plated"],"layer_span":raw["padstacks"]["layer_span"],
            "mask_policy":raw["padstacks"]["mask_policy"],"paste_policy":raw["padstacks"]["paste_policy"]}),
        ),
        definition(
            "footprints",
            id("footprints"),
            json!({"name":raw["footprints"]["name"],
            "package":id("packages"),"pads":raw["footprints"]["pads"],
            "courtyard":raw["footprints"]["courtyard"],"silkscreen":raw["footprints"]["silkscreen"],
            "fab":raw["footprints"]["fab"]}),
        ),
        definition(
            "parts",
            id("parts"),
            json!({"name":"Native op amp component",
            "manufacturer":raw["parts"]["manufacturer"],"mpn":raw["parts"]["mpn"],
            "value":raw["parts"]["value"],"description":raw["parts"]["description"],
            "datasheet":raw["parts"]["datasheet"],"entity":id("entities"),"package":id("packages"),
            "default_footprint":id("footprints"),"tags":raw["parts"]["tags"]}),
        ),
    ];
    (raw, requests)
}

#[test]
fn browse_select_and_edit_only_decode_the_selected_part_working_set() {
    use crate::library_assets::VerifiedPayload;
    use crate::library_store::tests::request;
    use std::collections::BTreeSet;

    for extra in [0, 17] {
        let f = fixture();
        let (_, forms) = native_forms();
        for form in &forms {
            commit_form(&f, form, None);
        }
        for i in 0..extra {
            let unit = definition(
                "units",
                Uuid::new_v4(),
                json!({
                    "name":format!("Other unit {i}"), "pins":{
                        Uuid::new_v4().to_string():{"name":"OUT","electrical_type":"Output"}
                    }
                }),
            );
            commit_form(&f, &unit, None);
        }
        let part = forms.last().unwrap().object_id;
        let base = current(&f, part);
        let (page, browse_reads) =
            VerifiedPayload::observe_decodes(|| {
                let store = request(&f.db, json!({"action":"describe"})).unwrap();
                request(&f.db, json!({
                "action":"search", "store_id":store["store_id"], "kind":"part",
                "query":"", "offset":0, "limit":32, "expected_generation":store["generation"]
            })).unwrap()
            });
        assert_eq!(page["results"][0]["asset"], json!(base));
        assert!(browse_reads.is_empty());
        let (selected, get_reads) = VerifiedPayload::observe_decodes(|| {
            request(
                &f.db,
                json!({"action":"get","store_id":f.store,"asset":base}),
            )
            .unwrap()
        });
        assert_eq!(get_reads, BTreeSet::from([part]));

        let conn = open(&f.db, f.store, false).unwrap();
        let mut refs = conn
            .prepare(
                "WITH RECURSIVE required(id,rev) AS (
            VALUES(?1,?2) UNION SELECT d.target_asset,d.target_revision
            FROM dependencies d JOIN required r ON d.owner_revision=r.rev)
            SELECT id FROM required",
            )
            .unwrap();
        let allowed: BTreeSet<Uuid> = refs
            .query_map(
                rusqlite::params![part.to_string(), base.revision_id.as_str()],
                |r| r.get::<_, String>(0),
            )
            .unwrap()
            .map(|s| s.unwrap().parse().unwrap())
            .collect();
        let (preview, preview_reads) = VerifiedPayload::observe_decodes(|| {
            request(&f.db, json!({
                "action":"resolve", "store_id":f.store, "expected_generation":page["generation"],
                "roots":[base]
            })).unwrap()
        });
        assert_eq!(preview["assets"].as_array().unwrap().len(), allowed.len());
        assert_eq!(preview_reads, allowed);
        let mut payload: Value =
            serde_json::from_str(selected["payload_json"].as_str().unwrap()).unwrap();
        payload["description"] = json!("Revised package description");
        let (edited, edit_reads) = VerifiedPayload::observe_decodes(|| {
            request(
                &f.db,
                json!({"action":"revise","store_id":f.store,"request_id":Uuid::new_v4(),
            "expected_generation":page["generation"],"base":base,"payload_json":payload.to_string(),
            "actor":"designer","purpose":"Correct the Part description"}),
            )
            .unwrap()
        });
        assert_eq!(edited["changed_assets"].as_array().unwrap().len(), 1);
        assert_eq!(edited["changed_assets"][0]["asset_id"], json!(part));
        assert!(
            edit_reads.contains(&part) && edit_reads.is_subset(&allowed),
            "{edit_reads:?}"
        );
    }
}

#[test]
fn all_eight_native_forms_and_atomic_map_default_share_one_library_history_step() {
    let f = fixture();
    let (raw, requests) = native_forms();
    let id = |kind: &str| serde_json::from_value::<Uuid>(raw[kind]["uuid"].clone()).unwrap();
    for request in &requests {
        commit_form(&f, request, None);
    }
    let mut legacy_part = requests.last().unwrap().clone();
    legacy_part.object_id = Uuid::new_v4();
    legacy_part.fields.remove("name");
    commit_form(&f, &legacy_part, None);
    let search = super::super::tests::request(
        &f.db,
        json!({"action":"search","store_id":f.store,
        "kind":"part","query":raw["parts"]["mpn"],"offset":0,"limit":32}),
    )
    .unwrap();
    let row = search["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["asset"]["asset_id"] == json!(legacy_part.object_id))
        .unwrap();
    let expected = crate::api::native_write::library_definition::part_display_identity(
        &Value::Object(legacy_part.fields),
    )
    .unwrap();
    assert_eq!(row["name"], json!(expected));
    let part_before = current(&f, id("parts"));
    let map = definition(
        "pin_pad_maps",
        id("pin_pad_maps"),
        json!({"part":id("parts"),
        "footprint":id("footprints"),"mappings":raw["pin_pad_maps"]["mappings"],"assign_default":true}),
    );
    let reviewed = preview_form(&f, &map, None);
    assert_eq!(reviewed["changes"].as_array().unwrap().len(), 2);
    let repeated = preview_form(&f, &map, None);
    assert_eq!(reviewed["preview_digest"], repeated["preview_digest"]);
    let committed = commit_form(&f, &map, None);
    let get_part = || {
        super::super::tests::request(
            &f.db,
            json!({"action":"get","store_id":f.store,
        "asset":current(&f,id("parts"))}),
        )
        .unwrap()
    };
    let part: Value = serde_json::from_str(get_part()["payload_json"].as_str().unwrap()).unwrap();
    assert_eq!(part["default_pin_pad_map"], json!(id("pin_pad_maps")));
    let conn = open(&f.db, f.store, false).unwrap();
    let after = generation(&conn).unwrap();
    drop(conn);
    super::super::tests::request(&f.db,json!({"action":"undo","request_id":Uuid::new_v4(),
        "store_id":f.store,"expected_generation":after,"transaction_id":committed["transaction_id"]})).unwrap();
    assert_eq!(current(&f, id("parts")), part_before);
    assert!(
        v2::current(&open(&f.db, f.store, false).unwrap(), id("pin_pad_maps"))
            .unwrap()
            .is_none()
    );
    super::super::tests::request(&f.db,json!({"action":"redo","request_id":Uuid::new_v4(),
        "store_id":f.store,"expected_generation":after+1,"transaction_id":committed["transaction_id"]})).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(get_part()["payload_json"].as_str().unwrap()).unwrap()["default_pin_pad_map"],
        json!(id("pin_pad_maps"))
    );
}

#[test]
fn sparse_definition_preview_keeps_unknown_fractional_data_and_rejects_stale_or_changed_intent() {
    let f = fixture();
    let mut raw: Value = serde_json::from_slice(&f.payload).unwrap();
    raw["unknown_vendor"]["fraction"] = json!(1.25);
    super::super::tests::request(
        &f.db,
        json!({"action":"revise","request_id":Uuid::new_v4(),
        "store_id":f.store,"expected_generation":1,"base":f.asset,
        "payload_json":serde_json::to_string(&raw).unwrap(),"actor":"native-authoring-test",
        "purpose":"Retain unknown source metadata","changed_at":null}),
    )
    .unwrap();
    let base = current(&f, f.asset.asset_id);
    let form = definition(
        "units",
        f.asset.asset_id,
        json!({"name":"Edited native Unit"}),
    );
    let preview = preview_form(&f, &form, Some(base.clone()));
    let payload: Value = serde_json::from_str(preview["payload_json"].as_str().unwrap()).unwrap();
    assert_eq!(payload["unknown_vendor"], raw["unknown_vendor"]);
    let before = std::fs::read(&f.db).unwrap();
    let mut changed = form.clone();
    changed.fields["name"] = json!("Different intent");
    assert!(
        super::super::tests::request(
            &f.db,
            json!({"action":"commit_definition","request_id":Uuid::new_v4(),
        "store_id":f.store,"expected_generation":2,"base":base,"definition":changed,
        "expected_preview_digest":preview["preview_digest"],"actor":"native-authoring-test",
        "purpose":"Refuse an unreviewed intent","changed_at":null})
        )
        .is_err()
    );
    assert_eq!(std::fs::read(&f.db).unwrap(), before);
    let conn = open(&f.db, f.store, false).unwrap();
    assert!(plan(&conn, 1, Some(base), form).is_err());
}
