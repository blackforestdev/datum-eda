//! Saved designator text and explicit clear compose with the existing anchor draft.
use super::*;
fn set(d: &mut LibraryDraft, key: &str, value: &str) {
    d.focused = d.fields.iter().position(|f| f.key == key).unwrap();
    d.change(value.into());
}
fn select(d: &mut LibraryDraft, pin: Uuid) {
    let index = d
        .electrical
        .anchors
        .keys()
        .position(|key| key.parse::<Uuid>().ok() == Some(pin))
        .unwrap();
    d.switch_anchor(Some(index), false).unwrap();
}
fn fixture(available: bool) -> (LibraryDraft, Value, [Uuid; 3]) {
    let a: Uuid = "00000000-0000-1000-8000-000000000001".parse().unwrap();
    let [b, c, unit, symbol] = std::array::from_fn(|_| Uuid::new_v4());
    let logical = LibraryEntry {
        id: unit,
        kind: "units".into(),
        name: "Logical".into(),
        source_path: format!("pool/units/{unit}.json"),
        revision: Some(0),
        raw: json!({"uuid":unit,"pins":{a.simple().to_string():{"uuid":a,"name":if available {"Input"} else {""}},b.to_string():{"uuid":b,"name":"Output"},c.to_string():{"uuid":c,"name":"Supply"}}}),
        warning: None,
    };
    let raw = json!({"uuid":symbol,"unit":unit,"name":"Saved","drawings":[],"custom":[3,1],"pin_anchors":[
        {"pin":b,"number":"P-7","position":{"x":2000000,"y":0},"style":{"orientation":"Left","length_nm":1000000,"custom":true}},
        {"pin":a.simple().to_string(),"position":{"x":-2000000,"y":0,"custom":true},"orientation":"Right","length_nm":1000000,"custom":[3,1]}]});
    let entry = LibraryEntry {
        id: symbol,
        kind: "symbols".into(),
        name: "Saved".into(),
        source_path: format!("pool/symbols/{symbol}.json"),
        revision: Some(0),
        raw: raw.clone(),
        warning: None,
    };
    let browser = LibraryBrowser {
        entries: vec![logical, entry.clone()],
        ..Default::default()
    };
    let draft =
        LibraryDraft::begin(&browser, Some(&entry), "symbols", "captured".into(), None).unwrap();
    (draft, raw, [a, b, c])
}

#[test]
fn saved_anchor_number_is_read_only_and_can_be_cleared() {
    let (mut draft, raw, [a, b, _]) = fixture(true);
    select(&mut draft, a);
    assert!(!draft.has_anchor_designator_control());
    assert!(!draft.fields.iter().any(|f| f.key == "anchor_designator"));
    set(&mut draft, "anchor_x", "-3mm");
    assert!(
        !draft
            .request()
            .unwrap()
            .fields
            .contains_key("anchor_designators")
    );
    select(&mut draft, b);
    assert_eq!(draft.anchor_designator(), Some("P-7"));
    draft.clear_anchor_designator().unwrap();
    let f = draft.request().unwrap().fields;
    assert_eq!(
        f["anchor_designators"],
        json!([{"index":0,"previous":raw["pin_anchors"][0],"number":null}])
    );
}
