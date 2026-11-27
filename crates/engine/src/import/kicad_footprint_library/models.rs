//! Package-owned references retain the source transform without opening external files.
use super::{Node, Result, length, refusal};
use crate::pool::{Euler3D, ModelFormat, ModelRef, ModelScale, Point3D, Transform3D};

pub(super) fn convert(root: &Node) -> Result<Vec<ModelRef>> {
    root.children("model").map(model).collect()
}

fn model(node: &Node) -> Result<ModelRef> {
    let path = node.required_atom(1)?;
    let extension = std::path::Path::new(path)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let format = match extension.as_str() {
        "step" | "stp" => ModelFormat::Step,
        "wrl" => ModelFormat::Wrl,
        "iges" | "igs" => ModelFormat::Iges,
        "obj" => ModelFormat::Obj,
        "gltf" => ModelFormat::Gltf,
        _ => return Err(refusal(format!("unsupported package model format: {path}"))),
    };
    let mut transform = Transform3D::default();
    let mut seen = std::collections::HashSet::new();
    for field in node.items().iter().skip(2) {
        let tag = field.tag();
        if !seen.insert(tag) || field.items().len() != 2 {
            return Err(refusal("ambiguous package model transform"));
        }
        let xyz = field.required_child("xyz")?;
        if xyz.items().len() != 4 {
            return Err(refusal("package model transform needs three axes"));
        }
        match tag {
            Some("offset") => {
                transform.translation_nm = Point3D {
                    x: length(xyz, 1)?,
                    y: length(xyz, 2)?,
                    z: length(xyz, 3)?,
                };
            }
            Some("scale") => {
                let number = |i| {
                    xyz.required_atom(i)?
                        .parse::<serde_json::Number>()
                        .map_err(|_| refusal("invalid package model scale"))
                };
                transform.scale = ModelScale::Axes([number(1)?, number(2)?, number(3)?]);
            }
            Some("rotate") => {
                let angle = |i| {
                    let degrees = crate::ir::units::parse_decimal_degrees(
                        xyz.required_atom(i)?,
                        crate::ir::units::CanonicalAngleScale::new(10),
                        true,
                    )
                    .map_err(|_| {
                        refusal("package model angle is not exact in tenths of a degree")
                    })?;
                    i32::try_from(degrees.canonical_value)
                        .map_err(|_| refusal("package model rotation exceeds range"))
                };
                transform.rotation_tenths_deg = Euler3D {
                    roll_tenths_deg: angle(1)?,
                    pitch_tenths_deg: angle(2)?,
                    yaw_tenths_deg: angle(3)?,
                };
            }
            _ => return Err(refusal(format!("unsupported package model field {tag:?}"))),
        }
    }
    Ok(ModelRef {
        path: path.into(),
        format,
        transform,
        provenance: None,
    })
}
