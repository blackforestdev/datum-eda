//! Editing one pad use in a coalesced workspace keeps all other exact bindings.
use super::*;

fn head(f: &crate::library_store::tests::Fixture, id: Uuid) -> AssetRevisionRef {
    v2::current(&open(&f.db, f.store, false).unwrap(), id)
        .unwrap()
        .unwrap()
}

#[test]
fn shared_padstack_refuses_in_place_and_one_pad_retargets_with_history() {
    let mut manual = baseline("footprints");
    manual.as_object_mut().unwrap().remove("ipc_basis");
    manual["standards_basis"] = json!("Manually drawn land pattern");
    manual["name"] = json!("Custom eight-pad footprint");
    manual["tags"] = json!([]);
    let (f, survivor, pinned_alias, footprints) = seed_with_footprint(manual);
    let before_alias = head(&f, pinned_alias);
    let alias_raw = request(
        &f.db,
        json!({"action":"get","store_id":f.store,"asset":before_alias}),
    )
    .unwrap()["payload_json"]
        .clone();
    let submit = |mut value: Value| {
        value["store_id"] = json!(f.store);
        value["expected_generation"] = json!(generation_of(&f.db, f.store));
        request(&f.db, value)
    };
    // Two different pads in the first footprint share the pre-coalesce padstack.
    let mut renamed = head_payload(&f.db, f.store, pinned_alias).unwrap();
    renamed["name"] = json!("Unscoped pad change");
    let revise = |base: &AssetRevisionRef, value: &Value| {
        submit(json!({
            "action":"revise","request_id":Uuid::new_v4(),"base":base,"payload_json":value.to_string(),
            "actor":"designer","purpose":"Edit selected padstack"
        }))
    };
    let refused = revise(&before_alias, &renamed).unwrap_err();
    assert!(
        refused.to_string().contains("shared by multiple pad uses"),
        "{refused}"
    );

    submit(
        json!({"action":"coalesce","request_id":Uuid::new_v4(),"actor":"designer",
        "purpose":"Consolidate","aliases":[pinned_alias]}),
    )
    .unwrap();
    let shared = head(&f, survivor);
    let footprint = head(&f, footprints[0]);
    let other = head(&f, footprints[1]);
    let read = |id| head_payload(&f.db, f.store, id).unwrap();
    let shared_payload = read(survivor);
    let first = read(footprints[0]);
    let second = read(footprints[1]);
    let pads = first["pads"].as_object().unwrap();
    let selected = pads.keys().next().unwrap();
    assert!(pads.len() > 1);
    assert!(pads.values().all(|pad| pad["padstack"] == json!(survivor)));
    assert!(
        second["pads"]
            .as_object()
            .unwrap()
            .values()
            .any(|pad| pad["padstack"] == json!(survivor))
    );

    // The alternate is an ordinary available library definition. Its geometry
    // differs by one field, and the same content address is used by coalesce.
    let mut alternate = shared_payload.clone();
    alternate["aperture"]["rect"]["width_nm"] = json!(2_000_000);
    assert_ne!(shared_payload["aperture"], alternate["aperture"]);
    let (_, alternate_id) = content_identity(&alternate).unwrap();
    alternate["uuid"] = json!(alternate_id);
    create(&f.db, f.store, "padstack", &alternate);

    let definition = |asset: &AssetRevisionRef, kind: &str, fields: Value| {
        json!({
            "pool_path":"pool","kind":kind,"object_id":asset.asset_id,"fields":fields
        })
    };
    let preview = |base: &AssetRevisionRef, form: &Value| {
        submit(json!({
            "action":"preview_definition","base":base,"definition":form
        }))
    };
    let commit = |base: &AssetRevisionRef, form: &Value, digest: Value| {
        submit(json!({
            "action":"commit_definition","request_id":Uuid::new_v4(),"base":base,"definition":form,
            "expected_preview_digest":digest,"actor":"designer","purpose":"Change a pad"
        }))
    };
    let inspect = || request(&f.db, json!({"action":"inspect","store_id":f.store})).unwrap();
    let before_edit = inspect();
    let edit_shared = definition(
        &shared,
        "padstacks",
        json!({"aperture":alternate["aperture"]}),
    );
    let mut proposed = shared_payload.clone();
    proposed["aperture"] = alternate["aperture"].clone();
    for result in [
        preview(&shared, &edit_shared),
        commit(
            &shared,
            &edit_shared,
            json!(AssetDigest::blob(b"unavailable preview")),
        ),
        revise(&shared, &proposed),
    ] {
        let error = result.unwrap_err();
        assert!(
            error.to_string().contains("shared by multiple pad uses"),
            "{error}"
        );
    }
    let alias_form = definition(
        &before_alias,
        "padstacks",
        json!({"name":"Alter board alias"}),
    );
    for result in [
        preview(&before_alias, &alias_form),
        commit(
            &before_alias,
            &alias_form,
            json!(AssetDigest::blob(b"no preview")),
        ),
        revise(&before_alias, &renamed),
    ] {
        let error = result.unwrap_err();
        assert!(
            error.to_string().contains("retained board alias"),
            "{error}"
        );
    }
    assert_eq!(inspect(), before_edit);

    let scoped = definition(
        &footprint,
        "footprints",
        json!({"pads":{selected:{"padstack":alternate_id}}}),
    );
    let reviewed = preview(&footprint, &scoped).unwrap();
    let saved = commit(&footprint, &scoped, reviewed["preview_digest"].clone()).unwrap();
    let mut expected = first.clone();
    expected["pads"][selected]["padstack"] = json!(alternate_id);
    // Some native writers advance a payload-local revision counter.
    let verify_uses = || {
        assert_eq!(read(footprints[0])["pads"], expected["pads"]);
        assert_eq!(read(alternate_id)["aperture"], alternate["aperture"]);
        assert_eq!(head(&f, footprints[1]), other);
        assert_eq!(read(footprints[1]), second);
        assert_eq!(head(&f, survivor), shared);
        assert_eq!(read(survivor), shared_payload);
        assert_eq!(head(&f, pinned_alias), before_alias);
        assert_eq!(
            request(
                &f.db,
                json!({"action":"get","store_id":f.store,"asset":before_alias})
            )
            .unwrap()["payload_json"],
            alias_raw
        );
    };
    verify_uses();
    let history = |action| {
        submit(json!({"action":action,"request_id":Uuid::new_v4(),"transaction_id":saved["transaction_id"]})).unwrap()
    };
    history("undo");
    assert_eq!(head(&f, footprints[0]), footprint);
    assert_eq!(read(footprints[0]), first);
    history("redo");
    verify_uses();

    // A retained historical version of the footprint also references this
    // alternate after another edit. Only its current slot counts.
    let current_footprint = head(&f, footprints[0]);
    let name = definition(
        &current_footprint,
        "footprints",
        json!({"name":"Updated land pattern"}),
    );
    let previewed = preview(&current_footprint, &name).unwrap();
    commit(
        &current_footprint,
        &name,
        previewed["preview_digest"].clone(),
    )
    .unwrap();
    let alternate_base = head(&f, alternate_id);
    let mut single_use = read(alternate_id);
    single_use["name"] = json!("Selected pad alternate");
    revise(&alternate_base, &single_use).unwrap();
    assert_eq!(read(alternate_id)["name"], "Selected pad alternate");
}

#[test]
fn legacy_coalesce_alias_request_only_protects_an_existing_padstack() {
    let (f, _, real, _) = seed();
    let later = Uuid::new_v4();
    let command = Uuid::new_v4();
    request(&f.db, json!({
        "action":"coalesce","store_id":f.store,"expected_generation":generation_of(&f.db,f.store),
        "request_id":command,"actor":"designer","purpose":"Preserve board","aliases":[real]
    })).unwrap();

    // Older stores retained the unchecked request and no certified alias list.
    // Reproduce that receipt with one real identity and a not-yet-created UUID.
    let conn = open(&f.db, f.store, true).unwrap();
    let command = command.to_string();
    let raw: String = conn
        .query_row(
            "SELECT request FROM workspace_transactions WHERE transaction_uuid=?1",
            [&command],
            |row| row.get(0),
        )
        .unwrap();
    let mut legacy: Value = serde_json::from_str(&raw).unwrap();
    legacy["aliases"] = json!([real, later]);
    conn.execute(
        "UPDATE workspace_transactions SET request=?2, request_hash=?3,
        result=json_remove(result,'$.coalesce_aliases','$.coalesce') WHERE transaction_uuid=?1",
        rusqlite::params![
            command,
            legacy.to_string(),
            writer::request_hash(&legacy).unwrap().as_str()
        ],
    )
    .unwrap();
    drop(conn);
    let mut new_pad = baseline("padstacks");
    new_pad["uuid"] = json!(later);
    create(&f.db, f.store, "padstack", &new_pad);
    let rename = |id| {
        let mut payload = head_payload(&f.db, f.store, id).unwrap();
        payload["name"] = json!("Renamed land");
        request(
            &f.db,
            json!({"action":"revise","request_id":Uuid::new_v4(),"store_id":f.store,
            "expected_generation":generation_of(&f.db,f.store),"base":head(&f,id),
            "payload_json":payload.to_string(),"actor":"designer","purpose":"Rename land"}),
        )
    };
    let before = generation_of(&f.db, f.store);
    let error = rename(real).unwrap_err();
    assert!(
        error.to_string().contains("retained board alias"),
        "{error}"
    );
    assert_eq!(generation_of(&f.db, f.store), before);
    rename(later).unwrap();
    assert_eq!(
        head_payload(&f.db, f.store, later).unwrap()["name"],
        "Renamed land"
    );
}
