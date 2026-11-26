//! Creation-only orderable Part intent over the canonical library writer.
use super::*;
use crate::substrate::Operation;
#[path = "library_gui_part_edit.rs"]
pub(super) mod edit;
pub(super) use edit::{graph, qualify};

pub(super) fn build(
    context: &NativeWriteContext<'_>,
    provenance: WriteProvenance,
    request: LibraryDefinitionRequest,
    create: bool,
) -> Result<PreparedWrite, EngineError> {
    if !create {
        return edit::build(context, provenance, request);
    }
    if let Some(configuration) = request.fields.get("component_configuration") {
        if request.fields.len() != 1 {
            return Err(refusal(
                "Component configuration cannot contain unrelated Part fields",
            ));
        }
        return super::component_configuration::build(
            context,
            provenance,
            request.object_id,
            serde_json::from_value(configuration.clone())?,
        );
    }
    let object = creation(&request, |id, kind| {
        if matches!(kind, "entities" | "packages") {
            let label = if kind == "entities" {
                "Entity"
            } else {
                "Package"
            };
            library_definition::validate_pool_definition_reference(context.model, id, kind, label)?;
        }
        super::super::schematic_library::materialized_pool_object(context.model, id, kind)
    })?;
    let entity: Uuid = serde_json::from_value(object["entity"].clone())?;
    let package: Uuid = serde_json::from_value(object["package"].clone())?;
    let footprint: Option<Uuid> = serde_json::from_value(object["default_footprint"].clone())?;
    let mut prepared = library::build_pool_library_write(
        context.model,
        provenance,
        Some("pool"),
        vec![PoolLibraryOperationSpec::Create {
            target: PoolLibraryObjectTarget::new("pool", "parts", request.object_id),
            object,
        }],
    )?;
    let mut references = vec![entity, package];
    references.extend(footprint);
    references.sort();
    references.dedup();
    for id in references.into_iter().rev() {
        prepared.batch.operations.insert(
            0,
            Operation::GuardObjectRevision {
                object_id: id,
                expected_object_revision: context.model.objects[&id].object_revision,
            },
        );
    }
    Ok(prepared)
}
pub(crate) fn creation(
    request: &LibraryDefinitionRequest,
    mut read: impl FnMut(Uuid, &str) -> Result<Value, EngineError>,
) -> Result<Value, EngineError> {
    const FIELDS: &[&str] = &[
        "name",
        "manufacturer",
        "mpn",
        "value",
        "description",
        "datasheet",
        "tags",
        "entity",
        "package",
        "default_footprint",
    ];
    if request.fields.keys().any(|k| {
        !FIELDS.contains(&k.as_str())
            && !crate::pool::part_qualification::PartQualification::FIELDS.contains(&k.as_str())
    }) {
        return Err(refusal("Part creation contains an unsupported field"));
    }
    let text = |key: &str| {
        request
            .fields
            .get(key)
            .and_then(Value::as_str)
            .ok_or_else(|| refusal(format!("Part {key} must be text")))
    };
    library_definition::validate_part_identity(&Value::Object(request.fields.clone()))?;
    let reference = |key: &str| -> Result<Uuid, EngineError> {
        request
            .fields
            .get(key)
            .and_then(Value::as_str)
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| refusal(format!("Choose an existing named Part {key}")))
    };
    let entity = reference("entity")?;
    let package = reference("package")?;
    for (id, kind, label) in [
        (entity, "entities", "Entity"),
        (package, "packages", "Package"),
    ] {
        let _ = label;
        read(id, kind)?;
    }
    let footprint = match request.fields.get("default_footprint") {
        None | Some(Value::Null) => None,
        Some(_) => Some(reference("default_footprint")?),
    };
    if let Some(id) = footprint {
        let raw = read(id, "footprints")?;
        if raw
            .get("package")
            .and_then(Value::as_str)
            .and_then(|v| v.parse::<Uuid>().ok())
            != Some(package)
        {
            return Err(refusal(
                "Choose a Footprint belonging to the selected Package",
            ));
        }
    }
    let mut object = library::pool_part_payload(
        request.object_id,
        entity,
        package,
        text("mpn")?,
        text("manufacturer")?,
        text("value")?,
        text("description")?,
        text("datasheet")?,
        "Unknown",
    );
    for field in crate::pool::part_qualification::PartQualification::FIELDS {
        if let Some(value) = request.fields.get(field) {
            object[field] = value.clone();
        }
    }
    crate::pool::part_qualification::PartQualification::validate(&object)?;
    object["default_footprint"] = json!(footprint);
    if let Some(name) = request.fields.get("name") {
        object["name"] = name.clone();
    }
    let tags: std::collections::BTreeSet<String> = match request.fields.get("tags") {
        Some(v) => serde_json::from_value(v.clone())?,
        None => Default::default(),
    };
    object["tags"] = json!(tags);
    let _: crate::pool::Part = serde_json::from_value(object.clone())?;
    Ok(object)
}

#[cfg(test)]
#[path = "library_gui_part_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "library_gui_part_edit_tests.rs"]
mod edit_tests;

#[cfg(test)]
#[path = "library_gui_part_default_footprint_tests.rs"]
mod default_footprint_tests;

#[cfg(test)]
#[path = "library_gui_part_default_map_tests.rs"]
mod default_map_tests;

#[cfg(test)]
#[path = "library_gui_part_entity_edit_tests.rs"]
mod entity_edit_tests;

#[cfg(test)]
#[path = "library_gui_part_package_edit_tests.rs"]
mod package_edit_tests;
