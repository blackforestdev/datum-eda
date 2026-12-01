//! Recover discarded KiCad Reference bindings on a disposable projection.
//! A materialized board row, its placement receipt and exact source must agree.
use super::*;
use crate::substrate::{
    DesignModel,
    component_pad_source::{PinnedPadLibrarySource, placement_producer},
    library_asset_resolver::placement_text::References,
};

pub(super) fn project(model: &DesignModel, board: &mut Value) -> Result<(), EngineError> {
    if model.project.schema_version != Some(2) {
        return Ok(());
    }
    let Some(packages) = board["packages"].as_object() else {
        return Ok(());
    };
    let mut replacements = Vec::new();
    let mut references = None;
    let mut stackup = None;
    for (key, pkg) in packages {
        let Some(rows) = board["component_silkscreen_texts"][key].as_array() else {
            continue;
        };
        if !rows.iter().any(|r| unbound_template(r)) {
            continue;
        }
        let Ok(component) = Uuid::parse_str(key) else {
            continue;
        };
        let Ok(Some(producer)) = placement_producer(model, component) else {
            continue;
        };
        let Some(raw_pin) = producer.pointer("/pad_source_transition/target_land_pattern") else {
            continue;
        };
        if raw_pin["object_id"] == producer["pad_source_transition"]["target_package"]["object_id"]
        {
            continue;
        }
        let Ok(pin) = serde_json::from_value::<PinnedPadLibrarySource>(raw_pin.clone()) else {
            continue;
        };
        let Some(original) = producer["component_silkscreen_texts"].as_array() else {
            continue;
        };
        let evidence = match references.as_mut() {
            Some(cache) => cache,
            None => {
                let Ok(cache) = References::new(model) else {
                    return Ok(());
                };
                references.insert(cache)
            }
        }
        .texts(model, &pin);
        if evidence.is_empty() {
            continue;
        }
        let layers: &Stackup = match stackup.as_mut() {
            Some(stack) => stack,
            None => {
                let Ok(stack) = serde_json::from_value(board["stackup"].clone()) else {
                    return Ok(());
                };
                stackup.insert(stack)
            }
        };
        let Ok(placement) = serde_json::from_value::<PlacedPackage>(pkg.clone()) else {
            continue;
        };
        for (index, row) in rows.iter().enumerate() {
            if unbound_template(row)
                && original.iter().filter(|r| *r == row).count() == 1
                && rows.iter().filter(|r| *r == row).count() == 1
                && reference_matches(row, evidence, layers, &placement)?
            {
                replacements.push((key.clone(), index, placement.reference.clone()));
            }
        }
    }
    for (key, index, reference) in replacements {
        board["component_silkscreen_texts"][key][index]["text"] = Value::String(reference);
    }
    Ok(())
}

fn unbound_template(row: &Value) -> bool {
    row.get("source_style").is_none() && row.get("text").and_then(Value::as_str) == Some("REF**")
}

fn reference_matches(
    row: &Value,
    evidence: &[Primitive],
    stack: &Stackup,
    placement: &PlacedPackage,
) -> Result<bool, EngineError> {
    for p in evidence {
        let Primitive::Text {
            text,
            position,
            rotation,
            options,
        } = p
        else {
            continue;
        };
        if row["text"].as_str() != Some(text.as_str())
            || row["position"] != serde_json::to_value(position)?
            || row["rotation"].as_i64() != Some(i64::from(*rotation))
        {
            continue;
        }
        let Some(layer) = row["layer"].as_i64().and_then(|v| i32::try_from(v).ok()) else {
            continue;
        };
        if options
            .resolve_layer(&stack.layers, placement.layer, layer)
            .ok()
            == Some(layer)
        {
            return Ok(true);
        }
    }
    Ok(false)
}
