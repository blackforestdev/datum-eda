//! Retain standalone filled copper separately from the named net-tie terminals.
use super::{Node, Result, identity, length, point, refusal};
use crate::{
    ir::geometry::Polygon,
    pool::{FootprintFace, footprint_copper::CopperArea},
};

pub(super) fn groups(node: &Node) -> Result<Vec<Vec<String>>> {
    (1..node.items().len())
        .map(|index| {
            Ok(node
                .required_atom(index)?
                .split(',')
                .map(|s| s.trim().to_owned())
                .collect())
        })
        .collect()
}

pub(super) fn area(node: &Node, source: &str, ordinal: usize, layer: &str) -> Result<CopperArea> {
    if node.tag() != Some("fp_poly")
        || !matches!(
            node.child("fill").and_then(|n| n.atom(1)),
            Some("yes" | "solid")
        )
    {
        return Err(refusal("standalone copper requires a filled polygon"));
    }
    let stroke = node.required_child("stroke")?;
    if length(stroke.required_child("width")?, 1)? != 0
        || !matches!(
            stroke.child("type").and_then(|n| n.atom(1)),
            Some("solid" | "default")
        )
    {
        return Err(refusal(
            "standalone copper polygon has an unsupported stroke",
        ));
    }
    let uuid = match node.child("uuid").or_else(|| node.child("tstamp")) {
        Some(n) => n
            .required_atom(1)?
            .parse()
            .map_err(|_| refusal("invalid copper polygon UUID"))?,
        None => identity(source, &format!("drawing:{ordinal}")),
    };
    let mut vertices = node
        .required_child("pts")?
        .items()
        .iter()
        .skip(1)
        .map(|n| {
            if n.tag() != Some("xy") || n.items().len() != 3 {
                return Err(refusal("unsupported copper polygon vertex"));
            }
            point(n)
        })
        .collect::<Result<Vec<_>>>()?;
    if vertices.first() == vertices.last() {
        vertices.pop();
    }
    Ok(CopperArea {
        uuid,
        face: if layer == "F.Cu" {
            FootprintFace::Front
        } else {
            FootprintFace::Back
        },
        polygon: Polygon::new(vertices),
    })
}
