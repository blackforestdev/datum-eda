//! Restrict geometry-only adoption to fields the placement projector understands.
use super::*;
use serde_json::{Map, json};

// Save any properties a typed projection did not consume, including their
// array indices. A future property must still participate in adoption equality.
fn residual(raw: &Value, projected: &Value) -> Option<Value> {
    match (raw, projected) {
        (Value::Object(actual), Value::Object(known)) => {
            let fields: Map<_, _> = actual
                .iter()
                .filter_map(|(key, v)| {
                    let extra = match known.get(key) {
                        Some(k) => residual(v, k),
                        None => Some(v.clone()),
                    };
                    extra.map(|e| (key.clone(), e))
                })
                .collect();
            (!fields.is_empty()).then_some(Value::Object(fields))
        }
        (Value::Array(actual), Value::Array(known)) => {
            let mut extras = Map::new();
            for (i, v) in actual.iter().enumerate() {
                let extra = match known.get(i) {
                    Some(k) => residual(v, k),
                    None => Some(v.clone()),
                };
                if let Some(extra) = extra {
                    extras.insert(i.to_string(), extra);
                }
            }
            (!extras.is_empty()).then_some(Value::Object(extras))
        }
        _ if raw == projected => None,
        _ => Some(raw.clone()),
    }
}

pub(crate) fn retain_non_element_changes(raw: &mut Map<String, Value>) -> Result<(), EngineError> {
    for key in ["drawings", "silkscreen", "fab", "assembly", "mechanical"] {
        let Some(collection) = raw.get_mut(key) else {
            continue;
        };
        let rows = collection
            .as_array_mut()
            .ok_or_else(|| invalid("Invalid footprint geometry collection"))?;
        let mut retained = Vec::new();
        for row in rows.drain(..) {
            let (id, projection) = if key == "drawings" {
                // A historical courtyard stroke is part of the frozen source.
                // Comparing its complete JSON keeps geometry-only review from
                // granting any change to that boundary as an element edit.
                if crate::pool::courtyard::legacy::retired_face(&row).is_some() {
                    retained.push(row);
                    continue;
                }
                let drawing: FootprintDrawing = serde_json::from_value(row.clone())?;
                (drawing.uuid, serde_json::to_value(drawing)?)
            } else if let Some(text) = row.get("Text").filter(|v| v.get("uuid").is_some()) {
                let options: super::super::footprint_annotation::TextOptions =
                    serde_json::from_value(text.clone())?;
                let Some(id) = options.uuid else {
                    return Err(invalid("Text occurrence has no identity"));
                };
                let position: Point = serde_json::from_value(text["position"].clone())?;
                let mut projection = serde_json::to_value(options)?;
                projection["position"] = serde_json::to_value(position)?;
                projection["text"] = text["text"].clone();
                projection["rotation"] = text["rotation"].clone();
                (id, json!({"Text":projection}))
            } else {
                retained.push(row);
                continue;
            };
            if id.is_nil() {
                return Err(invalid("Nil element identity"));
            }
            if let Some(extra) = residual(&row, &projection) {
                retained.push(json!({"uuid":id,"retained":extra}));
            }
        }
        *rows = retained;
        if rows.is_empty() && key == "drawings" {
            raw.remove(key);
        }
    }
    Ok(())
}
