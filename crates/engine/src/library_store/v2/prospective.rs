//! Read-only engineering validation shared by form preview and commit rebuild.
use super::*;
use crate::library_assets::{
    AssetKind, payload_edit::validate_raw_payload, payload_reference_slots,
};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn validate_unit_ownership(
    conn: &Connection,
    base: Option<&AssetRevisionRef>,
    raw: &Value,
) -> Result<(), EngineError> {
    let owner: Uuid = serde_json::from_value(raw["uuid"].clone())?;
    let pins = raw["pins"]
        .as_object()
        .ok_or_else(|| refusal("Unit pins must be an object"))?;
    let mut identities = BTreeSet::new();
    for (key, value) in pins {
        let id: Uuid = key
            .parse()
            .map_err(|_| refusal("Unit pin identity is invalid"))?;
        let pin: crate::pool::Pin = serde_json::from_value(value.clone())?;
        if pin.uuid != id || !identities.insert(id) {
            return Err(refusal("Unit pin membership is missing or ambiguous"));
        }
        let retained = match base {
            Some(base) => super::identity_owned(conn, base, id)?,
            None => false,
        };
        if id.is_nil() || id == owner || (!retained && super::identity_occupied(conn, id)?) {
            return Err(refusal("New pin requires a fresh unowned identity"));
        }
    }
    Ok(())
}

pub(super) fn validate_raw_relationships(
    conn: &Connection,
    snapshot: &crate::substrate::library_asset_resolver::release::LibraryReleaseSnapshot,
    base: &AssetRevisionRef,
    raw: &Value,
) -> Result<(), EngineError> {
    let previous = snapshot
        .assets
        .get(base)
        .ok_or_else(|| refusal("raw revision base is unavailable"))?;
    if previous.revision().kind != AssetKind::Part {
        return Ok(());
    }
    super::super::purchasing::validate(Some(previous.payload().value()), raw)?;
    let fields = [
        "entity",
        "package",
        "default_footprint",
        "default_pin_pad_map",
    ]
    .into_iter()
    .filter(|key| previous.payload().value().get(*key) != raw.get(*key))
    .map(|key| (key.into(), raw.get(key).cloned().unwrap_or(Value::Null)))
    .collect::<serde_json::Map<_, _>>();
    if fields.is_empty() {
        return Ok(());
    }
    let mut graph = crate::pool::LibraryGraph::default();
    let mut counts = BTreeMap::new();
    let mut refs = BTreeMap::new();
    for (reference, asset) in &snapshot.assets {
        if let Some(kind) = asset.revision().kind.pool_kind() {
            graph.insert_pool_object(
                kind,
                reference.asset_id,
                format!("sql/{kind}/{}", reference.asset_id),
                std::sync::Arc::new(if reference.asset_id == base.asset_id {
                    raw.clone()
                } else {
                    asset.payload().value().clone()
                }),
            );
            counts.insert(reference.asset_id, 1);
            refs.insert(reference.asset_id, reference);
        }
    }
    let request = crate::api::native_write::library_gui::LibraryDefinitionRequest {
        kind: "parts".into(),
        object_id: base.asset_id,
        pool_path: "pool".into(),
        fields,
    };
    crate::api::native_write::library_gui::payload::validate_relationships(
        &request,
        raw,
        &mut graph,
        &counts,
        |owner, member| {
            refs.get(&owner).is_some_and(|reference| {
                super::identity_owned(conn, reference, member).unwrap_or(false)
            })
        },
    )
}

pub(crate) fn validate_definition_plan(
    conn: &Connection,
    plan: &super::super::authoring::DefinitionPlan,
    limits: LibraryAssetLimits,
) -> Result<(), EngineError> {
    let mut objects = BTreeMap::<Uuid, (AssetKind, Value)>::new();
    let mut used = 0usize;
    for reference in &plan.dependencies {
        if current(conn, reference.asset_id)?.as_ref() != Some(reference) {
            return Err(refusal(
                "authoring dependency no longer selects its exact current revision",
            ));
        }
        let exact = super::super::closure::exact(conn, reference, limits, &mut used)?;
        objects.insert(
            reference.asset_id,
            (
                exact.asset.revision().kind,
                exact.asset.payload().value().clone(),
            ),
        );
    }
    let mut changed = BTreeSet::new();
    for change in &plan.changes {
        if change.payload_json.len() > limits.blob_bytes {
            return Err(refusal("definition payload exceeds host admission"));
        }
        used = used
            .checked_add(change.payload_json.len())
            .ok_or_else(|| refusal("definition plan size overflow"))?;
        let raw: Value = crate::library_assets::reader_view::read(change.payload_json.as_bytes())?;
        validate_raw_payload(change.payload_json.as_bytes())?;
        let id: Uuid = serde_json::from_value(raw["uuid"].clone())?;
        if !changed.insert(id) {
            return Err(refusal("definition plan repeats a changed identity"));
        }
        if change.kind == AssetKind::Part {
            super::super::purchasing::validate(objects.get(&id).map(|(_, raw)| raw), &raw)?;
        }
        if let Some(base) = &change.base {
            if base.asset_id != id || current(conn, id)?.as_ref() != Some(base) {
                return Err(refusal(
                    "definition plan base no longer selects its exact current revision",
                ));
            }
            if objects
                .get(&id)
                .is_none_or(|(kind, _)| *kind != change.kind)
            {
                return Err(refusal("definition plan base kind differs"));
            }
        } else if super::identity_occupied(conn, id)? {
            return Err(refusal("new definition identity is already occupied"));
        }
        if change.kind == AssetKind::Unit {
            validate_unit_ownership(conn, change.base.as_ref(), &raw)?;
        }
        objects.insert(id, (change.kind, raw));
    }
    if plan.changes.is_empty() || objects.len() > limits.files || used > limits.total_bytes {
        return Err(refusal("definition plan exceeds bounded host admission"));
    }
    let mut graph = crate::pool::LibraryGraph::default();
    let mut edges = BTreeMap::<Uuid, Vec<Uuid>>::new();
    for (id, (kind, raw)) in &objects {
        let mut targets = Vec::new();
        for slot in payload_reference_slots(*kind, raw)? {
            if objects
                .get(&slot.target_id)
                .is_none_or(|(target_kind, _)| *target_kind != slot.kind)
            {
                return Err(refusal(
                    "definition plan has an unavailable or wrong-kind dependency",
                ));
            }
            targets.push(slot.target_id);
        }
        edges.insert(*id, targets);
        if let Some(name) = kind.pool_kind() {
            graph.insert_pool_object(
                name,
                *id,
                format!("sql/{name}/{id}"),
                std::sync::Arc::new(raw.clone()),
            );
        }
    }
    fn walk(
        id: Uuid,
        edges: &BTreeMap<Uuid, Vec<Uuid>>,
        stack: &mut BTreeSet<Uuid>,
        memo: &mut BTreeMap<Uuid, usize>,
        max: usize,
    ) -> Result<usize, EngineError> {
        if let Some(depth) = memo.get(&id) {
            return Ok(*depth);
        }
        if stack.len() >= max || !stack.insert(id) {
            return Err(refusal("definition dependency cycle or excessive depth"));
        }
        let mut depth = 1;
        for child in &edges[&id] {
            depth = depth.max(1 + walk(*child, edges, stack, memo, max)?);
        }
        stack.remove(&id);
        if depth > max {
            return Err(refusal("definition dependency depth exceeds host policy"));
        }
        memo.insert(id, depth);
        Ok(depth)
    }
    let mut memo = BTreeMap::new();
    for id in objects.keys() {
        walk(*id, &edges, &mut BTreeSet::new(), &mut memo, limits.depth)?;
    }
    let report = graph.validation_report();
    if !report.valid {
        return Err(refusal(format!(
            "prospective native library graph is invalid: {report:?}"
        )));
    }
    Ok(())
}
