//! Layer, placement binding and authored dimensions of library text.
use super::{Node, Result, identity, length, point, refusal};
use crate::{
    pool::{
        FootprintDrawingLayer as L, Primitive,
        footprint_annotation::{PlacementTextField, TextOptions},
    },
    text::{TextHAlign, TextVAlign},
};

pub(super) fn convert(node: &Node, source: &str, ordinal: usize, layer: &str) -> Result<Primitive> {
    let layer = match layer {
        "F.SilkS" => L::FrontSilkscreen,
        "B.SilkS" => L::BackSilkscreen,
        "F.Fab" => L::FrontFabrication,
        "B.Fab" => L::BackFabrication,
        "Cmts.User" => L::UserComments,
        "Dwgs.User" => L::UserDrawings,
        _ => return Err(refusal(format!("text on unsupported layer {layer}"))),
    };
    let id = match node.child("uuid").or_else(|| node.child("tstamp")) {
        Some(n) => n
            .required_atom(1)?
            .parse()
            .map_err(|_| refusal("invalid text UUID"))?,
        None => identity(source, &format!("drawing:{ordinal}")),
    };
    let text = node.required_atom(2)?;
    let binding = match (node.required_atom(1)?, text) {
        ("Reference" | "reference", _) | (_, "${REFERENCE}") => Some(PlacementTextField::Reference),
        ("Value" | "value", _) | (_, "${VALUE}") => Some(PlacementTextField::Value),
        _ => None,
    };
    let effects = node.child("effects");
    let font = effects.and_then(|e| e.child("font"));
    let mut options = TextOptions {
        uuid: Some(id),
        layer: Some(layer),
        placement_field: binding,
        ..Default::default()
    };
    if let Some(font) = font {
        if let Some(size) = font.child("size") {
            let height = length(size, 2)?;
            if length(size, 1)? != height {
                return Err(refusal(
                    "native text cannot retain independent width and height",
                ));
            }
            options.height_nm = Some(height);
        }
        options.stroke_width_nm = font.child("thickness").map(|t| length(t, 1)).transpose()?;
        if font.child("face").is_some() || font.flag("bold") || font.flag("italic") {
            return Err(refusal("unsupported footprint text face or style"));
        }
    }
    if let Some(justify) = effects.and_then(|e| e.child("justify")) {
        for i in 1..justify.items().len() {
            match justify.required_atom(i)? {
                "left" => options.h_align = Some(TextHAlign::Left),
                "right" => options.h_align = Some(TextHAlign::Right),
                "top" => options.v_align = Some(TextVAlign::Top),
                "bottom" => options.v_align = Some(TextVAlign::Bottom),
                "mirror" => options.mirrored = Some(true),
                other => return Err(refusal(format!("unsupported text justification {other}"))),
            }
        }
    }
    options.validate().map_err(|e| refusal(e.to_string()))?;
    let at = node.required_child("at")?;
    let rotation = at
        .atom(3)
        .map(|s| {
            let angle = crate::ir::units::parse_decimal_degrees(
                s,
                crate::ir::units::CanonicalAngleScale::new(1),
                true,
            )
            .map_err(|_| refusal("invalid text rotation"))?;
            i32::try_from(angle.canonical_value)
                .map_err(|_| refusal("text rotation exceeds the native angle range"))
        })
        .transpose()?
        .unwrap_or(0);
    Ok(Primitive::Text {
        text: text.into(),
        position: point(at)?,
        rotation,
        options,
    })
}
