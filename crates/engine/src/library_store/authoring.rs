//! Source-neutral native form plans over exact, generation-qualified SQL sources.
//! Planning never creates a synthetic Project or writes library content.
use super::*;
use crate::{
    api::native_write::library_gui::{LibraryDefinitionRequest, payload},
    library_assets::{AssetKind, encode_metadata, payload_reference_slots},
    substrate::library_asset_resolver::{LibraryAssetLimits, server_policy},
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
#[path = "authoring_affected.rs"]
mod affected;
#[path = "authoring_source_geometry.rs"]
mod source_geometry;

#[derive(Clone, Serialize)]
pub(crate) struct DefinitionChange {
    pub(crate) kind: AssetKind,
    pub(crate) base: Option<AssetRevisionRef>,
    pub(crate) payload_json: String,
}

pub(crate) struct DefinitionPlan {
    pub(crate) changes: Vec<DefinitionChange>,
    pub(crate) dependencies: Vec<AssetRevisionRef>,
    pub(crate) preview_digest: AssetDigest,
}

fn kind(name: &str) -> Result<AssetKind, EngineError> {
    [
        AssetKind::Unit,
        AssetKind::Symbol,
        AssetKind::Entity,
        AssetKind::Package,
        AssetKind::Padstack,
        AssetKind::Footprint,
        AssetKind::Part,
        AssetKind::PinPadMap,
        AssetKind::Graphic,
        AssetKind::SheetFrame,
    ]
    .into_iter()
    .find(|kind| kind.pool_kind() == Some(name))
    .ok_or_else(|| refusal("unsupported native library authoring kind"))
}

struct Sources<'a> {
    conn: &'a Connection,
    limits: LibraryAssetLimits,
    references: BTreeMap<Uuid, AssetRevisionRef>,
    objects: BTreeMap<Uuid, (AssetKind, Value)>,
    precise_sources: BTreeMap<Uuid, Box<[u8]>>,
    bytes: usize,
}

impl Sources<'_> {
    fn load(&mut self, reference: &AssetRevisionRef) -> Result<(), EngineError> {
        self.load_roots(std::slice::from_ref(reference))
    }

    fn load_roots(&mut self, selected: &[AssetRevisionRef]) -> Result<(), EngineError> {
        if selected
            .iter()
            .all(|reference| self.references.get(&reference.asset_id) == Some(reference))
        {
            return Ok(());
        }
        let mut roots = selected.to_vec();
        for reference in selected {
            if let Some(owner) = v2::contextual_owner(self.conn, reference)? {
                roots.push(owner);
            }
        }
        roots.sort();
        roots.dedup();
        let snapshot = closure::resolve(self.conn, &roots, self.limits)?;
        for (reference, asset) in &snapshot.assets {
            if let Some(previous) = self.references.get(&reference.asset_id) {
                if previous != reference {
                    return Err(refusal(
                        "selected definitions require conflicting exact revisions",
                    ));
                }
                continue;
            }
            let bytes = asset.payload().raw_bytes();
            self.bytes = self
                .bytes
                .checked_add(bytes.len())
                .ok_or_else(|| refusal("authoring source byte count overflow"))?;
            if self.bytes > self.limits.total_bytes || self.references.len() >= self.limits.files {
                return Err(refusal(
                    "selected authoring sources exceed the host job policy",
                ));
            }
            if !crate::library_assets::payload_edit::same_payload(
                bytes,
                &serde_json::to_vec(asset.payload().value())?,
            )? {
                self.precise_sources
                    .insert(reference.asset_id, bytes.into());
            }
            self.objects.insert(
                reference.asset_id,
                (asset.revision().kind, asset.payload().value().clone()),
            );
            self.references
                .insert(reference.asset_id, reference.clone());
        }
        Ok(())
    }

    fn read(&mut self, id: Uuid, expected: &str) -> Result<Value, EngineError> {
        if !self.objects.contains_key(&id) {
            let reference = v2::current(self.conn, id)?
                .ok_or_else(|| refusal("selected library definition has no current revision"))?;
            self.load(&reference)?;
        }
        let (kind, raw) = self
            .objects
            .get(&id)
            .ok_or_else(|| refusal("selected library definition is unavailable"))?;
        if kind.pool_kind() != Some(expected) || raw["uuid"] != json!(id) {
            return Err(refusal(
                "selected definition has a different kind or identity",
            ));
        }
        Ok(raw.clone())
    }
}

pub(crate) fn plan(
    conn: &Connection,
    expected_generation: u64,
    base: Option<AssetRevisionRef>,
    definition: LibraryDefinitionRequest,
) -> Result<DefinitionPlan, EngineError> {
    if schema_v2::version(conn)? != 2 {
        return Err(refusal(
            "explicitly upgrade the native library before authoring",
        ));
    }
    if generation(conn)? != expected_generation {
        return Err(refusal("stale library definition generation"));
    }
    if definition.pool_path != "pool" {
        return Err(refusal(
            "Library authoring requires the canonical pool target",
        ));
    }
    let limits = server_policy()?;
    let definition_json = serde_json::to_string(&definition)?;
    if definition_json.len() > limits.blob_bytes {
        return Err(refusal("definition intent exceeds the host payload policy"));
    }
    if definition.fields.contains_key("restore_source_geometry") {
        return source_geometry::plan(conn, expected_generation, base, &definition, limits);
    }
    let primary_kind = kind(&definition.kind)?;
    let mut sources = Sources {
        conn,
        limits,
        references: BTreeMap::new(),
        objects: BTreeMap::new(),
        precise_sources: BTreeMap::new(),
        bytes: 0,
    };
    let previous = if let Some(reference) = &base {
        if reference.asset_id != definition.object_id
            || v2::current(conn, reference.asset_id)?.as_ref() != Some(reference)
        {
            return Err(refusal(
                "the edited definition is no longer the current exact revision",
            ));
        }
        sources.load(reference)?;
        Some(sources.read(reference.asset_id, &definition.kind)?)
    } else {
        if v2::identity_occupied(conn, definition.object_id)? {
            return Err(refusal("new definition requires a fresh unowned identity"));
        }
        None
    };
    let (mut object, auxiliary) = payload::definition(
        &definition,
        previous,
        |id, kind| sources.read(id, kind),
        |id| v2::identity_occupied(conn, id),
    )?;
    if primary_kind == AssetKind::Part {
        super::purchasing::record_form_input(
            &mut object,
            sources
                .objects
                .get(&definition.object_id)
                .map(|(_, raw)| raw),
            &definition.fields,
        );
    }
    let mut pending = vec![(primary_kind, base.clone(), object)];
    for (name, object) in auxiliary {
        let id: Uuid = serde_json::from_value(object["uuid"].clone())?;
        let reference = v2::current(conn, id)?
            .ok_or_else(|| refusal("dependent definition has no current exact revision"))?;
        sources.load(&reference)?;
        pending.push((kind(name)?, Some(reference), object));
    }
    let created: BTreeSet<Uuid> = pending
        .iter()
        .filter(|(_, base, _)| base.is_none())
        .map(|(_, _, raw)| serde_json::from_value(raw["uuid"].clone()))
        .collect::<Result<_, _>>()?;
    // Every new reference is read through the same exact source provider; owned
    // pin/pad/gate identities are not mistaken for independent assets.
    for (kind, _, object) in &pending {
        for slot in payload_reference_slots(*kind, object)? {
            if !created.contains(&slot.target_id) {
                sources.read(
                    slot.target_id,
                    slot.kind
                        .pool_kind()
                        .ok_or_else(|| refusal("unsupported form resource reference"))?,
                )?;
            }
        }
    }
    let mut affected = BTreeSet::new();
    for (_, reference, _) in &pending {
        if let Some(reference) = reference {
            affected.extend(v2::affected(conn, reference, limits.files)?);
        }
    }
    sources.load_roots(&affected.into_iter().collect::<Vec<_>>())?;
    let mut prospective = sources.objects.clone();
    for (kind, _, object) in &pending {
        prospective.insert(
            serde_json::from_value(object["uuid"].clone())?,
            (*kind, object.clone()),
        );
    }
    let mut graph = crate::pool::LibraryGraph::default();
    let mut counts = BTreeMap::new();
    for (id, (kind, object)) in &prospective {
        if let Some(name) = kind.pool_kind() {
            graph.insert_pool_object(name, *id, format!("sql/{name}/{id}"), object.clone());
            counts.insert(*id, 1);
        }
    }
    if base.is_some() {
        payload::validate_relationships(
            &definition,
            &pending[0].2,
            &mut graph,
            &counts,
            |owner, member| {
                sources.references.get(&owner).is_some_and(|reference| {
                    v2::identity_owned(conn, reference, member).unwrap_or(false)
                })
            },
        )?;
    }
    let changes = pending
        .into_iter()
        .map(|(kind, base, raw)| {
            let payload_json = match base
                .as_ref()
                .and_then(|r| sources.precise_sources.get(&r.asset_id))
            {
                Some(original) => crate::library_assets::payload_edit::encode_edit(original, &raw)?,
                None => serde_json::to_string(&raw)?,
            };
            Ok(DefinitionChange {
                kind,
                base,
                payload_json,
            })
        })
        .collect::<Result<Vec<_>, EngineError>>()?;
    let dependencies: Vec<_> = sources.references.into_values().collect();
    let store_id: String = conn.query_row(
        "SELECT store_uuid FROM store_metadata WHERE singleton=1",
        [],
        |row| row.get(0),
    )?;
    let preview_digest = AssetDigest::blob(&encode_metadata(&json!({
        "domain":"datum-library-definition-plan-v1","store_id":store_id,
        "generation":expected_generation,"definition_json":definition_json,
        "changes":changes,"dependencies":dependencies,
    }))?);
    let plan = DefinitionPlan {
        changes,
        dependencies,
        preview_digest,
    };
    v2::validate_definition_plan(conn, &plan, limits)?;
    if generation(conn)? != expected_generation {
        return Err(refusal("library changed during definition planning"));
    }
    Ok(plan)
}

pub(crate) fn preview(
    conn: &Connection,
    expected_generation: u64,
    base: Option<AssetRevisionRef>,
    definition: LibraryDefinitionRequest,
) -> Result<Value, EngineError> {
    let tx = conn.unchecked_transaction()?;
    let source_repair = definition.fields.contains_key("restore_source_geometry");
    let plan = plan(&tx, expected_generation, base, definition)?;
    if source_repair && plan.changes.is_empty() {
        tx.commit()?;
        return Ok(
            json!({"generation":expected_generation,"changes":[],"affected_users":[],
            "preview_digest":plan.preview_digest}),
        );
    }
    let primary = plan
        .changes
        .first()
        .ok_or_else(|| refusal("empty definition plan"))?;
    let changes = plan
        .changes
        .iter()
        .map(|change| {
            let raw: Value =
                crate::library_assets::reader_view::read(change.payload_json.as_bytes())?;
            let mut row = json!({"kind":change.kind,"asset_id":raw["uuid"],
            "name":raw["name"].as_str().unwrap_or("Library definition"),
            "action":if change.base.is_some() { "revise" } else { "create" }});
            if source_repair {
                row["base"] = json!(change.base);
                let base = change
                    .base
                    .as_ref()
                    .ok_or_else(|| refusal("missing repair base"))?;
                let previous = closure::exact(&tx, base, server_policy()?, &mut 0)?;
                let before = previous.asset.payload().value();
                let mut fields = serde_json::Map::new();
                for key in before
                    .as_object()
                    .into_iter()
                    .flatten()
                    .map(|(k, _)| k)
                    .chain(raw.as_object().into_iter().flatten().map(|(k, _)| k))
                {
                    if before.get(key) != raw.get(key) {
                        fields.insert(
                            key.clone(),
                            json!({"before":before.get(key),"after":raw.get(key)}),
                        );
                    }
                }
                row["fields"] = Value::Object(fields);
            }
            Ok(row)
        })
        .collect::<Result<Vec<_>, EngineError>>()?;
    let direct = changes
        .iter()
        .map(|change| serde_json::from_value(change["asset_id"].clone()))
        .collect::<Result<BTreeSet<Uuid>, _>>()?;
    let affected_users = affected::rows(&tx, &plan, &direct, server_policy()?.files)?;
    let store_id: String = tx.query_row(
        "SELECT store_uuid FROM store_metadata WHERE singleton=1",
        [],
        |row| row.get(0),
    )?;
    let value = json!({"store_id":store_id,"generation":expected_generation,
        "kind":primary.kind,"payload_json":primary.payload_json,"base":primary.base,
        "preview_digest":plan.preview_digest,"changes":changes,
        "affected_user_count":affected_users.len(),"affected_users":affected_users,"findings":[]});
    tx.commit()?;
    Ok(value)
}

#[cfg(test)]
#[path = "authoring_tests.rs"]
mod tests;
