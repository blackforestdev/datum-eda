//! Resolve the Package selected by each placement's actual materialization history.
use super::fabrication_constraint::Measurement;
use crate::error::EngineError;
use crate::substrate::{DesignModel, component_pad_source};
use serde::Serialize;
use std::collections::BTreeMap;
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct PackageThickness {
    pub placement: Uuid,
    pub package: Uuid,
    pub requirement: Measurement,
    pub actual_nm: i64,
    pub satisfied: Option<bool>,
}

pub fn placed(
    model: &DesignModel,
    board: &serde_json::Value,
) -> Result<Vec<PackageThickness>, EngineError> {
    let stack = serde_json::from_value(board["stackup"].clone())?;
    let mut results = Vec::new();
    let mut requirements = BTreeMap::new();
    for key in board["packages"]
        .as_object()
        .into_iter()
        .flat_map(|rows| rows.keys())
    {
        let id = Uuid::parse_str(key)
            .map_err(|_| EngineError::Validation("Invalid package placement identity".into()))?;
        let Some(raw) = component_pad_source::placement_producer(model, id)?
            .and_then(|m| m.pointer("/pad_source_transition/target_package"))
        else {
            continue;
        };
        let pin: component_pad_source::PinnedPadLibrarySource =
            serde_json::from_value(raw.clone())?;
        let key = (pin.owner_id, pin.object_revision.0, pin.record_hash.clone());
        if !requirements.contains_key(&key) {
            let raw = component_pad_source::source_value(model, &pin)?;
            let value: Option<Measurement> =
                serde_json::from_value(raw["stackup_requirement"].clone())?;
            requirements.insert(key.clone(), value);
        }
        if let Some(requirement) = requirements.get(&key).and_then(Option::as_ref) {
            let (actual_nm, satisfied) = requirement.board_thickness(&stack)?;
            results.push(PackageThickness {
                placement: id,
                package: pin.owner_id,
                requirement: requirement.clone(),
                actual_nm,
                satisfied,
            });
        }
    }
    Ok(results)
}
