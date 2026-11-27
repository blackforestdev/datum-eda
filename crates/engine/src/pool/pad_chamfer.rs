//! Pad-local corner selection and exact dimensionless chamfer magnitude.
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PadCorner {
    TopLeft,
    TopRight,
    BottomRight,
    BottomLeft,
}

impl PadCorner {
    pub const ALL: [Self; 4] = [
        Self::TopLeft,
        Self::TopRight,
        Self::BottomRight,
        Self::BottomLeft,
    ];

    /// Corners follow increasing board Y down. Reflection precedes rotation.
    pub fn transformed(self, quarter_turns: i32, reflect_x: bool) -> Self {
        let index = self as i32;
        let reflected = if reflect_x { 1 - index } else { index };
        Self::ALL[(reflected + quarter_turns).rem_euclid(4) as usize]
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PadChamfer {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chamfer_ratio: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chamfered_corners: Option<BTreeSet<PadCorner>>,
}

impl PadChamfer {
    pub fn shape(&self) -> crate::board::PadShape {
        if self.chamfer_ratio.is_none() && self.chamfered_corners.is_none() {
            crate::board::PadShape::RoundRect
        } else {
            crate::board::PadShape::ChamferedRoundRect(self.clone())
        }
    }

    pub fn has_cut(&self) -> bool {
        self.chamfer_ratio.unwrap_or(0) != 0
            && self
                .chamfered_corners
                .as_ref()
                .is_some_and(|corners| !corners.is_empty())
    }

    pub fn validate(
        &self,
        w: i64,
        h: i64,
        rounded: u32,
    ) -> Result<(), crate::board::nominal_geometry::GeometryError> {
        if w <= 0
            || h <= 0
            || rounded > 500_000
            || (self.has_cut() && self.chamfer_ratio > Some(500_000))
        {
            return Err(crate::board::nominal_geometry::GeometryError::UnsupportedPadGeometry);
        }
        Ok(())
    }

    /// For a selected corner, test the exact bevel half-plane in pad-local nm.
    /// Other corners retain the ordinary roundrect radius.
    pub fn bevel_contains(&self, w: i64, h: i64, x: i128, y: i128) -> Option<bool> {
        use PadCorner::*;
        let corner = match (x < 0, y < 0) {
            (true, true) => TopLeft,
            (false, true) => TopRight,
            (true, false) => BottomLeft,
            (false, false) => BottomRight,
        };
        let ratio = self.chamfer_ratio?;
        if ratio == 0 || !self.chamfered_corners.as_ref()?.contains(&corner) {
            return None;
        }
        let horizontal = i128::from(w) - 2 * x.abs();
        let vertical = i128::from(h) - 2 * y.abs();
        Some(
            horizontal >= 0
                && vertical >= 0
                && (horizontal + vertical) * 500_000 >= i128::from(w.min(h)) * i128::from(ratio),
        )
    }

    pub fn reflect_x(&mut self) {
        if let Some(corners) = &mut self.chamfered_corners {
            *corners = corners
                .iter()
                .map(|corner| corner.transformed(0, true))
                .collect();
        }
    }
}
