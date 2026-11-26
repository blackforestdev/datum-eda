//! Construct an editor's JSON view while keeping out-of-range extension values in the raw document.
use super::invalid;
use crate::error::EngineError;
use serde_json::{Value, value::RawValue};
use std::collections::BTreeMap;

/// The native type must independently admit the original document before the
/// operational view is trusted. Extension members that cannot be represented
/// stay in the acquired bytes and are restored by the native edit encoder.
pub(crate) fn read(bytes: &[u8]) -> Result<Value, EngineError> {
    if let Ok(value) = serde_json::from_slice(bytes) {
        return Ok(value);
    }
    let raw: &RawValue = serde_json::from_slice(bytes)?;
    let view = member(raw, 0)?.ok_or_else(|| invalid("asset must be a JSON object"))?;
    let root: BTreeMap<String, &RawValue> = serde_json::from_str(raw.get())?;
    for key in [
        "uuid",
        "schema_version",
        "object_revision",
        "model_revision",
    ] {
        if root.contains_key(key) && view.get(key).is_none() {
            return Err(invalid("out-of-range asset identity, schema or revision"));
        }
    }
    Ok(view)
}

fn member(raw: &RawValue, depth: usize) -> Result<Option<Value>, EngineError> {
    if depth >= 128 {
        return Err(invalid("asset extension nesting exceeds JSON depth limit"));
    }
    if let Ok(value) = serde_json::from_str(raw.get()) {
        return Ok(Some(value));
    }
    let result = match raw.get().as_bytes().first() {
        Some(b'{') => {
            let members: BTreeMap<String, &RawValue> = serde_json::from_str(raw.get())?;
            let mut values = serde_json::Map::new();
            for (key, child) in members {
                if let Some(v) = member(child, depth + 1)? {
                    values.insert(key, v);
                }
            }
            Value::Object(values)
        }
        Some(b'[') => {
            let items: Vec<&RawValue> = serde_json::from_str(raw.get())?;
            let mut values = Vec::with_capacity(items.len());
            for item in items {
                let Some(v) = member(item, depth + 1)? else {
                    return Ok(None);
                };
                values.push(v);
            }
            Value::Array(values)
        }
        Some(b'-' | b'0'..=b'9') => return Ok(None),
        _ => return Err(invalid("invalid extension value")),
    };
    Ok(Some(result))
}

/// Read an acquired payload for display in a definition form. Save requests edit
/// named fields against the exact revision and never submit this view as authority.
pub fn library_editor_payload(raw: &str) -> Result<Value, EngineError> {
    super::payload_edit::validate_raw_payload(raw.as_bytes())?;
    read(raw.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library_assets::payload_edit::{encode_edit, same_payload};
    use serde_json::json;

    #[test]
    fn sparse_edit_preserves_an_opaque_array_and_decimal_at_their_original_keys() {
        let raw =
            br#"{"name":"A","literal":"1e400","arr":[1e400,"item"],"nested":{"x":-1e500,"i":1}}"#;
        let mut view = library_editor_payload(std::str::from_utf8(raw).unwrap()).unwrap();
        assert_eq!(view, json!({"name":"A","literal":"1e400","nested":{"i":1}}));
        view["name"] = json!("B");
        view["nested"]["i"] = json!(2);
        let result = encode_edit(raw, &view).unwrap();
        let expected =
            br#"{"name":"B","literal":"1e400","arr":[1e400,"item"],"nested":{"x":-1e500,"i":2}}"#;
        assert!(same_payload(result.as_bytes(), expected).unwrap());
        assert!(!same_payload(b"1e400", b"2e400").unwrap());
        assert!(library_editor_payload(r#"{"id":1e400,"id":2}"#).is_err());
        assert!(library_editor_payload(r#"{"schema_version":1e400}"#).is_err());
    }

    #[test]
    fn removing_a_container_with_an_unrepresentable_extension_is_refused() {
        let raw = br#"{"geometry":{"circle":{"diameter":100,"vendor":1e400}}}"#;
        assert!(
            encode_edit(
                raw,
                &json!({"geometry":{"rect":{"width":100,"height":100}}})
            )
            .is_err()
        );
    }

    #[test]
    fn deleting_an_opaque_occurrence_or_replacing_its_container_is_refused() {
        let polygon = br#"{"vertices":[{"x":0},{"x":1,"vendor":1e400},{"x":2},{"x":3}]}"#;
        assert!(encode_edit(polygon, &json!({"vertices":[{"x":0},{"x":2},{"x":3}]})).is_err());
        let raw = br#"{"policy":{"mask":null,"vendor":1e400}}"#;
        assert!(encode_edit(raw, &json!({"policy":null})).is_err());
    }
}
