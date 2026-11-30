//! Padstack mutation admission for project library batches.
use super::*;

pub(crate) fn shared_padstack_edit_refusal(id: Uuid) -> EngineError {
    EngineError::Validation(format!(
        "Padstack {id} is shared by multiple pad uses. Choose a different padstack for the selected pad on its footprint."
    ))
}

pub(in crate::api::native_write) fn admit_padstack_edits(
    model: &DesignModel,
    operations: &[crate::api::native_write::library::PoolLibraryOperationSpec],
) -> Result<(), EngineError> {
    use crate::api::native_write::library::PoolLibraryOperationSpec::{Create, Delete, Set};
    use std::collections::{BTreeMap, BTreeSet};

    let edits: BTreeSet<_> = operations
        .iter()
        .filter_map(|operation| match operation {
            Set { target, .. } if target.object_kind == "padstacks" => Some(target.object_id),
            _ => None,
        })
        .collect();
    if edits.is_empty() {
        return Ok(());
    }
    let mut staged = BTreeMap::new();
    for operation in operations {
        let (target, next) = match operation {
            Create { target, object } | Set { target, object } => (target, Some(object)),
            Delete { target } => (target, None),
            _ => continue,
        };
        if matches!(target.object_kind.as_str(), "footprints" | "packages") {
            staged.insert(target.relative_path.as_str(), next);
        }
    }
    let count = |counts: &mut BTreeMap<Uuid, usize>, payload: &serde_json::Value| {
        let Some(pads) = payload.get("pads").and_then(serde_json::Value::as_object) else {
            return Ok(());
        };
        for pad in pads.values() {
            let Some(id) = pad["padstack"]
                .as_str()
                .and_then(|s| s.parse::<Uuid>().ok())
            else {
                continue;
            };
            if edits.contains(&id) {
                let uses = counts.entry(id).or_default();
                *uses += 1;
                if *uses > 1 {
                    return Err(shared_padstack_edit_refusal(id));
                }
            }
        }
        Ok(())
    };
    let owners: BTreeSet<_> = model
        .objects
        .values()
        .filter(|object| {
            object.domain == "pool" && matches!(object.kind.as_str(), "footprints" | "packages")
        })
        .map(|object| object.source_shard_id)
        .collect();
    let mut before = BTreeMap::new();
    let mut after = BTreeMap::new();
    for shard in model
        .source_shards
        .iter()
        .filter(|s| owners.contains(&s.shard_id))
    {
        let payload =
            model.materialized_source_shard_value_by_relative_path(&shard.relative_path)?;
        count(&mut before, &payload)?;
        if !staged.contains_key(shard.relative_path.as_str()) {
            count(&mut after, &payload)?;
        }
    }
    for payload in staged.values().flatten() {
        count(&mut after, payload)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::native_write::library::{
        PoolLibraryObjectTarget,
        PoolLibraryOperationSpec::{Create, Set},
        build_pool_library_write, pool_package_payload, pool_padstack_payload,
    };
    use crate::api::native_write::test_support::{temp_project_root, write_minimal_project};
    use crate::api::native_write::{WriteProvenance, commit_prepared};
    use crate::substrate::{CommitSource, ProjectResolver};
    use serde_json::json;

    #[test]
    fn project_set_checks_shared_padstack_in_current_and_prospective_batch() {
        let root = temp_project_root("project_padstack_sharing");
        write_minimal_project(&root, Uuid::new_v4(), Uuid::new_v4());
        let resolve = || ProjectResolver::new(&root).resolve().unwrap();
        let mut model = resolve();
        let stack = Uuid::new_v4();
        let target = PoolLibraryObjectTarget::new("pool", "padstacks", stack);
        let geometry = |diameter| {
            pool_padstack_payload(
                stack,
                "Manual land",
                json!({"circle":{"diameter_nm":diameter}}),
                None,
            )
        };
        let owner = || {
            let id = Uuid::new_v4();
            let pad = Uuid::new_v4();
            Create {
                target: PoolLibraryObjectTarget::new("pool", "packages", id),
                object: pool_package_payload(
                    id,
                    "Legacy package",
                    json!({pad.to_string():{
                        "uuid":pad,"name":"1","position":{"x":0,"y":0},"padstack":stack,"layer":1
                    }}),
                ),
            }
        };
        let build = |model: &DesignModel, operations| {
            build_pool_library_write(
                model,
                WriteProvenance::new("designer", CommitSource::Manual, "Edit pad"),
                Some("pool"),
                operations,
            )
        };
        let prepared = build(
            &model,
            vec![
                Create {
                    target: target.clone(),
                    object: geometry(400000),
                },
                owner(),
            ],
        )
        .unwrap();
        commit_prepared(&mut model, &root, prepared).unwrap();
        let mut model = resolve();
        let edit = Set {
            target: target.clone(),
            object: geometry(600000),
        };
        let added = owner();
        let state = model.model_revision.clone();
        for operations in [
            vec![added.clone(), edit.clone()],
            vec![edit.clone(), added.clone()],
        ] {
            let refused = build(&model, operations).unwrap_err();
            assert!(
                refused.to_string().contains("shared by multiple pad uses"),
                "{refused}"
            );
            assert_eq!(resolve().model_revision, state);
        }
        let prepared = build(&model, vec![edit.clone()]).unwrap();
        commit_prepared(&mut model, &root, prepared).unwrap();
        let mut model = resolve();
        let prepared = build(&model, vec![added]).unwrap();
        commit_prepared(&mut model, &root, prepared).unwrap();
        assert!(
            build(&resolve(), vec![edit])
                .unwrap_err()
                .to_string()
                .contains("shared by multiple pad uses")
        );
    }
}
