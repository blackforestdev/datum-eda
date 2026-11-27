//! Ordered electrical binding and authored SPICE model data owned by a Part.
use super::PadMapEntry;
use crate::error::EngineError;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceKind {
    Subcircuit,
    Primitive,
    Behavioural,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ModelSource {
    Inline { text: String },
    External { library: String },
    Named,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelRights {
    pub source: String,
    pub rights: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ModelCorner {
    #[serde(default)]
    pub device_parameters: BTreeMap<String, String>,
    #[serde(default)]
    pub model_parameters: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimulationModel {
    pub model_type: DeviceKind,
    pub name: String,
    /// SPICE device designator, e.g. Q for a primitive transistor.
    #[serde(default)]
    pub designator: Option<String>,
    pub source: ModelSource,
    pub positional_map: Vec<PadMapEntry>,
    #[serde(default)]
    pub device_parameters: BTreeMap<String, String>,
    #[serde(default)]
    pub model_parameters: BTreeMap<String, String>,
    #[serde(default)]
    pub corners: BTreeMap<String, ModelCorner>,
    #[serde(default)]
    pub corner: Option<String>,
    pub enabled: bool,
    pub provenance: ModelRights,
}

pub(crate) fn identifier(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.+-".contains(&b))
}

impl SimulationModel {
    pub(crate) fn validate(&self) -> Result<(), EngineError> {
        let invalid = |reason: &str| {
            EngineError::Validation(format!("Invalid Part simulation model: {reason}"))
        };
        if !identifier(&self.name)
            || self.provenance.source.trim().is_empty()
            || self.provenance.rights.trim().is_empty()
        {
            return Err(invalid(
                "model requires a name, provenance and redistribution rights",
            ));
        }
        if self.positional_map.is_empty()
            || self
                .positional_map
                .iter()
                .map(|p| (p.gate, p.pin))
                .collect::<BTreeSet<_>>()
                .len()
                != self.positional_map.len()
        {
            return Err(invalid(
                "positional node map must contain distinct gate/pin bindings",
            ));
        }
        if let Some(prefix) = &self.designator {
            if prefix.len() != 1
                || !prefix.as_bytes()[0].is_ascii_alphabetic()
                || (self.model_type == DeviceKind::Subcircuit && !prefix.eq_ignore_ascii_case("x"))
            {
                return Err(invalid("invalid SPICE designator"));
            }
        } else if self.model_type != DeviceKind::Subcircuit {
            return Err(invalid(
                "missing primitive or behavioural device designator",
            ));
        }
        match &self.source {
            ModelSource::Inline { text } if text.trim().is_empty() => {
                return Err(invalid("empty inline model source"));
            }
            ModelSource::External { library }
                if library.trim().is_empty() || library.contains(['\r', '\n', '"']) =>
            {
                return Err(invalid("invalid external library reference"));
            }
            _ => {}
        }
        if self.model_type == DeviceKind::Subcircuit
            && let ModelSource::Inline { text } = &self.source
        {
            let mut logical = Vec::<String>::new();
            for raw in text.lines() {
                let line = raw.trim();
                if let Some(rest) = line.strip_prefix('+')
                    && let Some(previous) = logical.last_mut()
                {
                    previous.push(' ');
                    previous.push_str(rest);
                } else {
                    logical.push(line.to_owned())
                }
            }
            let mut headers = logical
                .iter()
                .map(|line| line.split_whitespace())
                .filter(|words| {
                    let mut w = words.clone();
                    w.next().is_some_and(|a| a.eq_ignore_ascii_case(".subckt"))
                        && w.next().is_some_and(|a| a.eq_ignore_ascii_case(&self.name))
                });
            let header = headers
                .next()
                .ok_or_else(|| invalid("inline source does not define the selected subcircuit"))?;
            let count = header
                .skip(2)
                .take_while(|word| {
                    !word.eq_ignore_ascii_case("params:")
                        && !word.contains('=')
                        && !word.starts_with([';', '$'])
                })
                .count();
            if headers.next().is_some() || count != self.positional_map.len() {
                return Err(invalid(
                    "inline subcircuit terminal count or identity differs from the declared map",
                ));
            }
        }
        if self
            .corner
            .as_ref()
            .is_some_and(|c| !self.corners.contains_key(c))
        {
            return Err(invalid("selected corner is missing"));
        }
        for parameters in [&self.device_parameters, &self.model_parameters]
            .into_iter()
            .chain(
                self.corners
                    .values()
                    .flat_map(|c| [&c.device_parameters, &c.model_parameters]),
            )
        {
            if parameters
                .keys()
                .map(|k| k.to_ascii_uppercase())
                .collect::<BTreeSet<_>>()
                .len()
                != parameters.len()
                || parameters
                    .iter()
                    .any(|(k, v)| !identifier(k) || v.trim().is_empty() || v.contains(['\r', '\n']))
            {
                return Err(invalid("invalid parameter name or value"));
            }
        }
        Ok(())
    }
}

pub(crate) fn validate_bindings(
    graph: &super::LibraryGraph,
    raw: &serde_json::Value,
) -> Result<(), EngineError> {
    let Some(value) = raw.get("simulation").filter(|v| !v.is_null()) else {
        return Ok(());
    };
    let model: SimulationModel = serde_json::from_value(value.clone())?;
    model.validate()?;
    let entity: uuid::Uuid = serde_json::from_value(raw["entity"].clone())?;
    for pin in &model.positional_map {
        let found = graph
            .entities
            .get(&entity)
            .and_then(|e| e["gates"].get(pin.gate.to_string()))
            .and_then(|g| g["unit"].as_str())
            .and_then(|s| s.parse::<uuid::Uuid>().ok())
            .and_then(|id| graph.units.get(&id))
            .and_then(|unit| unit["pins"].get(pin.pin.to_string()));
        if found
            .and_then(|p| p["uuid"].as_str())
            .and_then(|s| s.parse::<uuid::Uuid>().ok())
            != Some(pin.pin)
        {
            return Err(EngineError::Validation(format!(
                "SPICE binding {}:{} does not resolve on the Part Entity",
                pin.gate, pin.pin
            )));
        }
    }
    Ok(())
}
