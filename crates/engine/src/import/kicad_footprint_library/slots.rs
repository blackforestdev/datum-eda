//! Source cutter envelope and oriented centreline for straight, centred oval bores.
use super::{Node, Result, length, refusal};
use crate::ir::geometry::Point;

pub(super) struct CentredSlot {
    pub source_dimensions_nm: (i64, i64),
    pub half_span_nm: Point,
}

pub(super) fn centred_slot(drill: &Node, at: &Node) -> Result<CentredSlot> {
    if drill.atom(1) != Some("oval") || drill.items().len() != 4 {
        return Err(refusal(
            "centred oval drill requires two axes without offsets",
        ));
    }
    let width = length(drill, 2)?;
    let height = length(drill, 3)?;
    if width <= 0 || height <= 0 || width == height || width.abs_diff(height) % 2 != 0 {
        return Err(refusal(
            "slot centreline endpoints require positive exact integer-nanometre dimensions",
        ));
    }
    let angle = at
        .atom(3)
        .map(|a| {
            crate::ir::units::parse_decimal_degrees(
                a,
                crate::ir::units::CanonicalAngleScale::new(1),
                true,
            )
        })
        .transpose()
        .map_err(|_| refusal("invalid slot orientation"))?
        .map_or(0, |a| a.canonical_value.rem_euclid(180));
    let horizontal = match angle {
        0 => width > height,
        90 => width < height,
        _ => return Err(refusal("unsupported noncardinal slot orientation")),
    };
    let half = (width.max(height) - width.min(height)) / 2;
    let span = if horizontal {
        crate::ir::geometry::Point::new(half, 0)
    } else {
        crate::ir::geometry::Point::new(0, half)
    };
    Ok(CentredSlot {
        source_dimensions_nm: (width, height),
        half_span_nm: span,
    })
}
