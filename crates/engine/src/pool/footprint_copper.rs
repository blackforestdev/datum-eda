//! Conductive areas and deliberately connected terminals in a library land pattern.
use super::{FootprintFace, Pad};
use crate::{
    board::{
        PlacedPackage, Stackup, StackupLayerType,
        graphics::{BoardGraphic, GraphicGeometry},
        occupied_copper::CertifiedPolygon,
    },
    error::EngineError,
    ir::geometry::Polygon,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};
use uuid::Uuid;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FootprintCopper {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub copper_shapes: Vec<CopperArea>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub net_tie_pad_groups: Vec<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CopperArea {
    pub uuid: Uuid,
    pub face: FootprintFace,
    pub polygon: Polygon,
}

impl FootprintCopper {
    pub fn is_empty(&self) -> bool {
        self.net_tie_pad_groups.is_empty() && self.copper_shapes.is_empty()
    }
    pub(crate) fn validate(
        &self,
        pads: &HashMap<Uuid, Pad>,
        mut reserve: impl FnMut(Uuid) -> Result<(), EngineError>,
    ) -> Result<(), EngineError> {
        let names = pads
            .values()
            .map(|p| p.name.as_str())
            .collect::<BTreeSet<_>>();
        let mut assigned = BTreeSet::new();
        for group in &self.net_tie_pad_groups {
            if group.len() < 2 {
                return Err(EngineError::Validation(
                    "A net tie requires at least two terminals".into(),
                ));
            }
            for name in group {
                if name.trim().is_empty()
                    || !names.contains(name.as_str())
                    || !assigned.insert(name)
                {
                    return Err(EngineError::Validation(format!(
                        "Missing or repeated net-tie terminal {name:?}"
                    )));
                }
            }
        }
        for area in &self.copper_shapes {
            reserve(area.uuid)?;
            CertifiedPolygon::new(&area.polygon).map_err(|err| {
                EngineError::Validation(format!("Invalid standalone copper polygon: {err:?}"))
            })?;
        }
        Ok(())
    }
    pub fn placed(
        &self,
        part: &PlacedPackage,
        stack: &Stackup,
    ) -> Result<Vec<BoardGraphic>, EngineError> {
        if self.copper_shapes.is_empty() {
            return Ok(Vec::new());
        }
        let mut layers = stack
            .layers
            .iter()
            .filter(|l| l.layer_type == StackupLayerType::Copper);
        let front = layers
            .next()
            .ok_or_else(|| {
                EngineError::Validation("Footprint copper requires an exterior conductor".into())
            })?
            .id;
        let back = layers.next_back().map(|l| l.id);
        if part.layer != front && Some(part.layer) != back {
            return Err(EngineError::Validation(
                "Footprint copper requires an exterior placement".into(),
            ));
        }
        let mirrored = part.layer != front;
        self.copper_shapes
            .iter()
            .map(|area| {
                let layer = if (area.face == FootprintFace::Back) ^ mirrored {
                    back.ok_or_else(|| {
                        EngineError::Validation(
                            "Footprint copper requires a declared back copper layer".into(),
                        )
                    })?
                } else {
                    front
                };
                let outer = area
                    .polygon
                    .vertices
                    .iter()
                    .map(|p| {
                        crate::substrate::component_pad_source::place_cardinal_point(
                            *p, part, mirrored,
                        )
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(BoardGraphic {
                    uuid: Uuid::new_v5(&part.uuid, area.uuid.as_bytes()),
                    layer,
                    width: 0,
                    geometry: GraphicGeometry::Polygon {
                        outer,
                        holes: Vec::new(),
                        filled: true,
                    },
                    artwork_origin: None,
                    import_key: None,
                })
            })
            .collect()
    }
}
