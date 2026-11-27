//! The cutter and local centreline are independent of land and routing anchors.
use super::{Padstack, SlotBore};
use crate::{board::PlacedPackage, error::EngineError, ir::geometry::Point};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoreDefinition {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drill: Option<PadstackBore>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bore_offset_nm: Option<Point>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PadstackBore {
    Round {
        diameter_nm: i64,
    },
    Slot {
        diameter_nm: i64,
        half_span_nm: Point,
    },
}
impl BoreDefinition {
    pub fn diameter(self, legacy: Option<i64>) -> Result<Option<i64>, EngineError> {
        let diameter = match self.drill {
            Some(PadstackBore::Round { diameter_nm }) if diameter_nm > 0 => diameter_nm,
            Some(PadstackBore::Slot {
                diameter_nm,
                half_span_nm,
            }) => {
                SlotBore::new(diameter_nm, half_span_nm)?;
                diameter_nm
            }
            Some(_) => {
                return Err(EngineError::Validation(
                    "Bore diameter must be positive".into(),
                ));
            }
            None if self.bore_offset_nm.is_some() && legacy.is_none_or(|d| d <= 0) => {
                return Err(EngineError::Validation(
                    "A bore offset requires a drill".into(),
                ));
            }
            None => return Ok(legacy),
        };
        if legacy.is_some_and(|d| d != diameter) {
            return Err(EngineError::Validation(
                "Legacy drill diameter disagrees with cutter".into(),
            ));
        }
        Ok(Some(diameter))
    }
    pub fn placed(
        self,
        local: Point,
        placement: &PlacedPackage,
        back: bool,
    ) -> Result<(Point, Option<Point>), EngineError> {
        self.placed_rotated(local, 0, placement, back)
    }
    pub fn placed_rotated(
        self,
        local: Point,
        rotation: i32,
        placement: &PlacedPackage,
        back: bool,
    ) -> Result<(Point, Option<Point>), EngineError> {
        let offset = super::pad_orientation::rotate_offset(
            self.bore_offset_nm.unwrap_or(Point::zero()),
            rotation,
        )?;
        let overflow = || EngineError::Validation("Bore offset exceeds coordinate range".into());
        let center = Point::new(
            local.x.checked_add(offset.x).ok_or_else(overflow)?,
            local.y.checked_add(offset.y).ok_or_else(overflow)?,
        );
        let transform =
            |p| crate::substrate::component_pad_source::place_cardinal_point(p, placement, back);
        match self.drill {
            Some(PadstackBore::Slot {
                diameter_nm,
                half_span_nm,
            }) => {
                let (a, b) =
                    SlotBore::new(diameter_nm, half_span_nm)?.endpoints(center, rotation)?;
                Ok((transform(a)?, Some(transform(b)?)))
            }
            _ => Ok((transform(center)?, None)),
        }
    }
}
impl Padstack {
    pub(crate) fn validate_geometry(&self) -> Result<(), EngineError> {
        self.bore.diameter(self.drill_nm)?;
        if let Some(super::PadstackAperture::Polygon(land)) = &self.aperture {
            // Storage may retain a wider coordinate span than physical placement can resolve.
            if land.stroke_width_nm.is_some_and(|width| width < 0) {
                return Err(EngineError::Validation(
                    "Negative polygon stroke width".into(),
                ));
            }
        }
        Ok(())
    }
}
