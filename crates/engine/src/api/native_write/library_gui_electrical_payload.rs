//! Shared sparse electrical payload changes, independent of native/SQL sources.
use super::*;

pub(crate) fn apply(
    request: &LibraryDefinitionRequest,
    previous: &Value,
    object: &mut Value,
    removals: &HashSet<Uuid>,
    pin_removals: &HashSet<Uuid>,
    anchor_basis: Option<&(Uuid, Value)>,
) -> Result<HashSet<Uuid>, EngineError> {
    let graphic_edit = request.kind == "symbols"
        && [
            "line_edits",
            "line_removals",
            "line_additions",
            "rect_edits",
            "rect_removals",
            "graphic_additions",
            "text_edits",
            "text_removals",
            "polygon_edits",
            "circle_edits",
            "circle_removals",
            "arc_edits",
            "arc_removals",
        ]
        .iter()
        .any(|k| request.fields.contains_key(*k));
    let field_edit = request.kind == "symbols"
        && symbol_fields::KEYS
            .iter()
            .any(|k| request.fields.contains_key(*k));
    let anchor_designator_edit =
        request.kind == "symbols" && request.fields.contains_key(anchor_designator::KEY);
    let anchor_relink = request.kind == "symbols" && request.fields.contains_key("anchor_relinks");
    for (key, value) in &request.fields {
        match (request.kind.as_str(), key.as_str()) {
            (_, "name") => {
                let name = value
                    .as_str()
                    .filter(|s| !s.trim().is_empty())
                    .ok_or_else(|| refusal("Library name must be non-empty"))?;
                object["name"] = json!(name);
            }
            ("units", "pins") => {
                let mut edited = value.clone();
                if let (Some(before), Some(after)) =
                    (previous["pins"].as_object(), edited.as_object_mut())
                {
                    for (key, raw) in before.iter().filter(|(key, _)| {
                        key.parse::<Uuid>()
                            .ok()
                            .is_some_and(|id| pin_removals.contains(&id))
                    }) {
                        if let Some(pending) = after.get(key) {
                            if without_fields(pending, &["name", "direction", "electrical_type"])
                                != without_fields(raw, &["name", "direction", "electrical_type"])
                            {
                                return Err(refusal(
                                    "Removed pin still requires its original identity and raw metadata",
                                ));
                            }
                            after.insert(key.clone(), raw.clone());
                        }
                    }
                }
                validate_pins(&object["pins"], &edited)?;
                object["pins"] = edited;
            }
            ("units", "pin_additions" | "pin_removals" | pin_metadata::KEY) => {} // Compose after metadata.
            (
                "symbols",
                "line_edits" | "line_removals" | "line_additions" | "rect_edits" | "rect_removals"
                | "graphic_additions" | "text_edits" | "text_removals" | "polygon_edits"
                | "circle_edits" | "circle_removals" | "arc_edits" | "arc_removals",
            ) => {}
            ("symbols", key) if symbol_fields::KEYS.contains(&key) => {}
            ("symbols", "drawings") => {
                validate_rectangle(&object["drawings"], value)?;
                object["drawings"] = value.clone();
            }
            (
                "symbols",
                "anchor_additions" | "anchor_removals" | "anchor_relinks" | anchor_designator::KEY,
            ) => {} // Compose after poses.
            ("symbols", "pin_anchors") => {
                let mut posed = value.clone();
                if let (Some(before), Some(after)) =
                    (previous["pin_anchors"].as_array(), posed.as_array_mut())
                {
                    if before.len() == after.len() {
                        for (old, new) in before.iter().zip(after) {
                            let removed = old["pin"]
                                .as_str()
                                .and_then(|s| s.parse::<Uuid>().ok())
                                .is_some_and(|id| removals.contains(&id));
                            // Explicit removal discards only this row's pending pose.
                            if removed && old.get("pin") == new.get("pin") {
                                *new = old.clone();
                            }
                        }
                    }
                }
                validate_anchors(&object["pin_anchors"], &posed)?;
                object["pin_anchors"] = posed;
            }
            _ => {
                return Err(refusal("Unsupported saved Unit or Symbol edit"));
            }
        }
    }
    if graphic_edit {
        graphics::apply(request, previous, object)?;
    }
    if field_edit {
        symbol_fields::apply(request, previous, object)?;
    }
    if anchor_designator_edit {
        anchor_designator::apply(request, previous, object, &removals)?;
    }
    let mut references = HashSet::new();
    if let Some((unit, raw_unit)) = anchor_basis {
        if anchor_relink {
            references.extend(anchor_relinks::apply(
                request, previous, object, &removals, raw_unit,
            )?);
        }
        references.extend(edit_anchors(request, object, &removals, *unit, raw_unit)?);
    }
    if request.kind == "symbols" {
        crate::pool::pin_numbers::validate_drawing_edit(Some(previous), object)?;
    }
    Ok(references)
}

/// SQL has no placed-project users to mutate. The shared field transforms run
/// here; the engine then validates the complete affected library graph before
/// sealing a revision. Native placed-history guards stay in the native adapter.
pub(crate) fn sql(
    request: &LibraryDefinitionRequest,
    previous: Value,
    unit: Option<Value>,
    mut id_used: impl FnMut(Uuid) -> Result<bool, EngineError>,
) -> Result<Value, EngineError> {
    let mut object = previous.clone();
    let pin_remove = request.kind == "units" && request.fields.contains_key("pin_removals");
    let pin_removals = if pin_remove {
        unit_pin_usage::removals_with_ownership(request, &previous, |id| {
            previous["pins"]
                .get(id.to_string())
                .is_some_and(|pin| pin["uuid"] == json!(id))
        })?
    } else {
        HashSet::new()
    };
    let removals = if request.kind == "symbols" && request.fields.contains_key("anchor_removals") {
        anchor_removals(request, &previous)?
    } else {
        HashSet::new()
    };
    let needs_unit = request.kind == "symbols"
        && ["anchor_additions", "anchor_removals", "anchor_relinks"]
            .iter()
            .any(|key| request.fields.contains_key(*key));
    let basis = if needs_unit {
        let id: Uuid = serde_json::from_value(previous["unit"].clone())?;
        let raw = unit.ok_or_else(|| refusal("Selected Symbol Unit is unavailable"))?;
        if raw["uuid"] != json!(id) {
            return Err(refusal("Selected Symbol Unit differs from captured source"));
        }
        Some((id, raw))
    } else {
        None
    };
    apply(
        request,
        &previous,
        &mut object,
        &removals,
        &pin_removals,
        basis.as_ref(),
    )?;
    if request.kind == "units" && request.fields.contains_key(pin_metadata::KEY) {
        pin_metadata::apply_qualified(request, &previous, &mut object, &pin_removals, |id| {
            previous["pins"]
                .get(id.to_string())
                .is_some_and(|pin| pin["uuid"] == json!(id))
        })?;
    }
    if pin_remove {
        object["pins"]
            .as_object_mut()
            .ok_or_else(|| refusal("Unit pins are not an object"))?
            .retain(|key, _| {
                key.parse::<Uuid>()
                    .ok()
                    .is_none_or(|id| !pin_removals.contains(&id))
            });
    }
    if request.kind == "units" && request.fields.contains_key("pin_additions") {
        add_pins_qualified(
            request,
            &mut object,
            |id| {
                previous["pins"]
                    .get(id.to_string())
                    .is_some_and(|pin| pin["uuid"] == json!(id))
            },
            &mut id_used,
        )?;
    }
    match request.kind.as_str() {
        "units" => {
            let _: crate::pool::Unit = serde_json::from_value(object.clone())?;
        }
        "symbols" => {
            let _: crate::pool::Symbol = serde_json::from_value(object.clone())?;
        }
        _ => return Err(refusal("Expected Unit or Symbol payload edit")),
    }
    Ok(object)
}
