//! Typed references and magnitudes retained by otherwise non-electrical library data.
use crate::{
    board::{PlacedPackage, Stackup},
    error::EngineError,
    ir::geometry::Point,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Comparison {
    Min,
    Max,
    Nominal,
    Reference,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unit {
    Nm,
    Microdegrees,
}
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub enum Feature {
    #[serde(rename = "board.top")]
    BoardTop,
    #[serde(rename = "board.bottom")]
    BoardBottom,
    #[serde(rename = "footprint.front_face")]
    FootprintFront,
    #[serde(rename = "board.edge")]
    BoardEdge,
    #[serde(rename = "mating_face")]
    MatingFace,
    #[serde(rename = "mated_board")]
    MatedBoard,
    #[serde(rename = "element")]
    Element(Uuid),
}
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct Measurement {
    pub magnitude: i64,
    pub unit: Unit,
    pub comparison: Comparison,
    pub features: [Feature; 2],
}
impl Measurement {
    pub fn validate(&self) -> Result<(), EngineError> {
        if self.magnitude < 0
            || self.features[0] == self.features[1]
            || self
                .features
                .iter()
                .any(|f| matches!(f,Feature::Element(id) if id.is_nil()))
        {
            return Err(EngineError::Validation(
                "Invalid magnitude or linked constraint features".into(),
            ));
        }
        Ok(())
    }
    pub fn validate_board_thickness(&self) -> Result<(), EngineError> {
        self.validate()?;
        if self.unit != Unit::Nm
            || !matches!(
                &self.features,
                [Feature::BoardTop, Feature::BoardBottom]
                    | [Feature::BoardBottom, Feature::BoardTop]
            )
        {
            return Err(EngineError::Validation(
                "Stackup requirement must compare opposite board faces in nm".into(),
            ));
        }
        Ok(())
    }
    pub fn board_thickness(&self, stackup: &Stackup) -> Result<(i64, Option<bool>), EngineError> {
        self.validate_board_thickness()?;
        let thickness = stackup
            .layers
            .iter()
            .filter(|l| {
                matches!(
                    l.layer_type,
                    crate::board::StackupLayerType::Copper
                        | crate::board::StackupLayerType::Dielectric
                )
            })
            .try_fold(0i64, |sum, layer| {
                sum.checked_add(layer.thickness_nm)
                    .filter(|_| layer.thickness_nm >= 0)
                    .ok_or_else(|| EngineError::Validation("Invalid board layer thickness".into()))
            })?;
        Ok((
            thickness,
            match self.comparison {
                Comparison::Min => Some(thickness >= self.magnitude),
                Comparison::Max => Some(thickness <= self.magnitude),
                Comparison::Nominal => Some(thickness == self.magnitude),
                Comparison::Reference => None,
            },
        ))
    }
}
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct BoardEdgeReference {
    pub uuid: Uuid,
    pub feature: Feature,
    pub target: Feature,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<Point>,
}
impl BoardEdgeReference {
    pub fn validate(&self) -> Result<(), EngineError> {
        if self.uuid.is_nil()
            || matches!(self.feature,Feature::Element(id) if id.is_nil())
            || self.target != Feature::BoardEdge
            || !matches!(
                self.feature,
                Feature::FootprintFront | Feature::MatingFace | Feature::Element(_)
            )
        {
            return Err(EngineError::Validation(
                "An edge reference identifies a footprint feature and the authored board edge"
                    .into(),
            ));
        }
        Ok(())
    }
    pub fn placed(&self, part: &PlacedPackage, back: bool) -> Result<Option<Point>, EngineError> {
        self.validate()?;
        self.position
            .map(|p| crate::substrate::component_pad_source::place_cardinal_point(p, part, back))
            .transpose()
    }
}

/// Labelled legacy dimensions may omit all four elements. A partial measurement
/// cannot be evaluated or accepted as if the missing features had been stated.
#[derive(Debug, Clone, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct DimensionFields {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub magnitude: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<Unit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comparison: Option<Comparison>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub features: Option<[Feature; 2]>,
}
impl DimensionFields {
    pub fn measurement(&self) -> Result<Option<Measurement>, EngineError> {
        match (
            self.magnitude,
            self.unit,
            self.comparison,
            self.features.clone(),
        ) {
            (None, None, None, None) => Ok(None),
            (Some(magnitude), Some(unit), Some(comparison), Some(features)) => {
                let r = Measurement {
                    magnitude,
                    unit,
                    comparison,
                    features,
                };
                r.validate()?;
                Ok(Some(r))
            }
            _ => Ok(None),
        }
    }
}
