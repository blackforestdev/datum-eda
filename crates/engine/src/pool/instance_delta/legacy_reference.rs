//! Recover discarded KiCad Reference bindings from a placement's exact source.
//! Never infer authority from displayed strings, array order, or design overrides.
use super::*;
use crate::substrate::{
    DesignModel, Operation,
    component_pad_source::{PinnedPadLibrarySource, placement_producer},
    library_asset_resolver::placement_text::References,
};

pub(super) struct Binding {
    pub footprint: Uuid,
    pub element: Uuid,
    pub position: Point,
    pub rotation: i32,
    layer: i32,
    index: usize,
}

pub(super) fn bindings(
    model: &DesignModel,
    board: &Value,
    part: &PlacedPackage,
    stack: &Stackup,
    references: &mut Option<References<'_>>,
) -> Result<Vec<Binding>, EngineError> {
    let key = part.uuid.to_string();
    let mut found = Vec::new();
    let Some(rows) = board["component_silkscreen_texts"][&key].as_array() else {
        return Ok(found);
    };
    if model.project.schema_version != Some(2) || !rows.iter().any(unbound_template) {
        return Ok(found);
    }
    let Ok(Some(producer)) = placement_producer(model, part.uuid) else {
        return Ok(found);
    };
    let transition = &producer["pad_source_transition"];
    if transition["target_land_pattern"]["object_id"] == transition["target_package"]["object_id"] {
        return Ok(found);
    }
    let Ok(pin) =
        serde_json::from_value::<PinnedPadLibrarySource>(transition["target_land_pattern"].clone())
    else {
        return Ok(found);
    };
    let Some(original) = producer["component_silkscreen_texts"].as_array() else {
        return Ok(found);
    };
    let Some(cache) = references.as_mut() else {
        return Ok(found);
    };
    let evidence = cache.texts(model, &pin);
    if evidence.is_empty() {
        return Ok(found);
    }
    // The board rows remain in their as-materialized face even when a package
    // is flipped. Authenticate that face against the producing placement.
    let Some(birth_layer) = materialization_layer(model, part, producer) else {
        return Ok(found);
    };
    for (index, row) in rows.iter().enumerate() {
        if !unbound_template(row)
            || original.iter().filter(|r| *r == row).count() != 1
            || rows.iter().filter(|r| *r == row).count() != 1
        {
            continue;
        }
        let Some(layer) = row["layer"].as_i64().and_then(|v| i32::try_from(v).ok()) else {
            continue;
        };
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
            let Some(element) = options.uuid else {
                continue;
            };
            if row["text"].as_str() != Some(text)
                || row["position"] != serde_json::to_value(position)?
                || row["rotation"].as_i64() != Some(i64::from(*rotation))
                || options
                    .resolve_layer(&stack.layers, birth_layer, layer)
                    .ok()
                    != Some(layer)
            {
                continue;
            }
            if let Ok(layer) = options.resolve_layer(&stack.layers, part.layer, layer) {
                found.push(Binding {
                    index,
                    footprint: pin.object_id,
                    element,
                    position: *position,
                    rotation: *rotation,
                    layer,
                });
            }
        }
    }
    Ok(found)
}

fn materialization_layer(
    model: &DesignModel,
    part: &PlacedPackage,
    producer: &Value,
) -> Option<i32> {
    let history = model
        .journal
        .get(..model.journal_cursor.applied_transaction_count)?;
    materialization_layer_in(history, part, producer)
}

fn materialization_layer_in(
    history: &[crate::substrate::TransactionRecord],
    part: &PlacedPackage,
    producer: &Value,
) -> Option<i32> {
    let layer_edit = |op: &Operation| match op {
        Operation::SetComponentSide { package_id, layer }
        | Operation::SetBoardPackageLayer { package_id, layer }
            if *package_id == part.uuid =>
        {
            Some(*layer)
        }
        _ => None,
    };
    // An inherited placement may precede the journal. Its first face edit
    // records the old face in its inverse. Replaying later edits (including
    // compensations) gives the face at each replacement within a batch.
    let mut face = history
        .iter()
        .find(|tx| tx.operations.iter().any(|op| layer_edit(op).is_some()))
        .and_then(|tx| tx.inverse_operations.iter().rev().find_map(layer_edit))
        .unwrap_or(part.layer);
    for op in history.iter().flat_map(|tx| &tx.operations) {
        if let Some(layer) = layer_edit(op) {
            face = layer;
        }
        match op {
            Operation::CreateBoardPackage {
                package_id,
                package,
                materialized,
            } if *package_id == part.uuid => {
                face = i32::try_from(package["layer"].as_i64()?).ok()?;
                if std::ptr::eq(materialized, producer) {
                    return Some(face);
                }
            }
            Operation::SetBoardPackagePackage {
                package_id,
                materialized,
                ..
            } if *package_id == part.uuid && std::ptr::eq(materialized, producer) => {
                return Some(face);
            }
            _ => {}
        }
    }
    None
}

pub(super) fn overlays(
    model: &DesignModel,
    board: &Value,
) -> Result<Vec<(String, Value, Value)>, EngineError> {
    if model.project.schema_version != Some(2) {
        return Ok(Vec::new());
    }
    let Some(packages) = board["packages"].as_object() else {
        return Ok(Vec::new());
    };
    let mut replacements = Vec::new();
    let mut references = None;
    let mut stackup = None;
    for (key, pkg) in packages {
        if !board["component_silkscreen_texts"][key]
            .as_array()
            .is_some_and(|r| r.iter().any(unbound_template))
        {
            continue;
        }
        let stack: &Stackup = match stackup.as_mut() {
            Some(stack) => stack,
            None => {
                let Ok(stack) = serde_json::from_value(board["stackup"].clone()) else {
                    return Ok(Vec::new());
                };
                stackup.insert(stack)
            }
        };
        if references.is_none() {
            references = References::new(model).ok();
        }
        let Ok(part) = serde_json::from_value::<PlacedPackage>(pkg.clone()) else {
            continue;
        };
        let changes = selected(pkg)?;
        for b in bindings(model, board, &part, stack, &mut references)? {
            let (position, rotation) = match changes.get(&b.element) {
                Some(ElementDelta {
                    footprint,
                    edit:
                        ElementEdit::RecoveredReferencePosition {
                            local_position,
                            rotation,
                        },
                }) if *footprint == b.footprint => (
                    local_position.unwrap_or(b.position),
                    rotation.unwrap_or(b.rotation),
                ),
                _ => (b.position, b.rotation),
            };
            let mut row = board["component_silkscreen_texts"][key][b.index].clone();
            row["text"] = Value::String(part.reference.clone());
            row["position"] = serde_json::to_value(position)?;
            row["rotation"] = Value::from(rotation);
            row["layer"] = Value::from(b.layer);
            row["placed_reference_element"] = serde_json::to_value(b.element)?;
            replacements.push((
                key.clone(),
                board["component_silkscreen_texts"][key][b.index].clone(),
                row,
            ));
        }
    }
    Ok(replacements)
}

fn unbound_template(row: &Value) -> bool {
    row.get("source_style").is_none() && row.get("text").and_then(Value::as_str) == Some("REF**")
}
