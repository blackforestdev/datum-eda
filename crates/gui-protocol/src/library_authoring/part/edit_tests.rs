use super::*;

#[test]
fn saved_part_exposes_metadata_and_default_footprint_with_changed_fields_only() {
    let (id, entity, package) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let mut raw = eda_engine::api::native_write::library::pool_part_payload(
        id,
        entity,
        package,
        "PN-1",
        "Designer",
        "Original value",
        "Description",
        "",
        "Unknown",
    );
    raw["tags"] = json!(["z", "a", "z"]);
    raw["custom"] = json!([3, 1]);
    let e = LibraryEntry {
        id,
        kind: "parts".into(),
        name: "Designer PN-1".into(),
        source_path: format!("pool/parts/{id}.json"),
        revision: Some(0),
        raw: raw.clone(),
        warning: None,
    };
    let mut d = LibraryDraft::begin(
        &LibraryBrowser::default(),
        Some(&e),
        "parts",
        "basis".into(),
        None,
    )
    .unwrap();
    assert_eq!(
        d.fields.iter().map(|f| f.key).collect::<Vec<_>>(),
        [
            "name",
            "manufacturer",
            "mpn",
            "value",
            "description",
            "datasheet",
            "tags",
            "qualification_state",
            "preference_rank",
            "deprecated_preference",
            "condition_subject",
            "condition_comparison",
            "condition_value",
            "condition_unit",
            "condition_note",
            "part_entity",
            "part_package",
            "part_footprint",
            "part_map"
        ]
    );
    for field in &d.fields {
        assert_eq!(
            field.selector,
            field.key.starts_with("part_")
                || matches!(
                    field.key,
                    "qualification_state" | "deprecated_preference" | "condition_comparison"
                ),
            "{}",
            field.key
        );
    }
    assert_eq!(d.part.original.as_ref(), Some(&raw));
    assert_eq!(d.value("tags"), "z, a, z");
    assert!(d.request().unwrap().fields.is_empty());
    d.focused = d.fields.iter().position(|f| f.key == "value").unwrap();
    d.change("Corrected value".into());
    assert_eq!(
        d.request().unwrap().fields,
        *json!({"value":"Corrected value"}).as_object().unwrap()
    );
    assert_eq!(d.part.original.as_ref(), Some(&raw));
    d.focused = d
        .fields
        .iter()
        .position(|f| f.key == "manufacturer")
        .unwrap();
    d.change("".into());
    assert!(d.request().is_err());
}

#[test]
fn saved_part_entity_is_explicit_unique_and_preserves_unedited_raw_declaration() {
    let (mut browser, mut saved, _, _, _, _) = map_draft_fixture(2);
    let original: Uuid = saved.raw["entity"].as_str().unwrap().parse().unwrap();
    saved.raw["entity"] = json!(original.simple().to_string());
    let replacement = Uuid::new_v4();
    browser.entries.push(LibraryEntry {
        id: replacement,
        kind: "entities".into(),
        name: "Replacement logic".into(),
        source_path: format!("pool/entities/{replacement}.json"),
        revision: Some(7),
        raw: json!({}),
        warning: None,
    });
    let mut d = LibraryDraft::begin(&browser, Some(&saved), "parts", "basis".into(), None).unwrap();
    assert_eq!(d.value("part_entity"), original.to_string());
    assert!(d.fields.iter().any(|f| f.key == "part_package"));
    assert!(d.request().unwrap().fields.is_empty());
    change_part(&mut d, "description", "Metadata only".into());
    assert_eq!(
        d.request().unwrap().fields,
        *json!({"description":"Metadata only"}).as_object().unwrap()
    );
    change_part(&mut d, "part_entity", replacement.to_string());
    assert_eq!(
        d.request().unwrap().fields,
        *json!({"description":"Metadata only","entity":replacement})
            .as_object()
            .unwrap()
    );
    assert_eq!(d.part.original.as_ref(), Some(&saved.raw));
    let mut alias = browser.entries.last().unwrap().clone();
    alias.name = "Ambiguous replacement".into();
    browser.entries.push(alias);
    let mut d = LibraryDraft::begin(&browser, Some(&saved), "parts", "basis".into(), None).unwrap();
    change_part(&mut d, "part_entity", replacement.to_string());
    assert!(d.request().is_err());
    change_part(&mut d, "part_entity", String::new());
    assert!(d.request().is_err());
    change_part(&mut d, "part_entity", original.to_string());
    assert!(
        d.request().is_err(),
        "unavailable declared source is visible but cannot be explicitly resubmitted"
    );
}

#[test]
fn saved_entity_choice_keeps_incompatible_map_visible_until_explicit_correction() {
    use eda_engine::api::native_write::library;
    let (mut browser, saved, _, _, a, _) = map_draft_fixture(0);
    let entity: Uuid = saved.raw["entity"].as_str().unwrap().parse().unwrap();
    let (other, old_gate, new_gate, unit, symbol, pin, pad) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let entry = |kind: &str, id: Uuid, name: &str, raw: Value| LibraryEntry {
        id,
        kind: kind.into(),
        name: name.into(),
        raw,
        revision: Some(0),
        warning: None,
        source_path: format!("pool/{kind}/{id}.json"),
    };
    let mut logical = library::pool_unit_payload(unit, "Shared logical Unit", "");
    logical["pins"][pin.to_string()] =
        json!({"uuid":pin,"name":"P","direction":"Passive","swap_group":0,"alternates":[]});
    browser.entries.extend([
        entry("units", unit, "Shared Unit", logical),
        entry(
            "entities",
            entity,
            "Old logic",
            library::pool_entity_payload(entity, old_gate, unit, symbol, "Old logic", "U", "", "A"),
        ),
        entry(
            "entities",
            other,
            "New logic",
            library::pool_entity_payload(other, new_gate, unit, symbol, "New logic", "U", "", "A"),
        ),
    ]);
    browser.entries.iter_mut().find(|e| e.id == a).unwrap().raw["mappings"] =
        json!({pad.to_string():{"gate":old_gate,"pin":pin}});
    let mut d = LibraryDraft::begin(&browser, Some(&saved), "parts", "basis".into(), None).unwrap();
    change_part(&mut d, "part_entity", other.to_string());
    assert_eq!(d.value("part_map"), a.to_string());
    let field = d.fields.iter().find(|f| f.key == "part_map").unwrap();
    assert!(
        field
            .choices
            .iter()
            .any(|(id, label)| id == &a.to_string() && label.contains("incompatible"))
    );
    assert!(d.request().is_err());
    change_part(&mut d, "part_map", String::new());
    assert_eq!(
        d.request().unwrap().fields,
        *json!({"entity":other,"default_pin_pad_map":null})
            .as_object()
            .unwrap()
    );
    assert_eq!(d.part.original.as_ref(), Some(&saved.raw));
    // The engine still validates all retained Maps, including this now nondefault
    // map. A well-formed draft request is not a graph-admission certificate.
}

#[test]
fn saved_default_footprint_uses_fixed_package_and_preserves_untouched_optional_states() {
    let (id, entity, package, first, second, wrong) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let entry = |kind: &str, id: Uuid, name: &str, raw: Value| LibraryEntry {
        id,
        kind: kind.into(),
        name: name.into(),
        source_path: format!("pool/{kind}/{id}.json"),
        revision: Some(0),
        warning: None,
        raw,
    };
    let browser = LibraryBrowser {
        entries: vec![
            entry("footprints", first, "Land A", json!({"package":package})),
            entry("footprints", second, "Land B", json!({"package":package})),
            entry(
                "footprints",
                wrong,
                "Other Package land",
                json!({"package":Uuid::new_v4()}),
            ),
        ],
        ..Default::default()
    };
    for state in 0..4 {
        let mut raw = eda_engine::api::native_write::library::pool_part_payload(
            id, entity, package, "PN-1", "Designer", "Value", "", "", "Active",
        );
        raw["default_footprint"] = if state == 0 {
            json!(first)
        } else {
            Value::Null
        };
        if state == 3 {
            raw["default_footprint"] = json!(first.simple().to_string());
        }
        if state == 2 {
            raw.as_object_mut().unwrap().remove("default_footprint");
        }
        let saved = entry("parts", id, "PN-1", raw.clone());
        let mut d =
            LibraryDraft::begin(&browser, Some(&saved), "parts", "basis".into(), None).unwrap();
        assert!(d.request().unwrap().fields.is_empty());
        assert!(d.fields.iter().any(|f| f.key == "part_package"));
        let i = d
            .fields
            .iter()
            .position(|f| f.key == "part_footprint")
            .unwrap();
        assert_eq!(
            d.fields[i].text,
            if matches!(state, 0 | 3) {
                first.to_string()
            } else {
                String::new()
            }
        );
        assert_eq!(d.fields[i].choices.len(), 3);
        assert!(
            !d.fields[i]
                .choices
                .iter()
                .any(|(key, _)| key == &wrong.to_string())
        );
        d.focused = i;
        d.change(second.to_string());
        assert_eq!(
            d.request().unwrap().fields,
            *json!({"default_footprint":second}).as_object().unwrap()
        );
        d.change(String::new());
        assert_eq!(
            d.request().unwrap().fields,
            *json!({"default_footprint":null}).as_object().unwrap()
        );
        d.change(wrong.to_string());
        assert!(d.request().is_err());
        assert_eq!(d.part.original, Some(raw));
    }
}

#[test]
fn saved_unavailable_or_ambiguous_declared_footprint_stays_visible_and_requires_explicit_choice() {
    let (id, entity, package, footprint) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let mut raw = eda_engine::api::native_write::library::pool_part_payload(
        id, entity, package, "PN-1", "Designer", "Value", "", "", "Active",
    );
    raw["default_footprint"] = json!(footprint);
    let saved = LibraryEntry {
        id,
        kind: "parts".into(),
        name: "Saved".into(),
        source_path: format!("pool/parts/{id}.json"),
        revision: Some(0),
        warning: None,
        raw: raw.clone(),
    };
    let foot = LibraryEntry {
        id: footprint,
        kind: "footprints".into(),
        name: "Duplicate land".into(),
        source_path: format!("pool/footprints/{footprint}.json"),
        revision: Some(0),
        warning: None,
        raw: json!({"package":package}),
    };
    for entries in [vec![], vec![foot.clone(), foot.clone()]] {
        let browser = LibraryBrowser {
            entries,
            ..Default::default()
        };
        let mut d =
            LibraryDraft::begin(&browser, Some(&saved), "parts", "basis".into(), None).unwrap();
        let i = d
            .fields
            .iter()
            .position(|f| f.key == "part_footprint")
            .unwrap();
        assert_eq!(d.value("part_footprint"), footprint.to_string());
        assert!(
            d.fields[i]
                .choices
                .iter()
                .any(|(key, label)| key == &footprint.to_string() && label.contains("Unavailable"))
        );
        assert!(d.request().unwrap().fields.is_empty());
        d.refresh_part_footprints();
        assert_eq!(d.value("part_footprint"), footprint.to_string());
        d.focused = i;
        d.change(footprint.to_string());
        assert!(d.request().is_err());
        d.change(String::new());
        assert_eq!(
            d.request().unwrap().fields["default_footprint"],
            Value::Null
        );
        assert_eq!(d.part.original, Some(raw.clone()));
    }
}

fn map_draft_fixture(state: usize) -> (LibraryBrowser, LibraryEntry, Uuid, Uuid, Uuid, Uuid) {
    let (part, entity, pkg, fa, fb, a, b) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let entry = |kind: &str, id: Uuid, name: &str, raw: Value| LibraryEntry {
        id,
        kind: kind.into(),
        name: name.into(),
        source_path: format!("pool/{kind}/{id}.json"),
        revision: Some(0),
        warning: None,
        raw,
    };
    let mut raw = eda_engine::api::native_write::library::pool_part_payload(
        part, entity, pkg, "PN-1", "Designer", "Value", "", "", "Active",
    );
    raw["default_footprint"] = json!(fa.simple().to_string());
    raw["default_pin_pad_map"] = match state {
        0 => json!(a),
        3 => json!(a.simple().to_string()),
        _ => Value::Null,
    };
    if state == 2 {
        raw.as_object_mut().unwrap().remove("default_pin_pad_map");
    }
    raw["custom"] = json!([3, 1, 3]);
    raw["tags"] = json!(["z", "a", "z"]);
    let saved = entry("parts", part, "PN-1", raw);
    let browser = LibraryBrowser {
        entries: vec![
            saved.clone(),
            entry("footprints", fa, "Land A", json!({"package":pkg})),
            entry("footprints", fb, "Land B", json!({"package":pkg})),
            entry(
                "pin_pad_maps",
                a,
                "Map A",
                json!({"part":part,"footprint":fa}),
            ),
            entry(
                "pin_pad_maps",
                b,
                "Map B",
                json!({"part":part,"footprint":fb}),
            ),
            entry(
                "pin_pad_maps",
                Uuid::new_v4(),
                "Other Part Map",
                json!({"part":Uuid::new_v4(),"footprint":fa}),
            ),
        ],
        ..Default::default()
    };
    (browser, saved, fa, fb, a, b)
}
fn change_part(d: &mut LibraryDraft, key: &str, value: String) {
    d.focused = d.fields.iter().position(|f| f.key == key).unwrap();
    d.change(value);
}
#[test]
fn saved_map_choices_preserve_optional_raw_states_and_compose_without_autoclear() {
    for state in 0..4 {
        let (browser, saved, fa, fb, a, b) = map_draft_fixture(state);
        let mut d =
            LibraryDraft::begin(&browser, Some(&saved), "parts", "basis".into(), None).unwrap();
        assert_eq!(d.fields.iter().filter(|f| f.key == "part_map").count(), 1);
        assert!(
            d.fields
                .iter()
                .find(|field| field.key == "part_map")
                .unwrap()
                .selector
        );
        assert!(d.request().unwrap().fields.is_empty());
        assert_eq!(d.value("part_footprint"), fa.to_string());
        assert_eq!(
            d.value("part_map"),
            if matches!(state, 0 | 3) {
                a.to_string()
            } else {
                String::new()
            }
        );
        assert!(
            d.fields
                .iter()
                .find(|field| field.key == "part_map")
                .unwrap()
                .choices
                .iter()
                .any(|(id, label)| id == &a.to_string() && label.contains("Map A"))
        );
        assert!(
            !d.fields
                .iter()
                .find(|field| field.key == "part_map")
                .unwrap()
                .choices
                .iter()
                .any(|(id, _)| id == &b.to_string())
        );
        change_part(&mut d, "description", "Metadata only".into());
        assert_eq!(
            d.request().unwrap().fields,
            *json!({"description":"Metadata only"}).as_object().unwrap()
        );
        assert_eq!(d.part.original.as_ref(), Some(&saved.raw));
        change_part(&mut d, "part_footprint", fb.to_string());
        if matches!(state, 0 | 3) {
            assert_eq!(
                d.value("part_map"),
                a.to_string(),
                "Footprint choice must not author a Map clear"
            );
            assert!(
                d.fields
                    .iter()
                    .find(|field| field.key == "part_map")
                    .unwrap()
                    .choices
                    .iter()
                    .any(|(id, label)| id == &a.to_string() && label.contains("Unavailable"))
            );
            assert!(d.request().is_err());
        } else {
            assert_eq!(d.value("part_map"), "");
        }
        change_part(&mut d, "part_map", b.to_string());
        assert_eq!(d.value("part_footprint"), fb.to_string());
        assert_eq!(
            d.request().unwrap().fields,
            *json!({"description":"Metadata only","default_footprint":fb,"default_pin_pad_map":b})
                .as_object()
                .unwrap()
        );
        change_part(&mut d, "part_map", String::new());
        assert_eq!(
            d.value("part_footprint"),
            fb.to_string(),
            "Map clear must not restore or infer a Footprint"
        );
        assert_eq!(
            d.request().unwrap().fields["default_pin_pad_map"],
            Value::Null
        );
        assert_eq!(d.part.original.as_ref(), Some(&saved.raw));
        let mut clear =
            LibraryDraft::begin(&browser, Some(&saved), "parts", "basis".into(), None).unwrap();
        change_part(&mut clear, "part_map", String::new());
        assert_eq!(
            clear.request().unwrap().fields,
            *json!({"default_pin_pad_map":null}).as_object().unwrap()
        );
        assert_eq!(clear.part.original.as_ref(), Some(&saved.raw));
    }
}
#[test]
fn saved_map_without_default_footprint_never_infers_one_and_creation_has_no_map_selector() {
    let (browser, mut saved, _, _, _, b) = map_draft_fixture(1);
    saved
        .raw
        .as_object_mut()
        .unwrap()
        .remove("default_footprint");
    let mut d = LibraryDraft::begin(&browser, Some(&saved), "parts", "basis".into(), None).unwrap();
    assert!(
        d.fields
            .iter()
            .find(|field| field.key == "part_map")
            .unwrap()
            .choices
            .iter()
            .any(|(id, _)| id == &b.to_string())
    );
    change_part(&mut d, "part_map", b.to_string());
    assert_eq!(d.value("part_footprint"), "");
    assert_eq!(
        d.request().unwrap().fields,
        *json!({"default_pin_pad_map":b}).as_object().unwrap()
    );
    assert!(
        d.part
            .original
            .as_ref()
            .unwrap()
            .get("default_footprint")
            .is_none()
    );
    let create = LibraryDraft::begin(&browser, None, "parts", "basis".into(), None).unwrap();
    assert!(!create.fields.iter().any(|f| f.key == "part_map"));
}
#[test]
fn saved_unavailable_duplicate_or_foreign_map_declaration_is_not_silently_cleared() {
    let (browser, saved, _, _, a, b) = map_draft_fixture(0);
    for fault in 0..3 {
        let mut browser = browser.clone();
        if fault == 0 {
            browser.entries.retain(|e| e.id != a);
        }
        if fault == 1 {
            let copy = browser.entries.iter().find(|e| e.id == a).unwrap().clone();
            browser.entries.push(copy);
        }
        if fault == 2 {
            browser.entries.iter_mut().find(|e| e.id == a).unwrap().raw["part"] =
                json!(Uuid::new_v4());
        }
        let mut d =
            LibraryDraft::begin(&browser, Some(&saved), "parts", "basis".into(), None).unwrap();
        assert_eq!(d.value("part_map"), a.to_string());
        assert!(
            d.fields
                .iter()
                .find(|field| field.key == "part_map")
                .unwrap()
                .choices
                .iter()
                .any(|(id, label)| id == &a.to_string() && label.contains("Unavailable"))
        );
        assert!(d.request().unwrap().fields.is_empty());
        d.refresh_part_maps();
        assert_eq!(d.value("part_map"), a.to_string());
        change_part(&mut d, "part_map", a.to_string());
        assert!(d.request().is_err());
        change_part(&mut d, "part_map", b.to_string());
        assert!(
            d.request().is_err(),
            "a different declared Footprint still needs an explicit compatible pair"
        );
        change_part(&mut d, "part_map", String::new());
        assert_eq!(
            d.request().unwrap().fields,
            *json!({"default_pin_pad_map":null}).as_object().unwrap()
        );
        assert_eq!(d.part.original.as_ref(), Some(&saved.raw));
    }
}

#[test]
fn saved_package_choice_requires_explicit_compatible_footprint_and_preserves_raw() {
    let (mut browser, mut saved, _, fb, _, _) = map_draft_fixture(1);
    let package = Uuid::new_v4();
    let old: Uuid = serde_json::from_value(saved.raw["package"].clone()).unwrap();
    saved.raw["package"] = json!(old.simple().to_string());
    browser.entries.push(LibraryEntry {
        id: package,
        kind: "packages".into(),
        name: "Alternate package".into(),
        source_path: format!("pool/packages/{package}.json"),
        revision: Some(0),
        warning: None,
        raw: json!({"pads":{}}),
    });
    browser.entries.iter_mut().find(|e| e.id == fb).unwrap().raw["package"] = json!(package);
    let mut d = LibraryDraft::begin(&browser, Some(&saved), "parts", "basis".into(), None).unwrap();
    assert_eq!(d.value("part_package"), old.to_string());
    assert!(d.request().unwrap().fields.is_empty());
    change_part(&mut d, "part_package", package.to_string());
    assert!(
        d.fields
            .iter()
            .find(|f| f.key == "part_footprint")
            .unwrap()
            .choices
            .iter()
            .any(|(id, label)| id == d.value("part_footprint") && label.contains("Unavailable"))
    );
    assert!(d.request().is_err());
    change_part(&mut d, "part_footprint", fb.to_string());
    assert_eq!(
        d.request().unwrap().fields,
        *json!({"package":package,"default_footprint":fb})
            .as_object()
            .unwrap()
    );
    change_part(&mut d, "part_footprint", String::new());
    assert_eq!(
        d.request().unwrap().fields,
        *json!({"package":package,"default_footprint":null})
            .as_object()
            .unwrap()
    );
    assert_eq!(d.part.original.as_ref(), Some(&saved.raw));
    let duplicate = browser.entries.last().unwrap().clone();
    browser.entries.push(duplicate);
    let mut d = LibraryDraft::begin(&browser, Some(&saved), "parts", "basis".into(), None).unwrap();
    change_part(&mut d, "part_package", package.to_string());
    assert!(d.request().is_err());
}

#[test]
fn saved_package_footless_map_checks_candidate_pad_universe_without_inference() {
    let (mut browser, mut saved, _, _, a, _) = map_draft_fixture(0);
    saved
        .raw
        .as_object_mut()
        .unwrap()
        .remove("default_footprint");
    let (package, pad) = (Uuid::new_v4(), Uuid::new_v4());
    let map = browser.entries.iter_mut().find(|e| e.id == a).unwrap();
    map.raw["footprint"] = Value::Null;
    map.raw["mappings"] = json!({pad.to_string():{"gate":Uuid::new_v4(),"pin":Uuid::new_v4()}});
    browser.entries.push(LibraryEntry {
        id: package,
        kind: "packages".into(),
        name: "Other package".into(),
        source_path: format!("pool/packages/{package}.json"),
        revision: Some(0),
        warning: None,
        raw: json!({"pads":{pad.to_string():{}}}),
    });
    let mut d = LibraryDraft::begin(&browser, Some(&saved), "parts", "basis".into(), None).unwrap();
    change_part(&mut d, "part_package", package.to_string());
    assert_eq!(d.value("part_map"), a.to_string());
    assert_eq!(
        d.request().unwrap().fields,
        *json!({"package":package}).as_object().unwrap()
    );
    assert_eq!(d.value("part_footprint"), "");
    browser.entries.last_mut().unwrap().raw = json!({});
    let mut d = LibraryDraft::begin(&browser, Some(&saved), "parts", "basis".into(), None).unwrap();
    change_part(&mut d, "part_package", package.to_string());
    assert_eq!(d.value("part_map"), a.to_string());
    assert!(d.request().is_err());
    change_part(&mut d, "part_map", String::new());
    assert_eq!(
        d.request().unwrap().fields,
        *json!({"package":package,"default_pin_pad_map":null})
            .as_object()
            .unwrap()
    );
}
