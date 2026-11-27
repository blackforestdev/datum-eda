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

/// Circular or centred slotted plated bore, in the same footprint axes as the copper.
pub(super) fn plated(
    node: &Node,
    at: &Node,
    width: i64,
    height: i64,
) -> Result<(i64, crate::pool::padstack_bore::BoreDefinition)> {
    use crate::pool::padstack_bore::{BoreDefinition, PadstackBore};
    let mut bore = BoreDefinition::default();
    let diameter = if node.atom(1) == Some("oval") {
        let slot = centred_slot(node, at)?;
        let (x, y) = slot.source_dimensions_nm;
        let diameter_nm = x.min(y);
        let horizontal = slot.half_span_nm.x != 0;
        let (bore_width, bore_height) = if horizontal {
            (x.max(y), diameter_nm)
        } else {
            (diameter_nm, x.max(y))
        };
        if bore_width > width || bore_height > height {
            return Err(refusal("centred slot exceeds the plated land dimensions"));
        }
        bore.drill = Some(PadstackBore::Slot {
            diameter_nm,
            half_span_nm: slot.half_span_nm,
        });
        diameter_nm
    } else {
        if node.items().len() != 2 {
            return Err(refusal(
                "offset plated drill requires separate land and bore anchors",
            ));
        }
        length(node, 1)?
    };
    if diameter <= 0 || diameter > width.min(height) {
        return Err(refusal("invalid plated drill diameter"));
    }
    Ok((diameter, bore))
}
