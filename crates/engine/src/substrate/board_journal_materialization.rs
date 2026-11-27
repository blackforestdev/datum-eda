use super::*;

pub(super) fn clear_board_package_materialization(
    board_value: &mut serde_json::Value,
    package_id: Uuid,
) {
    let key = package_id.to_string();
    for map_name in component_materialization_map_names() {
        if let Some(map) = board_value
            .get_mut(map_name)
            .and_then(serde_json::Value::as_object_mut)
        {
            let removed = map.remove(&key).is_some();
            if removed
                && matches!(
                    map_name,
                    "component_footprint_sources"
                        | "component_padless_footprint_pins"
                        | "component_courtyard_projections"
                )
                && map.is_empty()
            {
                board_value.as_object_mut().unwrap().remove(map_name);
            }
        }
    }
}

pub(super) fn board_package_materialization_payload(
    board_value: &serde_json::Value,
    package_id: Uuid,
) -> serde_json::Value {
    let key = package_id.to_string();
    let mut payload = serde_json::Map::new();
    for map_name in component_materialization_map_names() {
        if let Some(value) = board_value
            .get(map_name)
            .and_then(serde_json::Value::as_object)
            .and_then(|map| map.get(&key))
        {
            payload.insert(map_name.to_string(), value.clone());
        }
    }
    serde_json::Value::Object(payload)
}

pub(super) fn apply_board_package_materialization(
    board_value: &mut serde_json::Value,
    package_id: Uuid,
    materialized: &serde_json::Value,
) -> Result<(), EngineError> {
    let key = package_id.to_string();
    let payload = materialized.as_object().ok_or_else(|| {
        EngineError::Validation(
            "board package materialization payload is not an object".to_string(),
        )
    })?;
    for map_name in component_materialization_map_names() {
        let Some(value) = payload.get(map_name) else {
            continue;
        };
        // Historic board roots acquire this optional map with the first
        // placement that owns independent physical features.
        if matches!(
            map_name,
            "component_footprint_sources"
                | "component_padless_footprint_pins"
                | "component_courtyard_projections"
        ) && board_value.get(map_name).is_none()
        {
            board_value[map_name] = serde_json::json!({});
        }
        let map = board_value
            .get_mut(map_name)
            .and_then(serde_json::Value::as_object_mut)
            .ok_or_else(|| {
                EngineError::Validation(format!("board shard missing {map_name} map"))
            })?;
        map.insert(key.clone(), value.clone());
    }
    Ok(())
}

pub(crate) fn component_materialization_map_names() -> [&'static str; 17] {
    [
        "component_footprint_sources",
        "component_courtyard_projections",
        "component_padless_footprint_pins",
        "component_silkscreen",
        "component_silkscreen_texts",
        "component_silkscreen_arcs",
        "component_silkscreen_circles",
        "component_silkscreen_polygons",
        "component_silkscreen_polylines",
        "component_mechanical_lines",
        "component_mechanical_texts",
        "component_mechanical_polygons",
        "component_mechanical_polylines",
        "component_mechanical_circles",
        "component_mechanical_arcs",
        "component_pads",
        "component_models_3d",
    ]
}
