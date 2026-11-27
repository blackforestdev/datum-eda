//! Retained non-copper artwork whose exact circular geometry exceeds the certifier.
use super::{FootprintCurve, FootprintDrawing, FootprintDrawingLayer as L};
use crate::board::ArtworkFunction;
use crate::board::nominal_geometry::{CertifiedArc, GeometryError};
use crate::ir::geometry::Point;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct ArtworkRangeFinding {
    pub source: Uuid,
    pub role: ArtworkFunction,
    pub anchors: [Point; 3],
}

impl ArtworkRangeFinding {
    pub fn message(&self) -> String {
        self.message_with_role(self.role.label())
    }

    pub(crate) fn message_with_role(&self, role: &str) -> String {
        let [a, b, c] = self.anchors;
        let clearance = if self.role.is_boundary() {
            " Courtyard clearance is unresolved."
        } else {
            ""
        };
        format!(
            "source-artwork-range: {} {} arc through ({}, {}), ({}, {}), ({}, {}) nm exceeds exact arithmetic range. Display and fabrication output unavailable.{}",
            role, self.source, a.x, a.y, b.x, b.y, c.x, c.y, clearance
        )
    }
}

impl FootprintDrawing {
    pub fn range_finding(&self, flipped: bool) -> Option<ArtworkRangeFinding> {
        let role = match self.layer {
            L::FrontFabrication | L::BackFabrication => {
                ArtworkFunction::assembly(flipped ^ (self.layer == L::BackFabrication))
            }
            _ => return None,
        };
        curve_range(&self.curve, self.uuid, self.width, role)
    }
}

pub(crate) fn curve_range(
    curve: &FootprintCurve,
    uuid: Uuid,
    width: i64,
    role: ArtworkFunction,
) -> Option<ArtworkRangeFinding> {
    let FootprintCurve::Arc { from, midpoint, to } = *curve else {
        return None;
    };
    if width <= 0
        || uuid.is_nil()
        || CertifiedArc::new(from, midpoint, to) != Err(GeometryError::ArithmeticRange)
    {
        return None;
    }
    let dx = |p: Point| i128::from(p.x) - i128::from(from.x);
    let dy = |p: Point| i128::from(p.y) - i128::from(from.y);
    let determinant = dx(midpoint)
        .checked_mul(dy(to))?
        .checked_sub(dy(midpoint).checked_mul(dx(to))?)?;
    (determinant != 0).then_some(ArtworkRangeFinding {
        source: uuid,
        role,
        anchors: [from, midpoint, to],
    })
}
