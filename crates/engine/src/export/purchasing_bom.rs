//! IPC-2578 BOM projection over resolved project placements and exact selected Parts.
use crate::error::EngineError;
use crate::library_assets::lock::ProjectLibraryLock;
use crate::pool::part_qualification::{PartQualification, QualificationState};
use crate::substrate::{DesignModel, SourceShardKind};
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::Path};
use uuid::Uuid;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BomEncoding {
    Grouped,
    PerReference,
}

pub struct Placement {
    pub occurrence: Option<Uuid>,
    pub part: Uuid,
    pub package: Uuid,
    pub reference: String,
    pub value: String,
    pub owner: Option<Uuid>,
}
struct Candidate {
    id: Uuid,
    entity: Uuid,
    package: Uuid,
    contacts: assembly::Contacts,
    pin_numbers: Value,
    name: String,
    manufacturer: Option<String>,
    description: String,
    value: String,
    footprint: Option<Uuid>,
    datasheet: Option<String>,
    qualification: PartQualification,
    basis: Option<String>,
    unavailable: bool,
}
fn invalid(s: impl Into<String>) -> EngineError {
    EngineError::Validation(s.into())
}

fn candidates(
    model: &DesignModel,
    root: &Path,
    store: Option<&Path>,
    placements: &[Placement],
) -> Result<BTreeMap<Uuid, Candidate>, EngineError> {
    let mut selected = BTreeMap::new();
    let mut authorities = BTreeMap::<String, Uuid>::new();
    if model
        .source_shards
        .iter()
        .any(|s| s.kind == SourceShardKind::LibraryLock)
    {
        use crate::substrate::library_asset_resolver::{read_state, resolve_state, server_policy};
        let limits = server_policy()?;
        let snapshot = resolve_state(root, &read_state(root, limits)?, &BTreeMap::new(), limits)?;
        let lock: ProjectLibraryLock = serde_json::from_value(
            model.materialized_source_shard_value(SourceShardKind::LibraryLock)?,
        )?;
        if snapshot.lock() != &lock
            || serde_json::to_value(snapshot.catalog())?
                != model.materialized_source_shard_value(SourceShardKind::LibraryCatalog)?
        {
            return Err(invalid(
                "Project library selection changed during BOM export",
            ));
        }
        if let Some(v) = snapshot
            .manifest()
            .extensions
            .as_ref()
            .and_then(|x| x.get("datum.qualification_stores"))
        {
            authorities = serde_json::from_value(v.clone())?;
        }
        for row in &lock.assets {
            selected.insert(row.local_object_id, row.asset.clone());
        }
        for placement in placements {
            let (id, owner) = (&placement.part, &placement.owner);
            if let Some(owner) = owner {
                if let Some(binding) = lock
                    .bindings
                    .iter()
                    .find(|b| b.component_instance_id == *owner)
                    && (binding.component.asset_id != *id
                        || selected.get(id) != Some(&binding.component))
                {
                    return Err(invalid(
                        "Placed ComponentInstance pins a different Part revision",
                    ));
                }
                let ci = model
                    .component_instances
                    .get(owner)
                    .ok_or_else(|| invalid("Missing placed ComponentInstance"))?;
                for pin in ci
                    .library_bindings
                    .values()
                    .filter(|b| b.binding_role == crate::substrate::LibraryBindingRole::Part)
                {
                    if pin.target_object_id != *id
                        || model
                            .objects
                            .get(id)
                            .is_none_or(|o| o.object_revision != pin.pinned_object_revision)
                    {
                        return Err(invalid(
                            "Placed Part revision needs reconciliation before BOM export",
                        ));
                    }
                }
            }
        }
    }
    let payload = |obj: &crate::substrate::DomainObject| -> Result<Value, EngineError> {
        let source = model
            .source_shards
            .iter()
            .find(|s| s.shard_id == obj.source_shard_id && s.kind == SourceShardKind::Pool)
            .ok_or_else(|| invalid("Part lacks its resolved Pool source"))?;
        model.materialized_source_shard_value_by_relative_path(&source.relative_path)
    };
    let mut families = std::collections::BTreeSet::new();
    let mut placed = std::collections::BTreeSet::new();
    for placement in placements {
        if let Some(obj) = model.objects.get(&placement.part) {
            let raw = payload(obj)?;
            let entity: Uuid = serde_json::from_value(raw["entity"].clone())?;
            families.insert((entity, placement.package));
            placed.insert(placement.part);
        }
    }
    let mut descriptor = None;
    let mut out = BTreeMap::new();
    for (id, obj) in &model.objects {
        if obj.domain != "pool" || obj.kind != "parts" {
            continue;
        }
        let raw = payload(obj)?;
        let entity: Uuid = serde_json::from_value(raw["entity"].clone())?;
        let package: Uuid = serde_json::from_value(raw["package"].clone())?;
        if !placed.contains(id) && !families.contains(&(entity, package)) {
            continue;
        }
        if descriptor.is_none()
            && selected.contains_key(id)
            && let Some(path) = store
        {
            descriptor = Some(crate::api::Engine::library_store_request(
                path,
                json!({"action":"describe"}),
            )?);
        }
        let mut qualification = PartQualification::validate(&raw)?;

        let mut basis = None;
        let mut unavailable = false;
        let identity = if let Some(asset) = selected.get(id) {
            if let (Some(path), Some(d)) = (store, &descriptor)
                && authorities
                    .get(asset.revision_id.as_str())
                    .is_some_and(|authority| {
                        Some(authority.to_string()).as_deref() == d["store_id"].as_str()
                    })
            {
                let read = crate::api::Engine::library_store_request(
                    path,
                    json!({"action":"get","store_id":d["store_id"],"asset":asset}),
                )?;
                let m = &read["metadata"];
                qualification = serde_json::from_value(m.clone())?;
                basis = m["qualification_state_basis"].as_str().map(str::to_owned);
                (
                    m["mpn"].as_str().map(str::to_owned),
                    m["manufacturer"].as_str().map(str::to_owned),
                )
            } else {
                unavailable = true;
                (None, None)
            }
        } else {
            (
                crate::library_store::part_identity(&raw, "mpn"),
                crate::library_store::part_identity(&raw, "manufacturer"),
            )
        };
        if identity.0.is_none() || identity.1.is_none() {
            unavailable = true
        }
        out.insert(
            *id,
            Candidate {
                id: *id,
                entity,
                package,
                contacts: assembly::default_contacts(model, &raw)?,
                pin_numbers: raw
                    .get("pin_number_overrides")
                    .cloned()
                    .unwrap_or_else(|| json!({})),
                name: identity.0.unwrap_or_else(|| {
                    raw["name"]
                        .as_str()
                        .filter(|s| !s.trim().is_empty())
                        .map(str::to_owned)
                        .unwrap_or_else(|| id.to_string())
                }),
                manufacturer: identity.1,
                description: raw["description"].as_str().unwrap_or_default().into(),
                value: raw["value"].as_str().unwrap_or_default().into(),
                footprint: serde_json::from_value(raw["default_footprint"].clone())?,
                datasheet: crate::library_store::part_identity(&raw, "datasheet"),
                qualification,
                basis,
                unavailable,
            },
        );
    }
    if let (Some(path), Some(before)) = (store, descriptor) {
        let after = crate::api::Engine::library_store_request(path, json!({"action":"describe"}))?;
        if before["generation"] != after["generation"] || before["store_id"] != after["store_id"] {
            return Err(invalid(
                "Library qualification changed during BOM export; retry",
            ));
        }
    }
    Ok(out)
}

fn eligibility(part: &Candidate, layers: Option<i64>) -> Result<Option<String>, String> {
    let q = &part.qualification;
    match q
        .qualification_state
        .unwrap_or(QualificationState::Unrecognized)
    {
        QualificationState::Approved if !part.unavailable => Ok(None),
        QualificationState::Conditional => {
            let condition = q.qualification_condition.as_ref();
            let text = condition
                .and_then(|c| serde_json::to_string(c).ok())
                .unwrap_or_default();
            match condition.and_then(|c| c.evaluate(layers)) {
                Some(true) if !part.unavailable => Ok(Some(text)),
                Some(true) => Err("purchasing identity unavailable".into()),
                Some(false) => Err(format!("unmet condition {text}")),
                None => Err(format!("condition not evaluable {text}")),
            }
        }
        QualificationState::Approved => Err("purchasing identity unavailable".into()),
        other => Err(part.basis.clone().unwrap_or_else(|| {
            serde_json::to_value(other)
                .unwrap_or(Value::Null)
                .as_str()
                .unwrap_or("unrecognized")
                .into()
        })),
    }
}
fn attr(value: &str) -> String {
    quick_xml::escape::escape(value)
        .replace('\t', "&#x9;")
        .replace('\n', "&#xA;")
        .replace('\r', "&#xD;")
}

pub fn render(
    model: &DesignModel,
    root: &Path,
    placements: &[Placement],
    encoding: BomEncoding,
    store: Option<&Path>,
    commercial_cache: Option<&Path>,
) -> Result<(String, usize), EngineError> {
    let observations = super::commercial_cache::read(commercial_cache)?;
    let parts = candidates(model, root, store, placements)?;
    let board = model.materialized_source_shard_value(SourceShardKind::BoardRoot)?;
    let layers = serde_json::from_value::<crate::board::Stackup>(board["stackup"].clone())
        .ok()
        .and_then(|s| {
            let mut ids = std::collections::BTreeSet::new();
            if !s.layers.iter().all(|l| ids.insert(l.id)) {
                return None;
            }
            i64::try_from(
                s.layers
                    .iter()
                    .filter(|l| l.layer_type == crate::board::StackupLayerType::Copper)
                    .count(),
            )
            .ok()
        });
    let mut groups = BTreeMap::<_, Vec<&str>>::new();
    for placement in placements {
        let reference = placement.reference.as_str();
        let part = parts
            .get(&placement.part)
            .ok_or_else(|| invalid("BOM placement Part is unavailable"))?;
        let physical = assembly::selected(model, &board, placement, part)?;
        groups
            .entry((
                placement.part,
                placement.package,
                physical,
                placement.value.as_str(),
                (encoding == BomEncoding::PerReference).then_some(reference),
            ))
            .or_default()
            .push(reference);
    }
    let mut master = BTreeMap::new();
    let mut items = String::new();
    let count = groups.len();
    let mut requirements = String::new();
    for (sequence, ((id, package, physical, value, _), mut refs)) in groups.into_iter().enumerate()
    {
        let part = parts
            .get(&id)
            .ok_or_else(|| invalid(format!("Placed Part {id} is unavailable")))?;
        let line = format!("line{}", sequence + 1);
        requirements.push_str(&format!("<Item itemIdentifier=\"{}\" itemUniqueIdentifier=\"{line}\" IsTopLevel=\"No\" description=\"{}\"/>\n",attr(&part.name),attr(&part.description)));
        let mut eligible = Vec::new();
        let mut notes = Vec::new();
        if !value.is_empty() {
            notes.push(format!("value {value}"))
        }
        if let Some(fp) = physical.land {
            notes.push(format!("footprint {fp}"))
        }
        if let Some(ds) = &part.datasheet {
            notes.push(format!("datasheet {ds}"))
        }
        for p in parts.values().filter(|v| {
            v.entity == part.entity
                && v.package == package
                && v.value == part.value
                && (v.id == part.id
                    || (v.footprint.unwrap_or(v.package) == physical.land.unwrap_or(package)
                        && v.contacts == physical.contacts))
                && v.pin_numbers == part.pin_numbers
        }) {
            match eligibility(p, layers) {
                Ok(condition) => {
                    eligible.push(p);
                    if let Some(manufacturer) = &p.manufacturer
                        && let Some(facts) =
                            observations.get(&(p.id, manufacturer.clone(), p.name.clone()))
                    {
                        notes.extend(facts.iter().map(|fact| format!("{} {fact}", p.name)));
                    }
                    if let Some(c) = condition {
                        notes.push(format!("{} satisfied condition {c}", p.name));
                    }
                }
                Err(reason) => notes.push(format!("excluded {} ({}) — {reason}", p.name, p.id)),
            }
        }
        eligible.sort_by_key(|p| {
            (
                p.qualification.preference_rank.is_none(),
                p.qualification.preference_rank,
                p.qualification.deprecated_preference,
                p.id,
            )
        });
        items.push_str(&format!("<BillOfMaterialItem BillOfMaterialItemIdentifier=\"{}\" billOfMaterialItemUniqueIdentifier=\"{line}\" itemQuantity=\"{}\" notes=\"{}\"><ReferenceDesignators>",attr(&part.name),refs.len(),attr(&notes.join("; "))));
        refs.sort();
        for r in refs {
            items.push_str(&format!(
                "<ReferenceDesignator referenceDesignatorName=\"{}\"/>",
                attr(r)
            ))
        }
        items.push_str("</ReferenceDesignators>");
        if !eligible.is_empty() {
            items.push_str("<AlternateItems>");
            for p in eligible {
                master.insert(p.id, p);
                let rank = p
                    .qualification
                    .preference_rank
                    .map(|v| format!(" globalPreferredStatusCode=\"{v}\""))
                    .unwrap_or_default();
                items.push_str(&format!(
                    "<AlternateItem itemIdentifier=\"{}\" itemUniqueIdentifier=\"p{}\"{rank}/>",
                    attr(&p.name),
                    p.id
                ))
            }
            items.push_str("</AlternateItems>");
        }
        items.push_str("</BillOfMaterialItem>\n");
    }
    let mut xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<ProductDataeXchangePackage><Items><Item itemIdentifier=\"{}\" itemUniqueIdentifier=\"design{}\" IsTopLevel=\"Yes\"><BillOfMaterial>\n{items}</BillOfMaterial></Item>\n",
        attr(&model.project.name),
        model.project.project_id
    );
    xml.push_str(&requirements);
    for (id, p) in master {
        xml.push_str(&format!("<Item itemIdentifier=\"{}\" itemUniqueIdentifier=\"p{id}\" IsTopLevel=\"No\" description=\"{}\">",attr(&p.name),attr(&p.description)));
        if let Some(name) = p.manufacturer.as_deref()
            && eligibility(p, layers).is_ok()
        {
            xml.push_str(&format!("<ApprovedManufacturerList><ApprovedManufacturerListItem manufacturerPartIdentifier=\"{}\" manufacturedBy=\"{}\"/></ApprovedManufacturerList>",attr(&p.name),attr(name)));
        }
        xml.push_str("</Item>\n");
    }
    xml.push_str("</Items></ProductDataeXchangePackage>\n");
    if xml
        .chars()
        .any(|c| !matches!(c as u32,0x9|0xA|0xD|0x20..=0xD7FF|0xE000..=0xFFFD|0x10000..=0x10FFFF))
    {
        return Err(invalid("BOM field contains a character outside XML 1.0"));
    }
    Ok((xml, count))
}

mod assembly;
