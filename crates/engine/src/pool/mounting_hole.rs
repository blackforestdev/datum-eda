//! Non-plated footprint bores with no residual copper or logical terminal.
use crate::{
    board::{PlacedPackage, Stackup, StackupLayerType},
    error::EngineError,
    ir::geometry::Point,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MountingHole {
    pub uuid: Uuid,
    pub center: Point,
    /// Cutter diameter. A slot also carries the half-span of its centreline.
    pub diameter_nm: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slot_half_span_nm: Option<Point>,
    pub mask_both_faces: bool,
    pub mask_margin_nm: Option<i64>,
    /// Source layer membership is independent of the bore's plating.
    pub source_layers: Vec<String>,
}

impl MountingHole {
    pub fn aperture(&self, diameter_nm: i64) -> Result<super::PadstackAperture, EngineError> {
        let invalid =
            || EngineError::Validation("invalid non-plated bore or slot dimensions".into());
        if diameter_nm <= 0 {
            return Err(invalid());
        }
        let Some(span) = self.slot_half_span_nm else {
            return Ok(super::PadstackAperture::Circle { diameter_nm });
        };
        let (width_nm, height_nm) = super::SlotBore::new(diameter_nm, span)?.dimensions_nm()?;
        Ok(super::PadstackAperture::RoundRect {
            width_nm,
            height_nm,
            rratio_ppm: 500_000,
            chamfer: Default::default(),
        })
    }

    pub fn placed_bore(
        &self,
        package: &PlacedPackage,
        stackup: &Stackup,
    ) -> Result<(Point, Option<Point>), EngineError> {
        self.aperture(self.diameter_nm)?;
        let Some(span) = self.slot_half_span_nm else {
            return Ok((self.placed_center(package, stackup)?, None));
        };
        let center = self.placed_center(package, stackup)?;
        let (from, to) =
            super::SlotBore::new(self.diameter_nm, span)?.endpoints(center, package.rotation)?;
        Ok((from, Some(to)))
    }

    pub fn placed_center(
        &self,
        package: &PlacedPackage,
        stackup: &Stackup,
    ) -> Result<Point, EngineError> {
        let layers: std::collections::BTreeSet<_> =
            self.source_layers.iter().map(String::as_str).collect();
        if layers.is_empty()
            || layers.len() != self.source_layers.len()
            || layers.contains("*.Mask") != self.mask_both_faces
            || layers
                .iter()
                .any(|l| !matches!(*l, "*.Cu" | "F&B.Cu" | "F.Cu" | "B.Cu" | "*.Mask"))
        {
            return Err(EngineError::Validation(
                "invalid mounting hole layer membership".into(),
            ));
        }
        if self.uuid.is_nil() || self.diameter_nm <= 0 {
            return Err(EngineError::Validation(
                "invalid mounting hole identity or diameter".into(),
            ));
        }
        let mut copper = stackup
            .layers
            .iter()
            .filter(|l| l.layer_type == StackupLayerType::Copper);
        let front = copper.next().ok_or_else(|| {
            EngineError::Validation("mounting hole lacks a board exterior".into())
        })?;
        let back = package.layer != front.id;
        if back && copper.last().is_none_or(|l| l.id != package.layer) {
            return Err(EngineError::Validation(
                "mounting hole placement is outside board faces".into(),
            ));
        }
        crate::substrate::component_pad_source::place_cardinal_point(self.center, package, back)
    }
}

impl MountingHole {
    pub fn mask_diameter(
        &self,
        basis: Option<&super::process::ConcreteProcessBasis>,
    ) -> Result<Option<i64>, EngineError> {
        use super::PadstackMaskPolicy as Mask;
        if !self.mask_both_faces {
            return Ok(None);
        }
        let margin = match (self.mask_margin_nm, basis.map(|b| &b.mask)) {
            (Some(value), _) => value,
            (None, Some(Mask::Exposed)) => 0,
            (None, Some(Mask::Tented)) => return Ok(None),
            (None, Some(Mask::ExpansionNm(value))) => *value,
            _ => {
                return Err(EngineError::Validation(
                    "mounting hole mask margin requires a declared process basis".into(),
                ));
            }
        };
        let diameter = margin
            .checked_mul(2)
            .and_then(|v| self.diameter_nm.checked_add(v))
            .filter(|d| *d > 0)
            .ok_or_else(|| EngineError::Validation("invalid mounting hole mask aperture".into()))?;
        Ok(Some(diameter))
    }
}
