//! Face-specific process features retain physical dimensions independently of drawings.
use super::{FootprintCurve, FootprintFace};
use crate::{
    board::PlacedPackage, error::EngineError, ir::geometry::Point,
    substrate::component_pad_source::place_cardinal_point,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct ProcessDefinition {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub adhesive_deposits: Vec<AdhesiveDeposit>,
}
impl ProcessDefinition {
    pub fn is_empty(&self) -> bool {
        self.adhesive_deposits.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AdhesiveDeposit {
    pub uuid: Uuid,
    pub face: FootprintFace,
    pub center: Point,
    pub diameter_nm: i64,
}

impl AdhesiveDeposit {
    pub(super) fn placed(&self, part: &PlacedPackage, back: bool) -> Result<Self, EngineError> {
        Ok(Self {
            uuid: Uuid::new_v5(&part.uuid, self.uuid.as_bytes()),
            center: place_cardinal_point(self.center, part, back)?,
            face: placed_face(self.face, back),
            diameter_nm: self.diameter_nm,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct BodyFeature {
    pub uuid: Uuid,
    pub face: FootprintFace,
    pub width_nm: i64,
    pub curve: FootprintCurve,
}

#[derive(Debug, Serialize)]
pub struct PlacedBodyFeature {
    pub source: Uuid,
    pub uuid: Uuid,
    pub face: FootprintFace,
    pub width_nm: i64,
    pub geometry: Vec<crate::board::graphics::GraphicGeometry>,
}

fn placed_face(face: FootprintFace, back: bool) -> FootprintFace {
    match (back, face) {
        (false, face) => face,
        (true, FootprintFace::Front) => FootprintFace::Back,
        (true, FootprintFace::Back) => FootprintFace::Front,
    }
}

impl BodyFeature {
    pub(super) fn placed(
        &self,
        part: &PlacedPackage,
        back: bool,
    ) -> Result<PlacedBodyFeature, EngineError> {
        Ok(PlacedBodyFeature {
            source: self.uuid,
            uuid: Uuid::new_v5(&part.uuid, self.uuid.as_bytes()),
            face: placed_face(self.face, back),
            width_nm: self.width_nm,
            geometry: self
                .curve
                .projected_geometry(|p| place_cardinal_point(p, part, back))?,
        })
    }

    pub fn drawing(&self) -> super::FootprintDrawing {
        use super::FootprintDrawingLayer::{BackFabrication, FrontFabrication};
        super::FootprintDrawing {
            uuid: self.uuid,
            layer: match self.face {
                FootprintFace::Front => FrontFabrication,
                FootprintFace::Back => BackFabrication,
            },
            width: self.width_nm,
            curve: self.curve.clone(),
            render_intent: None,
            emit_to_fabrication: None,
        }
    }
}
