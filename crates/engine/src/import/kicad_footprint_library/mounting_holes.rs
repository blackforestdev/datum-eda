use super::{Node, Result, identity, length, point, refusal};
use crate::pool::MountingHole;

/// An equal-size circular land and bore leaves no copper annulus. Larger lands
/// are separate from an equal-size circular or slotted bore.
pub(super) fn convert(
    node: &Node,
    root: &Node,
    source: &str,
    index: usize,
) -> Result<MountingHole> {
    if node.required_atom(1)? != "" || !matches!(node.required_atom(3)?, "circle" | "oval") {
        return Err(refusal(
            "non-plated hole has unsupported land geometry or terminal",
        ));
    }
    for child in node.items().iter().skip(4) {
        if !matches!(
            child.tag(),
            Some("at" | "size" | "drill" | "layers" | "solder_mask_margin" | "uuid" | "tstamp")
        ) {
            return Err(refusal("unsupported non-plated hole attribute"));
        }
    }
    let at = node.required_child("at")?;
    let drill = node.required_child("drill")?;
    let size = node.required_child("size")?;
    let land = (length(size, 1)?, length(size, 2)?);
    let (dimensions, slot_half_span_nm) =
        match (node.required_atom(3)?, drill.atom(1), drill.items().len()) {
            ("circle", Some(_), 2) => {
                let d = length(drill, 1)?;
                ((d, d), None)
            }
            ("oval", Some("oval"), 4) => {
                let slot = super::slots::centred_slot(drill, at)?;
                (slot.source_dimensions_nm, Some(slot.half_span_nm))
            }
            _ => return Err(refusal("unsupported non-plated offset or drill geometry")),
        };
    let diameter_nm = dimensions.0.min(dimensions.1);
    if diameter_nm <= 0 || size.items().len() != 3 || dimensions != land {
        return Err(refusal(
            "non-plated hole has residual land or different aperture",
        ));
    }
    let layers = node.required_child("layers")?;
    let mut source_layers = Vec::new();
    for item in layers.items().iter().skip(1) {
        let Node::Atom(layer) = item else {
            return Err(refusal("invalid non-plated hole layers"));
        };
        if !matches!(
            layer.as_str(),
            "*.Cu" | "F&B.Cu" | "F.Cu" | "B.Cu" | "*.Mask"
        ) || source_layers.contains(layer)
        {
            return Err(refusal("unsupported non-plated hole layer membership"));
        }
        source_layers.push(layer.clone());
    }
    if source_layers.is_empty() {
        return Err(refusal("missing non-plated hole layers"));
    }
    let mask_margin_nm = node
        .child("solder_mask_margin")
        .or_else(|| root.child("solder_mask_margin"))
        .map(|n| length(n, 1))
        .transpose()?;
    if mask_margin_nm.is_some() && root.child("version").and_then(|v| v.atom(1)) != Some("20241229")
    {
        return Err(refusal(
            "ambiguous non-plated mask override in legacy source",
        ));
    }
    let uuid = match node.child("uuid").or_else(|| node.child("tstamp")) {
        Some(id) => uuid::Uuid::parse_str(id.required_atom(1)?)
            .map_err(|_| refusal("invalid non-plated hole UUID"))?,
        None => identity(source, &format!("mounting-hole:{index}")),
    };
    Ok(MountingHole {
        uuid,
        center: point(at)?,
        diameter_nm,
        slot_half_span_nm,
        mask_both_faces: source_layers.iter().any(|l| l == "*.Mask"),
        mask_margin_nm,
        source_layers,
    })
}
