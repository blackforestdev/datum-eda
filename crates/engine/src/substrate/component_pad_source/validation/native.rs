//! Authenticate frozen physical features and resolve local pour keepouts on the board.
use super::*;
pub(crate) fn validate_native(board: &Value) -> Result<(), EngineError> {
    validated_pour_keepouts(board).map(|_| ())
}

pub fn validated_pour_keepouts(board: &Value) -> Result<Vec<crate::board::Keepout>, EngineError> {
    collect_pour_keepouts(board, None)
}

pub(crate) fn validate_frozen_footprints(
    sources: &mut crate::pool::FrozenFootprints<'_>,
) -> Result<(), EngineError> {
    collect_pour_keepouts(sources.board(), Some(sources)).map(|_| ())
}

fn collect_pour_keepouts(
    board: &Value,
    mut sources: Option<&mut crate::pool::FrozenFootprints<'_>>,
) -> Result<Vec<crate::board::Keepout>, EngineError> {
    let mut keepouts = Vec::new();
    let mut ids = BTreeSet::new();
    if let Some(map) = board.get("component_pads").and_then(Value::as_object) {
        for (key, values) in map {
            let Some(array) = values.as_array() else {
                continue;
            };
            for value in array
                .iter()
                .filter(|v| v.get("source_binding").is_some_and(|v| !v.is_null()))
            {
                if board["schema_version"].as_u64() != Some(4) {
                    return Err(invalid("placed-Pad bindings require explicit profile 4"));
                }
                let pad: ComponentPadSource = serde_json::from_value(value.clone())?;
                pad.validate_frozen()?;
                let binding = pad.source_binding.as_ref().unwrap();
                if binding.frozen_geometry.layer_span.requires_exterior_faces() {
                    let placement = serde_json::from_value(board["packages"][key].clone())?;
                    let stackup: crate::board::Stackup =
                        serde_json::from_value(board["stackup"].clone())?;
                    super::projection::project_pad(&pad, &placement, &stackup)?;
                }
                if binding.frozen_geometry.has_footprint_features
                    != board
                        .get("component_footprint_sources")
                        .and_then(|m| m.get(key))
                        .is_some()
                {
                    return Err(invalid(
                        "missing or unexpected frozen footprint drawing source",
                    ));
                }
                if let Some(snapshot) = &binding.process_snapshot {
                    super::process::validate_dependency_layers(board, snapshot, &pad)?;
                }
                if binding.package_id.to_string() != *key
                    || board["uuid"] != serde_json::json!(binding.board_id)
                    || !ids.insert(pad.uuid)
                    || serde_json::to_value(&pad)? != *value
                {
                    return Err(invalid(
                        "noncanonical, duplicate or foreign frozen Pad source",
                    ));
                }
            }
        }
    }
    if let Some(pins) = board.get("component_padless_footprint_pins") {
        if board["schema_version"].as_u64() != Some(4) {
            return Err(invalid("padless footprint pins require board profile 4"));
        }
        let pins = pins
            .as_object()
            .ok_or_else(|| invalid("invalid padless footprint pin map"))?;
        for key in pins.keys() {
            if board["component_footprint_sources"].get(key).is_none() {
                return Err(invalid("orphaned padless footprint source pin"));
            }
        }
    }
    if let Some(raw) = board.get("component_footprint_sources") {
        let drawings = raw
            .as_object()
            .ok_or_else(|| invalid("invalid footprint drawings map"))?;
        if !drawings.is_empty() {
            let stackup: crate::board::Stackup = serde_json::from_value(board["stackup"].clone())?;
            for (key, values) in drawings {
                let package: crate::board::PlacedPackage =
                    serde_json::from_value(board["packages"][key].clone())?;
                let local = match sources.as_deref_mut() {
                    Some(sources) => sources.required(key)?,
                    None => super::super::frozen_footprint(board, key, values)?,
                };
                let owner_hash = super::hash_value(values)?;
                let pin = board["component_padless_footprint_pins"].get(key);
                let empty_matches = if let Some(raw_pin) = pin {
                    let pin: PinnedPadLibrarySource = serde_json::from_value(raw_pin.clone())?;
                    local.pads.is_empty()
                        && local.package == package.package
                        && pin.object_id == local.uuid
                        && pin.owner_id == local.uuid
                        && pin.owner_value_hash == owner_hash
                } else {
                    false
                };
                if !local.has_placement_features()
                    || !board["component_pads"][key].as_array().is_some_and(|pads| {
                        (pads.is_empty() && empty_matches)
                            || (!pads.is_empty()
                                && pin.is_none()
                                && pads.iter().all(|pad| {
                                    pad["source_binding"]["land_pattern"]["owner_value_hash"]
                                        .as_str()
                                        == Some(&owner_hash)
                                        && pad["source_binding"]["land_pattern"]["object_id"]
                                            == values["uuid"]
                                }))
                    })
                {
                    return Err(invalid("orphaned or altered footprint drawing source"));
                }
                if package.uuid.to_string() != *key {
                    return Err(invalid("foreign frozen footprint placement"));
                }
                for dimension in &local.dimensions {
                    let placed = dimension.placed(&package, &stackup.layers)?;
                    if !ids.insert(placed.uuid) {
                        return Err(invalid("duplicate placed footprint dimension"));
                    }
                }
                for area in &local.pour_keepouts {
                    let placed = area.placed(&package, &stackup)?;
                    if !ids.insert(placed.uuid) {
                        return Err(invalid("duplicate footprint pour keepout identity"));
                    }
                    keepouts.push(placed);
                }
                for hole in &local.mounting_holes {
                    hole.placed_bore(&package, &stackup)?;
                    if !ids.insert(uuid::Uuid::new_v5(&package.uuid, hole.uuid.as_bytes())) {
                        return Err(invalid("duplicate mounting hole identity"));
                    }
                }
                let artwork = crate::pool::placed_footprint_drawings(
                    &local.fabrication_drawings(),
                    &package,
                    &stackup,
                )?;
                for item in artwork.unavailable {
                    if !ids.insert(uuid::Uuid::new_v5(&package.uuid, item.source.as_bytes())) {
                        return Err(invalid("duplicate placed source artwork identity"));
                    }
                }
                for drawing in artwork.graphics {
                    if !ids.insert(drawing.uuid) {
                        return Err(invalid("duplicate placed drawing identity"));
                    }
                }
            }
        }
    }
    if board["keepouts"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|area| {
            area["uuid"]
                .as_str()
                .and_then(|id| Uuid::parse_str(id).ok())
                .is_some_and(|id| ids.contains(&id))
        })
    {
        return Err(invalid(
            "frozen footprint identity collides with board keepout",
        ));
    }
    for id in ids {
        for name in [
            "packages",
            "pads",
            "tracks",
            "vias",
            "zones",
            "graphics",
            "nets",
            "net_classes",
        ] {
            if board
                .get(name)
                .and_then(|v| v.get(id.to_string()))
                .is_some()
            {
                return Err(invalid("placed Pad source namespace collision"));
            }
        }
    }
    Ok(keepouts)
}
