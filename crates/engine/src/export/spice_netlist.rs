//! Project SPICE netlist using actual placed schematic connectivity and the Part's ordered pins.
use crate::{
    connectivity::native_schematic_net_info,
    error::EngineError,
    pool::simulation::{ModelSource, SimulationModel, identifier},
    substrate::{DesignModel, LibraryBindingRole},
};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;
fn invalid(reason: impl Into<String>) -> EngineError {
    EngineError::Validation(reason.into())
}

fn model_source(def: &SimulationModel) -> Option<String> {
    match &def.source {
        ModelSource::Inline { text } => Some(text.trim().to_owned()),
        ModelSource::External { library } => Some(format!(".include \"{library}\"")),
        ModelSource::Named => None,
    }
}
fn device(def: &SimulationModel, label: &str, nodes: Vec<String>) -> Result<String, EngineError> {
    let prefix = def.designator.as_deref().unwrap_or("X");
    let mut line = vec![if label
        .to_ascii_uppercase()
        .starts_with(&prefix.to_ascii_uppercase())
    {
        label.to_owned()
    } else {
        format!("{prefix}{label}")
    }];
    line.extend(nodes);
    line.push(def.name.clone());
    let keyed = |values: &BTreeMap<String, String>| {
        values
            .iter()
            .map(|(k, v)| (k.to_ascii_uppercase(), v.clone()))
            .collect::<BTreeMap<_, _>>()
    };
    let mut model = keyed(&def.model_parameters);
    let mut instance = keyed(&def.device_parameters);
    if let Some(c) = def.corner.as_ref().and_then(|s| def.corners.get(s)) {
        model.extend(keyed(&c.model_parameters));
        instance.extend(keyed(&c.device_parameters));
    }
    if model.keys().any(|k| instance.contains_key(k)) {
        return Err(invalid("SPICE model and device parameter names collide"));
    }
    if def.model_type != crate::pool::simulation::DeviceKind::Subcircuit && !model.is_empty() {
        return Err(invalid(
            "Primitive model parameter overrides require an explicitly parameterized subcircuit or an inline .MODEL definition containing those values",
        ));
    }
    for (key, value) in model.into_iter().chain(instance) {
        line.push(format!("{key}={value}"))
    }
    Ok(line.join(" "))
}

pub fn export(model: &DesignModel) -> Result<String, EngineError> {
    let sch = crate::substrate::materialized_electrical_schematic(model, &[])?;
    let nets = native_schematic_net_info(model, &sch)?;
    let mut names = BTreeMap::<String, usize>::new();
    for n in &nets {
        *names.entry(n.name.to_ascii_lowercase()).or_default() += 1;
    }
    let mut reserved = names.keys().cloned().collect::<BTreeSet<_>>();
    let mut by_pin: BTreeMap<Uuid, BTreeMap<Vec<Uuid>, String>> = BTreeMap::new();
    for n in nets {
        let name = if identifier(&n.name) && names[&n.name.to_ascii_lowercase()] == 1 {
            n.name
        } else {
            if n.name == "0" {
                return Err(invalid(
                    "Multiple distinct schematic nets claim SPICE ground",
                ));
            }
            let mut candidate = format!("N_{}", n.uuid.simple());
            while !reserved.insert(candidate.to_ascii_lowercase()) {
                candidate.push('_')
            }
            candidate
        };
        for pin in n.pins {
            if by_pin
                .entry(pin.uuid)
                .or_default()
                .insert(pin.instance_path, name.clone())
                .is_some()
            {
                return Err(invalid("SPICE pin belongs to more than one resolved net"));
            }
        }
    }
    let lock: Option<crate::library_assets::lock::ProjectLibraryLock> = if model
        .source_shards
        .iter()
        .any(|s| s.kind == crate::substrate::SourceShardKind::LibraryLock)
    {
        Some(serde_json::from_value(
            model
                .materialized_source_shard_value(crate::substrate::SourceShardKind::LibraryLock)?,
        )?)
    } else {
        None
    };
    let mut sources = BTreeMap::new();
    let mut devices = BTreeMap::new();
    for component in model.component_instances.values() {
        let Some(id) = component.part_ref else {
            continue;
        };
        if component.placed_symbol_refs.is_empty() {
            continue;
        }
        let object = model
            .objects
            .get(&id)
            .filter(|o| o.domain == "pool" && o.kind == "parts")
            .ok_or_else(|| invalid("Schematic Part is unavailable"))?;
        let shard = model
            .source_shards
            .iter()
            .find(|s| s.shard_id == object.source_shard_id)
            .ok_or_else(|| invalid("Schematic Part has no source shard"))?;
        let raw = model.materialized_source_shard_value_by_relative_path(&shard.relative_path)?;
        let Some(simulation) = raw.get("simulation").filter(|v| !v.is_null()) else {
            continue;
        };
        if raw["uuid"].as_str().and_then(|s| s.parse::<Uuid>().ok()) != Some(id) {
            return Err(invalid(
                "Part source identity differs from its placed binding",
            ));
        }
        let def: SimulationModel = serde_json::from_value(simulation.clone())?;
        if !def.enabled {
            continue;
        }
        def.validate()?;
        if let Some(lock) = &lock
            && let Some(pinned) = lock
                .bindings
                .iter()
                .find(|b| b.component_instance_id == component.id)
        {
            if !lock
                .assets
                .iter()
                .any(|s| s.local_object_id == id && s.asset == pinned.component)
            {
                return Err(invalid(
                    "Placed simulation Part and selected library revision differ",
                ));
            }
        }
        for pin in component
            .library_bindings
            .values()
            .filter(|v| v.binding_role == LibraryBindingRole::Part)
        {
            if pin.target_object_id != id || pin.pinned_object_revision != object.object_revision {
                return Err(invalid("Placed SPICE Part revision needs reconciliation"));
            }
        }
        if let Some(src) = model_source(&def) {
            if sources
                .insert(def.name.to_ascii_lowercase(), src.clone())
                .is_some_and(|old| old != src)
            {
                return Err(invalid("Conflicting SPICE model definitions"));
            }
        }
        let members = component
            .placed_symbol_refs
            .iter()
            .map(|id| {
                sch.sheets
                    .values()
                    .find_map(|sheet| sheet.symbols.get(id))
                    .ok_or_else(|| invalid("Missing placed schematic symbol"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let reference = &members[0].reference;
        if !identifier(reference) || members.iter().any(|s| s.reference != *reference) {
            return Err(invalid("SPICE component needs an unambiguous reference"));
        }
        let mut maps = Vec::new();
        for bind in &def.positional_map {
            let mut selected = members
                .iter()
                .filter(|s| s.gate == Some(bind.gate))
                .flat_map(|s| &s.pins)
                .filter(|p| p.library_pin == Some(bind.pin));
            let pin = selected
                .next()
                .ok_or_else(|| invalid("SPICE node map names a missing logical pin"))?;
            if selected.next().is_some() {
                return Err(invalid("SPICE node map names an ambiguous placed pin"));
            }
            maps.push(
                by_pin
                    .get(&pin.uuid)
                    .ok_or_else(|| invalid("SPICE pin has no resolved net"))?,
            );
        }
        let paths: BTreeSet<_> = maps[0].keys().collect();
        if paths.is_empty()
            || maps
                .iter()
                .any(|m| m.keys().collect::<BTreeSet<_>>() != paths)
        {
            return Err(invalid(
                "SPICE pins have different schematic instance paths",
            ));
        }
        for path in paths {
            let mut label = reference.clone();
            for id in path {
                label.push('_');
                label.push_str(&id.simple().to_string());
            }
            let line = device(&def, &label, maps.iter().map(|m| m[path].clone()).collect())?;
            let key = line.split_whitespace().next().unwrap().to_ascii_lowercase();
            if devices.insert(key, line).is_some() {
                return Err(invalid("Duplicate placed SPICE device name"));
            }
        }
    }
    let mut lines = vec!["* Datum EDA schematic".to_owned()];
    lines.extend(sources.into_values().collect::<BTreeSet<_>>());
    lines.extend(devices.into_values());
    lines.push(".end".into());
    Ok(lines.join("\n") + "\n")
}
