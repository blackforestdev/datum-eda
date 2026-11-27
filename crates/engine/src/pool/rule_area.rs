//! An authored, advisory restriction area with footprint-relative layer membership.
use super::{layer_span::LayerSpan, process::ProcessSourceCapability};
use crate::{
    board::{PlacedPackage, Stackup, occupied_copper},
    error::EngineError,
    ir::geometry::Polygon,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Restriction {
    CopperPour,
    Tracks,
    Vias,
    Pads,
    Footprints,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RuleArea {
    pub uuid: Uuid,
    #[serde(default)]
    pub name: Option<String>,
    pub boundary: Polygon,
    pub restriction_kinds: BTreeSet<Restriction>,
    pub layer_span: LayerSpan,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlacedRuleArea {
    pub uuid: Uuid,
    pub source: Uuid,
    pub owner: Uuid,
    pub name: Option<String>,
    pub boundary: Polygon,
    pub restriction_kinds: BTreeSet<Restriction>,
    pub layer_span: LayerSpan,
    pub resolved_layers: BTreeSet<i32>,
    pub resolved_functions: BTreeSet<super::layer_span::RelativeLayer>,
    pub component_faces: BTreeSet<i32>,
}
impl RuleArea {
    pub fn validate(&self) -> Result<(), EngineError> {
        if self.uuid.is_nil()
            || self.restriction_kinds.is_empty()
            || matches!(&self.layer_span,LayerSpan::Layers(v) if v.is_empty())
        {
            return Err(EngineError::Validation(
                "Rule area requires an identity, restrictions and layer span".into(),
            ));
        }
        occupied_copper::validate_polygon(&self.boundary).map_err(|e| {
            EngineError::Validation(format!("Invalid footprint rule-area boundary: {e:?}"))
        })
    }
    pub fn placed(
        &self,
        part: &PlacedPackage,
        stackup: &Stackup,
        process: Option<&ProcessSourceCapability>,
    ) -> Result<PlacedRuleArea, EngineError> {
        self.validate()?;
        let layers = self.layer_span.placed(stackup, part.layer, process)?;
        let front = stackup
            .layers
            .iter()
            .find(|l| l.layer_type == crate::board::StackupLayerType::Copper)
            .ok_or_else(|| {
                EngineError::Validation("Missing exterior for footprint keepout".into())
            })?;
        let points = self
            .boundary
            .vertices
            .iter()
            .map(|p| {
                crate::substrate::component_pad_source::place_cardinal_point(
                    *p,
                    part,
                    front.id != part.layer,
                )
            })
            .collect::<Result<_, _>>()?;
        Ok(PlacedRuleArea {
            uuid: Uuid::new_v5(&part.uuid, self.uuid.as_bytes()),
            source: self.uuid,
            owner: part.uuid,
            name: self.name.clone(),
            boundary: Polygon::new(points),
            restriction_kinds: self.restriction_kinds.clone(),
            layer_span: self.layer_span.clone(),
            resolved_layers: layers.board_layers,
            resolved_functions: layers.functions,
            component_faces: layers.component_faces,
        })
    }
}
