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

/// Per-footprint exclusions travel with the frozen placement source.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssemblyExclusions {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub exclude_from_bom: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub exclude_from_pos_files: bool,
}

impl AssemblyExclusions {
    /// Older placements can carry the exact land-pattern pin on their pads
    /// while omitting a frozen Footprint snapshot.
    pub fn from_placement<'a>(
        model: &crate::substrate::DesignModel,
        placement: Uuid,
        frozen: Option<&serde_json::Value>,
        bindings: impl Iterator<
            Item = &'a crate::substrate::component_pad_source::ComponentPadSourceBinding,
        >,
    ) -> Result<Self, EngineError> {
        use crate::substrate::component_pad_source::{
            PinnedPadLibrarySource, placement_producer, source_value,
        };
        if let Some(raw) = frozen {
            return Ok(Self::deserialize(raw)?);
        }
        let mut selected = None;
        for binding in bindings {
            if binding.package_id != placement
                || selected.is_some_and(|p| p != &binding.land_pattern)
            {
                return Err(EngineError::Validation(
                    "Placed pads disagree on their assembly source".into(),
                ));
            }
            selected = Some(&binding.land_pattern);
        }
        let pin = if let Some(pin) = selected {
            pin.clone()
        } else {
            let Some(transition) =
                placement_producer(model, placement)?.and_then(|v| v.get("pad_source_transition"))
            else {
                return Ok(Self::default());
            };
            if transition["target_land_pattern"]["object_id"]
                == transition["target_package"]["object_id"]
            {
                return Ok(Self::default());
            }
            serde_json::from_value::<PinnedPadLibrarySource>(
                transition["target_land_pattern"].clone(),
            )?
        };
        if model
            .objects
            .get(&pin.owner_id)
            .is_some_and(|o| o.domain == "pool" && o.kind == "packages")
        {
            // Package-based land patterns have no Footprint assembly flags.
            return Ok(Self::default());
        }
        Ok(Self::deserialize(&source_value(model, &pin)?)?)
    }
}

#[derive(Debug, Clone, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct FootprintConstraints {
    #[serde(flatten)]
    pub assembly: AssemblyExclusions,
    #[serde(flatten)]
    pub copper: super::footprint_copper::FootprintCopper,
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
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub copper_shapes: Vec<crate::board::graphics::BoardGraphic>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub net_tie_pad_groups: Vec<Vec<String>>,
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
        self.assembly == AssemblyExclusions::default() && !self.has_placement_geometry()
    }
    pub fn has_placement_geometry(&self) -> bool {
        !(self.copper.is_empty()
            && self.courtyard.courtyard_state.is_none()
            && self.courtyard.courtyard_boundaries.is_empty()
            && self.process_definition.is_empty()
            && self.body_features.is_empty()
            && self.rule_areas.is_empty()
            && self.board_edge_reference.is_none())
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
            copper_shapes: self.copper.placed(part, stack)?,
            net_tie_pad_groups: self.copper.net_tie_pad_groups.clone(),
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
    project_from(&mut super::FrozenFootprints::new(board))
}

pub fn project_from(
    frozen: &mut super::FrozenFootprints<'_>,
) -> Result<Vec<ConstraintView>, EngineError> {
    let board = frozen.board();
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
    for owner in rows.keys() {
        let fp = frozen.required(owner)?;
        if !fp.fabrication.has_placement_geometry() && fp.dimensions.is_empty() {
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
