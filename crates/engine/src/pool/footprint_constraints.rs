//! Authored fabrication constraints and their view on a placed component.
use super::{
    fabrication_constraint::BoardEdgeReference,
    footprint_annotation::FootprintDimension,
    footprint_process::{AdhesiveDeposit, BodyFeature, ProcessDefinition},
    rule_area::{PlacedRuleArea, RuleArea},
};
use crate::{
    board::{PlacedPackage, Stackup, StackupLayerType},
    error::EngineError,
    ir::geometry::Point,
    pool::process::ProcessSourceCapability,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct FootprintConstraints {
    #[serde(flatten)]
    pub courtyard: super::courtyard::CourtyardDefinition,
    #[serde(default, skip_serializing_if = "ProcessDefinition::is_empty")]
    pub process_definition: ProcessDefinition,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub body_features: Vec<BodyFeature>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[serde(rename = "keepouts")]
    pub rule_areas: Vec<RuleArea>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub board_edge_reference: Option<BoardEdgeReference>,
}
#[derive(Debug, Clone, Serialize)]
pub struct EdgeReferenceView {
    pub source: Uuid,
    pub uuid: Uuid,
    pub reference: BoardEdgeReference,
    pub position: Option<Point>,
}
#[derive(Debug, Serialize)]
pub struct ConstraintView {
    pub adhesive_deposits: Vec<AdhesiveDeposit>,
    pub body_features: Vec<super::footprint_process::PlacedBodyFeature>,
    pub dimension_measurements:
        std::collections::BTreeMap<Uuid, super::fabrication_constraint::Measurement>,
    pub component: Uuid,
    pub dimensions: Vec<crate::board::Dimension>,
    pub rule_areas: Vec<PlacedRuleArea>,
    pub board_edge_references: Vec<EdgeReferenceView>,
}
impl FootprintConstraints {
    pub fn is_empty(&self) -> bool {
        self.courtyard.courtyard_state.is_none()
            && self.courtyard.courtyard_boundaries.is_empty()
            && self.process_definition.is_empty()
            && self.body_features.is_empty()
            && self.rule_areas.is_empty()
            && self.board_edge_reference.is_none()
    }
    pub(crate) fn validate(
        &self,
        mut reserve: impl FnMut(Uuid) -> Result<(), EngineError>,
    ) -> Result<(), EngineError> {
        for boundary in &self.courtyard.courtyard_boundaries {
            boundary.validate(&mut reserve)?;
        }
        for d in &self.process_definition.adhesive_deposits {
            reserve(d.uuid)?;
            if d.diameter_nm <= 0 {
                return Err(EngineError::Validation(
                    "Adhesive deposit needs a positive painted diameter".into(),
                ));
            }
        }
        for body in &self.body_features {
            reserve(body.uuid)?;
            for geometry in body.curve.projected_geometry(Ok)? {
                geometry.validate().map_err(|e| {
                    EngineError::Validation(format!("Invalid body feature contour: {e:?}"))
                })?;
                if body.width_nm < 0 || (body.width_nm == 0 && !geometry.filled()) {
                    return Err(EngineError::Validation(
                        "Body feature requires a visible contour".into(),
                    ));
                }
            }
        }
        for a in &self.rule_areas {
            reserve(a.uuid)?;
            a.validate()?;
        }
        for a in self.board_edge_reference.iter() {
            reserve(a.uuid)?;
            a.validate()?;
        }
        Ok(())
    }
    pub fn placed(
        &self,
        dimensions: &[FootprintDimension],
        part: &PlacedPackage,
        stack: &Stackup,
        process: Option<&ProcessSourceCapability>,
    ) -> Result<ConstraintView, EngineError> {
        let mut copper = stack
            .layers
            .iter()
            .filter(|l| l.layer_type == StackupLayerType::Copper);
        let front = copper.next().ok_or_else(|| {
            EngineError::Validation("Footprint constraints require an exterior copper face".into())
        })?;
        let back = part.layer != front.id;
        if back && !copper.last().is_some_and(|l| l.id == part.layer) {
            return Err(EngineError::Validation(
                "Constraint placement requires a board exterior".into(),
            ));
        }
        let instance = |id: Uuid| Uuid::new_v5(&part.uuid, id.as_bytes());
        let mut edges = Vec::new();
        for r in self.board_edge_reference.iter() {
            edges.push(EdgeReferenceView {
                source: r.uuid,
                uuid: instance(r.uuid),
                position: r.placed(part, back)?,
                reference: r.clone(),
            })
        }
        let mut dimension_measurements = std::collections::BTreeMap::new();
        for d in dimensions {
            if let Some(r) = d.measurement_fields.measurement()? {
                dimension_measurements.insert(instance(d.uuid), r);
            }
        }
        Ok(ConstraintView {
            adhesive_deposits: self
                .process_definition
                .adhesive_deposits
                .iter()
                .map(|d| d.placed(part, back))
                .collect::<Result<_, _>>()?,
            body_features: self
                .body_features
                .iter()
                .map(|b| b.placed(part, back))
                .collect::<Result<_, _>>()?,
            dimension_measurements,
            component: part.uuid,
            dimensions: dimensions
                .iter()
                .map(|d| d.placed(part, &stack.layers))
                .collect::<Result<_, _>>()?,
            rule_areas: self
                .rule_areas
                .iter()
                .map(|a| a.placed(part, stack, process))
                .collect::<Result<_, _>>()?,
            board_edge_references: edges,
        })
    }
}

pub fn project(board: &serde_json::Value) -> Result<Vec<ConstraintView>, EngineError> {
    let mut views = Vec::new();
    let Some(sources) = board.get("component_footprint_sources") else {
        return Ok(views);
    };
    let rows = sources
        .as_object()
        .ok_or_else(|| EngineError::Validation("Invalid placed footprint source map".into()))?;
    if rows.is_empty() {
        return Ok(views);
    }
    let stack: Stackup = serde_json::from_value(board["stackup"].clone())?;
    let process = crate::substrate::process_operations::capability_from_board(board)?;
    for (owner, raw) in rows {
        let fp: super::Footprint = serde_json::from_value(raw.clone())?;
        if fp.fabrication.is_empty() && fp.dimensions.is_empty() {
            continue;
        }
        let placement: PlacedPackage = serde_json::from_value(board["packages"][owner].clone())?;
        if owner != &placement.uuid.to_string() {
            return Err(EngineError::Validation(
                "Constraint placement identity mismatch".into(),
            ));
        }
        views.push(
            fp.fabrication
                .placed(&fp.dimensions, &placement, &stack, process.as_ref())?,
        );
    }
    views.sort_by_key(|v| v.component);
    Ok(views)
}
