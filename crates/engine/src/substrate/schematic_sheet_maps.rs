use uuid::Uuid;

use super::EngineError;

pub(super) fn sheet_map_value<'a>(
    sheet_value: &'a serde_json::Value,
    map_name: &str,
    object_id: Uuid,
) -> Result<&'a serde_json::Value, EngineError> {
    sheet_value
        .get(map_name)
        .and_then(serde_json::Value::as_object)
        .and_then(|values| values.get(&object_id.to_string()))
        .ok_or(EngineError::NotFound {
            object_type: "schematic_sheet_object",
            uuid: object_id,
        })
}

pub(super) fn insert_sheet_map_value(
    sheet_value: &mut serde_json::Value,
    map_name: &str,
    object_id: Uuid,
    mut value: serde_json::Value,
) -> Result<(), EngineError> {
    validate_payload_uuid(map_name, object_id, &value)?;
    if map_name == "bus_entries" {
        validate_bus_entry_refs(sheet_value, object_id, &value)?;
    }
    let key = object_id.to_string();
    let map = sheet_map_mut(sheet_value, map_name)?;
    if matches!(map_name, "texts" | "drawings")
        && let Some(old) = map.get(&key)
    {
        retain_frame_source(old, &mut value, map_name == "drawings")?;
    }
    map.insert(key, value);
    Ok(())
}

pub(super) fn remove_sheet_map_value(
    sheet_value: &mut serde_json::Value,
    map_name: &str,
    object_id: Uuid,
) -> Result<serde_json::Value, EngineError> {
    sheet_map_mut(sheet_value, map_name)?
        .remove(&object_id.to_string())
        .ok_or(EngineError::NotFound {
            object_type: "schematic_sheet_object",
            uuid: object_id,
        })
}

pub(super) fn sheet_uuid(sheet_value: &serde_json::Value) -> Option<Uuid> {
    sheet_value
        .get("uuid")
        .and_then(serde_json::Value::as_str)
        .and_then(|value| Uuid::parse_str(value).ok())
}

fn validate_payload_uuid(
    map_name: &str,
    object_id: Uuid,
    value: &serde_json::Value,
) -> Result<(), EngineError> {
    let payload_uuid = payload_uuid(value)
        .ok_or_else(|| EngineError::Validation(format!("{map_name} payload missing uuid")))?;
    let payload_uuid = Uuid::parse_str(payload_uuid)
        .map_err(|_| EngineError::Validation(format!("{map_name} payload has invalid uuid")))?;
    if payload_uuid != object_id {
        return Err(EngineError::Validation(format!(
            "{map_name} payload uuid {payload_uuid} does not match operation object {object_id}"
        )));
    }
    Ok(())
}

fn payload_uuid(value: &serde_json::Value) -> Option<&str> {
    value
        .get("uuid")
        .and_then(serde_json::Value::as_str)
        .or_else(|| {
            let object = value.as_object()?;
            if object.len() != 1 {
                return None;
            }
            object
                .values()
                .next()
                .and_then(|nested| nested.get("uuid"))
                .and_then(serde_json::Value::as_str)
        })
}

fn validate_bus_entry_refs(
    sheet_value: &serde_json::Value,
    bus_entry_id: Uuid,
    value: &serde_json::Value,
) -> Result<(), EngineError> {
    let bus_id = value
        .get("bus")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| {
            EngineError::Validation(format!("bus entry {bus_entry_id} payload missing bus"))
        })?;
    let bus_id = Uuid::parse_str(bus_id).map_err(|_| {
        EngineError::Validation(format!(
            "bus entry {bus_entry_id} payload has invalid bus uuid"
        ))
    })?;
    sheet_map_value(sheet_value, "buses", bus_id)?;
    if let Some(reference) = value.get("member_declaration") {
        let member: super::ElectricalOccurrence = serde_json::from_value(reference.clone())?;
        if member.class != "net_declarations"
            || !member.instance_path.is_empty()
            || value
                .get("wire")
                .and_then(serde_json::Value::as_str)
                .is_none()
        {
            return Err(EngineError::Validation(
                "Bus Entry needs a root-sheet scalar declaration and wire".into(),
            ));
        }
        sheet_map_value(sheet_value, "net_declarations", member.source_id)?;
    }
    if let Some(wire_id) = value.get("wire").and_then(serde_json::Value::as_str) {
        let wire_id = Uuid::parse_str(wire_id).map_err(|_| {
            EngineError::Validation(format!(
                "bus entry {bus_entry_id} payload has invalid wire uuid"
            ))
        })?;
        sheet_map_value(sheet_value, "wires", wire_id)?;
    }
    Ok(())
}

fn sheet_map_mut<'a>(
    sheet_value: &'a mut serde_json::Value,
    map_name: &str,
) -> Result<&'a mut serde_json::Map<String, serde_json::Value>, EngineError> {
    sheet_value
        .get_mut(map_name)
        .and_then(serde_json::Value::as_object_mut)
        .ok_or_else(|| EngineError::Validation(format!("schematic sheet missing {map_name} map")))
}

fn retain_frame_source(
    prior: &serde_json::Value,
    updated: &mut serde_json::Value,
    tagged: bool,
) -> Result<(), EngineError> {
    let (old, new) = if tagged {
        let old = prior.as_object().and_then(|v| v.values().next());
        let new = updated.as_object_mut().and_then(|v| v.values_mut().next());
        (old, new)
    } else {
        (Some(prior), Some(updated))
    };
    if let (Some(old), Some(new)) = (old, new)
        && let Some(origin) = old.get("artwork_origin")
    {
        if new.get("artwork_origin").is_some_and(|v| v != origin) {
            return Err(EngineError::Validation(
                "Sheet edit cannot replace the placed frame source".into(),
            ));
        }
        new["artwork_origin"] = origin.clone();
        for field in ["width_nm", "height_nm", "filled"] {
            if new.get(field).is_none()
                && let Some(value) = old.get(field)
            {
                new[field] = value.clone();
            }
        }
    }
    Ok(())
}
