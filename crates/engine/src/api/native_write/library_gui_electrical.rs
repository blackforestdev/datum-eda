//! Manual Unit and Symbol creation through the existing canonical pool writer.
use super::*;
use crate::pool::LibraryPinElectricalType;
use std::collections::HashSet;

#[path = "library_gui_electrical_edit.rs"]
pub(super) mod edit;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PinIntent {
    name: String,
    electrical_type: LibraryPinElectricalType,
}

pub(super) fn build(
    context: &NativeWriteContext<'_>,
    provenance: WriteProvenance,
    request: LibraryDefinitionRequest,
    create: bool,
) -> Result<PreparedWrite, EngineError> {
    if !create {
        return edit::build(context, provenance, request);
    }
    let object = creation(
        &request,
        |id, kind| {
            super::super::schematic_library::materialized_pool_object(context.model, id, kind)
        },
        |id| Ok(context.model.objects.contains_key(&id)),
    )?;
    library::build_pool_library_write(
        context.model,
        provenance,
        Some("pool"),
        vec![PoolLibraryOperationSpec::Create {
            target: PoolLibraryObjectTarget::new("pool", &request.kind, request.object_id),
            object,
        }],
    )
}

pub(super) fn unit_payload(
    request: &LibraryDefinitionRequest,
    name: &str,
) -> Result<Value, EngineError> {
    let rows = request
        .fields
        .get("pins")
        .and_then(Value::as_object)
        .ok_or_else(|| refusal("Unit pins must be a map of named logical pins"))?;
    let mut identities = HashSet::new();
    let mut pins = Map::new();
    for (key, row) in rows {
        let id = Uuid::parse_str(key).map_err(|_| refusal("Unit pin identity is invalid"))?;
        if !identities.insert(id) {
            return Err(refusal("Duplicate Unit pin identity"));
        }
        let intent: PinIntent = serde_json::from_value(row.clone())?;
        let pin_name = intent.name.trim();
        if pin_name.is_empty() {
            return Err(refusal("Unit pin name must be non-empty"));
        }
        pins.insert(
            id.to_string(),
            json!({
                "uuid":id,"name":pin_name,"direction":intent.electrical_type,
                "electrical_type":intent.electrical_type,"swap_group":0,"alternates":[]
            }),
        );
    }
    let mut object = library::pool_unit_payload(request.object_id, name, "");
    object["pins"] = Value::Object(pins);
    Ok(object)
}

pub(crate) fn creation(
    request: &LibraryDefinitionRequest,
    mut read: impl FnMut(Uuid, &str) -> Result<Value, EngineError>,
    mut occupied: impl FnMut(Uuid) -> Result<bool, EngineError>,
) -> Result<Value, EngineError> {
    let allowed: &[&str] = match request.kind.as_str() {
        "units" => &["name", "pins"],
        "symbols" => &["name", "unit", "drawings", "pin_anchors", "grid_pitch_nm"],
        _ => return Err(refusal("Expected a Unit or Symbol creation request")),
    };
    if request
        .fields
        .keys()
        .any(|key| !allowed.contains(&key.as_str()))
    {
        return Err(refusal(
            "Creation contains an unsupported field; approval is not editable here",
        ));
    }
    let name = request
        .fields
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .ok_or_else(|| refusal("Library name must be non-empty"))?;
    let object = if request.kind == "units" {
        let object = unit_payload(&request, name)?;
        for key in object["pins"].as_object().unwrap().keys() {
            let id = key
                .parse()
                .map_err(|_| refusal("Unit pin identity is invalid"))?;
            if occupied(id)? {
                return Err(refusal("New logical pin requires a fresh unowned identity"));
            }
        }
        object
    } else {
        let unit: Uuid = serde_json::from_value(
            request
                .fields
                .get("unit")
                .cloned()
                .ok_or_else(|| refusal("Choose an existing named Unit"))?,
        )?;
        super::payload::symbol_create(request, name, &read(unit, "units")?)?
    };
    Ok(object)
}

// Creation and saved append share existing duplicate/stub admission only.
// Retained mixed graphics are not subjected to the creation body template.
pub(super) fn admit_anchor(
    anchored: &mut HashSet<Uuid>,
    anchor: &crate::pool::SymbolPinAnchor,
) -> Result<(), EngineError> {
    if !anchored.insert(anchor.pin) {
        return Err(refusal("A Unit pin may have only one Symbol anchor"));
    }
    if anchor.style.length_nm.is_some_and(|length| length < 0) {
        return Err(refusal("Pin stub length must not be negative"));
    }
    Ok(())
}
