use super::{EngineError, Operation};

pub(super) fn apply_project_manifest_operation(
    manifest_value: &mut serde_json::Value,
    operation: &Operation,
) -> Result<Option<bool>, EngineError> {
    if let Operation::LibraryAssets { operation } = operation {
        return super::library_asset_operations::apply_manifest(manifest_value, operation)
            .map(Some);
    }
    if let Some(applied) = super::process_operations::apply_project(manifest_value, operation)? {
        return Ok(Some(applied));
    }
    match operation {
        Operation::SetProjectName { name, .. } => {
            set_project_manifest_field(
                manifest_value,
                "name",
                serde_json::Value::String(name.clone()),
            )?;
            Ok(Some(true))
        }
        Operation::InitializeProjectDisplayUnits {
            profile, receipt, ..
        } => {
            // Materialization can start from already-promoted source and replay
            // an earlier journal prefix. Restore that prefix's recorded values;
            // live one-time admission remains in the builder and inverse pass.
            set_project_manifest_field(manifest_value, "project_display_units", profile.clone())?;
            set_project_manifest_field(
                manifest_value,
                "project_units_seed_receipt",
                receipt.clone(),
            )?;
            Ok(Some(true))
        }
        Operation::SetProjectDisplayUnits { profile, .. } => {
            require_project_units_receipt(manifest_value)?;
            set_project_manifest_field(manifest_value, "project_display_units", profile.clone())?;
            Ok(Some(true))
        }
        Operation::RemoveProjectDisplayUnits { .. } => {
            remove_project_units_fields(manifest_value)?;
            Ok(Some(true))
        }
        Operation::AddProjectPoolRef { path, priority } => {
            add_project_pool_ref(manifest_value, path, *priority)?;
            Ok(Some(true))
        }
        Operation::DeleteProjectPoolRef { path, .. } => {
            delete_project_pool_ref(manifest_value, path)?;
            Ok(Some(true))
        }
        _ => Ok(None),
    }
}

#[cfg(test)]
#[path = "project_units_replay_tests.rs"]
mod tests;

pub(super) fn inverse_project_manifest_operation(
    manifest_value: &mut serde_json::Value,
    operation: &Operation,
    inverse_operations: &mut Vec<Operation>,
) -> Result<bool, EngineError> {
    // The non-core hook records the inverse once. Advance only the manifest
    // preimage here so later operations see the same forward postimage.
    if let Operation::LibraryAssets { operation } = operation {
        super::library_asset_operations::apply_manifest(manifest_value, operation)?;
        return Ok(true);
    }
    if super::process_operations::inverse(manifest_value, operation, inverse_operations, false)? {
        return Ok(true);
    }
    match operation {
        Operation::SetProjectName { project_id, name } => {
            let previous = project_manifest_field(manifest_value, "name")?
                .as_str()
                .ok_or_else(|| {
                    EngineError::Validation(
                        "project manifest name field is not a string".to_string(),
                    )
                })?
                .to_string();
            inverse_operations.push(Operation::SetProjectName {
                project_id: *project_id,
                name: previous,
            });
            set_project_manifest_field(
                manifest_value,
                "name",
                serde_json::Value::String(name.clone()),
            )?;
            Ok(true)
        }
        Operation::InitializeProjectDisplayUnits {
            project_id,
            profile,
            receipt,
        } => {
            if manifest_value.get("project_display_units").is_some()
                || manifest_value.get("project_units_seed_receipt").is_some()
            {
                return Err(EngineError::Validation(
                    "Project Working Units are already initialized".to_string(),
                ));
            }
            inverse_operations.push(Operation::RemoveProjectDisplayUnits {
                project_id: *project_id,
            });
            set_project_manifest_field(manifest_value, "project_display_units", profile.clone())?;
            set_project_manifest_field(
                manifest_value,
                "project_units_seed_receipt",
                receipt.clone(),
            )?;
            Ok(true)
        }
        Operation::SetProjectDisplayUnits {
            project_id,
            profile,
        } => {
            require_project_units_receipt(manifest_value)?;
            let previous = project_manifest_field(manifest_value, "project_display_units")?.clone();
            inverse_operations.push(Operation::SetProjectDisplayUnits {
                project_id: *project_id,
                profile: previous,
            });
            set_project_manifest_field(manifest_value, "project_display_units", profile.clone())?;
            Ok(true)
        }
        Operation::RemoveProjectDisplayUnits { project_id } => {
            let profile = project_manifest_field(manifest_value, "project_display_units")?.clone();
            let receipt =
                project_manifest_field(manifest_value, "project_units_seed_receipt")?.clone();
            inverse_operations.push(Operation::InitializeProjectDisplayUnits {
                project_id: *project_id,
                profile,
                receipt,
            });
            remove_project_units_fields(manifest_value)?;
            Ok(true)
        }
        Operation::AddProjectPoolRef { path, priority } => {
            inverse_operations.push(Operation::DeleteProjectPoolRef {
                path: path.clone(),
                priority: *priority,
            });
            add_project_pool_ref(manifest_value, path, *priority)?;
            Ok(true)
        }
        Operation::DeleteProjectPoolRef { path, priority } => {
            inverse_operations.push(Operation::AddProjectPoolRef {
                path: path.clone(),
                priority: *priority,
            });
            delete_project_pool_ref(manifest_value, path)?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

fn project_manifest_field<'a>(
    manifest_value: &'a serde_json::Value,
    field: &str,
) -> Result<&'a serde_json::Value, EngineError> {
    manifest_value
        .get(field)
        .ok_or_else(|| EngineError::Validation(format!("project manifest missing {field} field")))
}

fn set_project_manifest_field(
    manifest_value: &mut serde_json::Value,
    field: &str,
    value: serde_json::Value,
) -> Result<(), EngineError> {
    let object = manifest_value
        .as_object_mut()
        .ok_or_else(|| EngineError::Validation("project manifest is not an object".to_string()))?;
    object.insert(field.to_string(), value);
    Ok(())
}

fn require_project_units_receipt(manifest_value: &serde_json::Value) -> Result<(), EngineError> {
    project_manifest_field(manifest_value, "project_display_units")?;
    project_manifest_field(manifest_value, "project_units_seed_receipt")?;
    Ok(())
}

fn remove_project_units_fields(manifest_value: &mut serde_json::Value) -> Result<(), EngineError> {
    require_project_units_receipt(manifest_value)?;
    let object = manifest_value
        .as_object_mut()
        .ok_or_else(|| EngineError::Validation("project manifest is not an object".to_string()))?;
    object.remove("project_display_units");
    object.remove("project_units_seed_receipt");
    Ok(())
}

fn add_project_pool_ref(
    manifest_value: &mut serde_json::Value,
    path: &str,
    priority: u32,
) -> Result<(), EngineError> {
    let pools = manifest_value
        .get_mut("pools")
        .and_then(serde_json::Value::as_array_mut)
        .ok_or_else(|| {
            EngineError::Validation("project manifest pools field is not an array".to_string())
        })?;
    if pools
        .iter()
        .any(|pool| pool.get("path").and_then(serde_json::Value::as_str) == Some(path))
    {
        return Ok(());
    }
    pools.push(serde_json::json!({
        "path": path,
        "priority": priority
    }));
    pools.sort_by(|left, right| {
        let left_priority = left
            .get("priority")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(u64::MAX);
        let right_priority = right
            .get("priority")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(u64::MAX);
        left_priority.cmp(&right_priority).then_with(|| {
            left["path"]
                .as_str()
                .unwrap_or("")
                .cmp(right["path"].as_str().unwrap_or(""))
        })
    });
    Ok(())
}

fn delete_project_pool_ref(
    manifest_value: &mut serde_json::Value,
    path: &str,
) -> Result<(), EngineError> {
    let pools = manifest_value
        .get_mut("pools")
        .and_then(serde_json::Value::as_array_mut)
        .ok_or_else(|| {
            EngineError::Validation("project manifest pools field is not an array".to_string())
        })?;
    pools.retain(|pool| pool.get("path").and_then(serde_json::Value::as_str) != Some(path));
    Ok(())
}

/// Reconstruct the interactive header delta without granting a working edit
/// authority to change the Project identity, routing or library profile.
pub(crate) fn working_manifest_postimage(
    before: &serde_json::Value,
    project: uuid::Uuid,
    operations: &[Operation],
) -> Result<Option<serde_json::Value>, EngineError> {
    let mut after = None;
    for operation in operations {
        let target = match operation {
            Operation::SetProjectName { project_id, .. }
            | Operation::InitializeProjectDisplayUnits { project_id, .. }
            | Operation::SetProjectDisplayUnits { project_id, .. }
            | Operation::RemoveProjectDisplayUnits { project_id } => project_id,
            _ => continue,
        };
        if *target != project || before.get("uuid") != Some(&serde_json::json!(project)) {
            return Err(EngineError::Validation(
                "working manifest operation targets a different Project".into(),
            ));
        }
        let value = after.get_or_insert_with(|| before.clone());
        apply_project_manifest_operation(value, operation)?;
    }
    Ok(after)
}
