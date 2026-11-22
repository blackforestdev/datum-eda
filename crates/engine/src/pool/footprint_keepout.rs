//! Footprint-local restrictions on copper pours; tracks, pads and vias remain permitted.
use crate::board::{Keepout, PlacedPackage, Stackup, StackupLayerType};
use crate::error::EngineError;
use crate::ir::geometry::Polygon;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CopperPourKeepout {
    pub uuid: Uuid,
    pub name: Option<String>,
    pub face: super::FootprintFace,
    pub boundary: Polygon,
}

impl CopperPourKeepout {
    pub fn validate(&self) -> Result<(), EngineError> {
        if self.uuid.is_nil()
            || crate::substrate::zone_fill_source_keepout::monotone_sides(&self.boundary).is_none()
        {
            return Err(EngineError::Validation(
                "source pour keepout requires a simple x-monotone polygon with a stable identity"
                    .into(),
            ));
        }
        Ok(())
    }

    pub fn placed(
        &self,
        placement: &PlacedPackage,
        stackup: &Stackup,
    ) -> Result<Keepout, EngineError> {
        self.validate()?;
        let mut layers = stackup
            .layers
            .iter()
            .filter(|l| l.layer_type == StackupLayerType::Copper);
        let first = layers
            .next()
            .ok_or_else(|| EngineError::Validation("pour keepout needs exterior copper".into()))?
            .id;
        let last = layers.last().map_or(first, |layer| layer.id);
        let back = placement.layer != first;
        if (back && placement.layer != last)
            || (self.face == super::FootprintFace::Back && last == first)
        {
            return Err(EngineError::Validation(
                "pour keepout has no matching exterior copper face".into(),
            ));
        }
        let layer = if back ^ (self.face == super::FootprintFace::Back) {
            last
        } else {
            first
        };
        let points = self
            .boundary
            .vertices
            .iter()
            .map(|&point| {
                crate::substrate::component_pad_source::place_cardinal_point(point, placement, back)
            })
            .collect::<Result<_, _>>()?;
        Ok(Keepout {
            uuid: Uuid::new_v5(&placement.uuid, self.uuid.as_bytes()),
            polygon: Polygon::new(points),
            layers: vec![layer],
            kind: "copper".into(),
        })
    }
}
