//! Exact, sparse printed-number overrides on the Part's Unit bindings.
use super::library_graph::LibraryGraph;
use crate::error::EngineError;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

pub type Numbers = HashMap<Uuid, HashMap<Uuid, String>>;

pub fn read(part: &Value) -> Result<Numbers, EngineError> {
    let Some(value) = part.get("pin_number_overrides") else {
        return Ok(Numbers::new());
    };
    let bad = || {
        EngineError::Validation(
            "Expected unique Unit and pin identities with nonempty pin numbers".into(),
        )
    };
    let mut bindings = Numbers::new();
    for (key, rows) in value.as_object().ok_or_else(bad)? {
        let unit = key.parse().map_err(|_| bad())?;
        let mut pins = HashMap::new();
        for (key, number) in rows.as_object().ok_or_else(bad)? {
            let id = key.parse().map_err(|_| bad())?;
            let number = number
                .as_str()
                .filter(|n| !n.trim().is_empty())
                .ok_or_else(bad)?;
            if pins.insert(id, number.to_owned()).is_some() {
                return Err(bad());
            }
        }
        if bindings.insert(unit, pins).is_some() {
            return Err(bad());
        }
    }
    Ok(bindings)
}

pub(crate) fn validate(graph: &LibraryGraph, part: &Value) -> Result<(), EngineError> {
    let bindings = read(part)?;
    if bindings.is_empty() {
        return Ok(());
    }
    let entity: Uuid = serde_json::from_value(part["entity"].clone())?;
    let gates = graph
        .entities
        .get(&entity)
        .and_then(|e| e["gates"].as_object())
        .ok_or_else(|| {
            EngineError::Validation("Numbered Part needs an Entity with gates".into())
        })?;
    let allowed: HashSet<Uuid> = gates
        .values()
        .filter_map(|g| g["unit"].as_str()?.parse().ok())
        .collect();
    for (unit, numbers) in bindings {
        let pins = graph
            .units
            .get(&unit)
            .filter(|_| allowed.contains(&unit))
            .and_then(|u| u["pins"].as_object())
            .ok_or_else(|| {
                EngineError::Validation(format!(
                    "Part number override references unavailable Unit {unit}"
                ))
            })?;
        let mut ids = HashSet::<Uuid>::new();
        for (key, pin) in pins {
            let id: Uuid = key
                .parse()
                .map_err(|_| EngineError::Validation(format!("Invalid logical pin key {key}")))?;
            if Some(id) != pin["uuid"].as_str().and_then(|k| k.parse().ok()) || !ids.insert(id) {
                return Err(EngineError::Validation(format!(
                    "Invalid logical pin identity on Unit {unit}"
                )));
            }
        }
        if numbers.keys().any(|id| !ids.contains(id)) {
            return Err(EngineError::Validation(format!(
                "Part number override addresses an unknown pin of Unit {unit}"
            )));
        }
    }
    Ok(())
}
