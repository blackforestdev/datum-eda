//! Keep canonical pool root/leaf object exposure identical to resolver loading.
use super::{
    CommitDiff, DomainObject, EngineError, ObjectId, ObjectRevision, SourceShardKind,
    SourceShardRef,
};
use serde_json::Value;
use std::{collections::BTreeMap, path::PathBuf};
use uuid::Uuid;

/// Root advances already performed by canonical pool application. Promoted
/// history and exact revision reads must count each operation, not only diffs.
pub(in crate::substrate) fn root_revision_advance(
    operation: &super::Operation,
    id: ObjectId,
) -> u64 {
    u64::from(match operation {
        super::Operation::SetPoolLibraryObject { object_id, .. }
        | super::Operation::BumpObjectRevision { object_id } => *object_id == id,
        super::Operation::AttachPoolPartModel { part_id, .. }
        | super::Operation::DetachPoolPartModel { part_id, .. } => *part_id == id,
        _ => false,
    })
}

fn shard(path: &str) -> SourceShardRef {
    SourceShardRef {
        loaded_courtyards: Default::default(),
        shard_id: Uuid::new_v5(
            &Uuid::NAMESPACE_URL,
            format!("datum-eda:source-shard:{path}").as_bytes(),
        ),
        kind: SourceShardKind::Pool,
        taxon: None,
        path: PathBuf::from(path),
        relative_path: path.into(),
        authority: super::SourceShardAuthority::AuthoredDesign,
        dirty_state: super::SourceShardDirtyState::Clean,
        schema_version: None,
        content_hash: String::new(),
    }
}
fn payload(
    id: Uuid,
    path: &str,
    value: &Value,
    kind: &str,
) -> Result<BTreeMap<Uuid, DomainObject>, EngineError> {
    let mut objects = BTreeMap::new();
    super::collect_uuid_objects(
        value,
        &shard(path),
        "pool",
        &mut objects,
        &mut BTreeMap::new(),
    );
    let root = objects
        .get_mut(&id)
        .ok_or_else(|| invalid("missing root UUID"))?;
    root.kind = kind.into();
    Ok(objects)
}
pub(in crate::substrate) fn restore_created(
    objects: &mut BTreeMap<ObjectId, DomainObject>,
    diff: &CommitDiff,
    id: Uuid,
    path: &str,
    value: &Value,
    kind: &str,
) {
    if let Ok(additions) = payload(id, path, value, kind) {
        for (key, object) in additions {
            if diff.created.contains(&key) {
                objects.insert(key, object);
            }
        }
    }
}

/// Preserve canonical source admission before a caller's additional link checks.
/// Unknown extension records use the same UUID collector as actual creation.
pub(crate) fn pool_creation_has_source_blocker(
    objects: &BTreeMap<ObjectId, DomainObject>,
    id: Uuid,
    path: &str,
    value: &Value,
    kind: &str,
) -> bool {
    if super::source_shard::validate_source_shard_ownership_path(&SourceShardKind::Pool, path)
        .is_err()
    {
        return true;
    }
    payload(id, path, value, kind).map_or(true, |additions| {
        additions.keys().any(|id| objects.contains_key(id))
    })
}

pub(super) fn create(
    objects: &mut BTreeMap<ObjectId, DomainObject>,
    diff: Option<&mut CommitDiff>,
    id: Uuid,
    path: &str,
    value: &Value,
    kind: &str,
) -> Result<(), EngineError> {
    let additions = payload(id, path, value, kind)?;
    if additions.keys().any(|id| objects.contains_key(id)) {
        return Err(invalid("source UUID already exists"));
    }
    if let Some(diff) = diff {
        diff.created.extend(additions.keys());
    }
    objects.extend(additions);
    Ok(())
}
fn has_foreign_replacement_ids(
    objects: &BTreeMap<ObjectId, DomainObject>,
    source: Uuid,
    replacements: &BTreeMap<Uuid, DomainObject>,
) -> bool {
    replacements.keys().any(|id| {
        objects
            .get(id)
            .is_some_and(|object| object.source_shard_id != source)
    })
}

/// Preserve canonical Set ownership and foreign UUID errors before link checks.
/// Existing same-owner IDs remain valid replacements, exactly as in Set.
pub(crate) fn pool_replacement_has_source_blocker(
    objects: &BTreeMap<ObjectId, DomainObject>,
    id: Uuid,
    path: &str,
    value: &Value,
    kind: &str,
) -> bool {
    if super::source_shard::validate_source_shard_ownership_path(&SourceShardKind::Pool, path)
        .is_err()
    {
        return true;
    }
    let source = shard(path).shard_id;
    if objects
        .get(&id)
        .is_none_or(|object| object.source_shard_id != source)
    {
        return true;
    }
    payload(id, path, value, kind).map_or(true, |replacements| {
        has_foreign_replacement_ids(objects, source, &replacements)
    })
}

pub(super) fn set(
    objects: &mut BTreeMap<ObjectId, DomainObject>,
    mut diff: Option<&mut CommitDiff>,
    id: Uuid,
    path: &str,
    previous: &Value,
    value: &Value,
    kind: &str,
) -> Result<(), EngineError> {
    let source = shard(path).shard_id;
    if objects.get(&id).is_none_or(|o| o.source_shard_id != source) {
        return Err(invalid("missing/foreign pool root"));
    }
    let mut replacements = payload(id, path, value, kind)?;
    if has_foreign_replacement_ids(objects, source, &replacements) {
        return Err(invalid("foreign source UUID collision"));
    }
    let removed: Vec<_> = objects
        .iter()
        .filter(|(id, o)| o.source_shard_id == source && !replacements.contains_key(id))
        .map(|(id, _)| *id)
        .collect();
    for (next_id, next) in &mut replacements {
        if let Some(old) = objects.get(next_id) {
            let changed = *next_id == id || record(previous, *next_id) != record(value, *next_id);
            next.object_revision = if changed {
                ObjectRevision(
                    old.object_revision
                        .0
                        .checked_add(1)
                        .ok_or_else(|| invalid("revision overflow"))?,
                )
            } else {
                old.object_revision
            };
            if changed && let Some(diff) = diff.as_deref_mut() {
                diff.modified.push(*next_id);
            }
        } else if let Some(diff) = diff.as_deref_mut() {
            diff.created.push(*next_id);
        }
    }
    for id in removed {
        objects.remove(&id);
        if let Some(diff) = diff.as_deref_mut() {
            diff.deleted.push(id);
        }
    }
    objects.extend(replacements);
    Ok(())
}
pub(super) fn delete(
    objects: &mut BTreeMap<ObjectId, DomainObject>,
    diff: Option<&mut CommitDiff>,
    id: Uuid,
) -> Result<(), EngineError> {
    let source = objects
        .get(&id)
        .ok_or_else(|| invalid("missing pool root"))?
        .source_shard_id;
    let ids: Vec<_> = objects
        .iter()
        .filter(|(_, o)| o.source_shard_id == source)
        .map(|(id, _)| *id)
        .collect();
    for id in &ids {
        objects.remove(id);
    }
    if let Some(diff) = diff {
        diff.deleted.extend(ids);
    }
    Ok(())
}
fn record(value: &Value, id: Uuid) -> Option<&Value> {
    if value.get("uuid").and_then(Value::as_str) == Some(id.to_string().as_str()) {
        return Some(value);
    }
    match value {
        Value::Object(o) => o.values().find_map(|v| record(v, id)),
        Value::Array(a) => a.iter().find_map(|v| record(v, id)),
        _ => None,
    }
}
fn invalid(reason: &str) -> EngineError {
    EngineError::Validation(format!("pool source objects: {reason}"))
}
