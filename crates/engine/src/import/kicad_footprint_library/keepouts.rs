//! Retain the complete restriction set before accepting a footprint rule area.
use super::{Node, Result, identity, point, refusal};
use crate::pool::{CopperPourKeepout, FootprintFace};
use std::collections::BTreeSet;

pub(super) fn convert(root: &Node, source: &str) -> Result<Vec<CopperPourKeepout>> {
    let mut areas = Vec::new();
    let mut ids = BTreeSet::new();
    for (i, zone) in root.children("zone").enumerate() {
        let mut fields = BTreeSet::new();
        for field in zone.items().iter().skip(1) {
            let tag = field
                .tag()
                .ok_or_else(|| refusal("unknown footprint rule area flag"))?;
            if !matches!(
                tag,
                "net"
                    | "net_name"
                    | "layer"
                    | "uuid"
                    | "tstamp"
                    | "name"
                    | "hatch"
                    | "connect_pads"
                    | "min_thickness"
                    | "filled_areas_thickness"
                    | "keepout"
                    | "placement"
                    | "fill"
                    | "polygon"
            ) || !fields.insert(tag)
            {
                return Err(refusal(format!(
                    "unsupported or repeated footprint rule area field {tag}"
                )));
            }
        }
        for key in ["net", "net_name", "name", "layer", "tstamp", "uuid"] {
            if zone
                .child(key)
                .is_some_and(|node| node.items().len() != 2 || node.atom(1).is_none())
            {
                return Err(refusal(format!("invalid footprint rule area {key}")));
            }
        }
        if zone.child("uuid").is_some() && zone.child("tstamp").is_some() {
            return Err(refusal("ambiguous footprint rule area identity"));
        }
        if zone.required_child("net")?.required_atom(1)? != "0"
            || zone
                .child("net_name")
                .is_some_and(|n| n.atom(1) != Some(""))
            || zone
                .child("placement")
                .is_some_and(|p| p.child("enabled").and_then(|e| e.atom(1)) != Some("no"))
        {
            return Err(refusal(
                "net or component-placement footprint zone is unsupported",
            ));
        }
        let keepout = zone.required_child("keepout")?;
        if keepout.items().len() != 6
            || ["tracks", "vias", "pads", "copperpour", "footprints"]
                .iter()
                .any(|key| {
                    !keepout.child(key).is_some_and(|n| {
                        n.items().len() == 2
                            && n.atom(1)
                                == Some(if *key == "copperpour" {
                                    "not_allowed"
                                } else {
                                    "allowed"
                                })
                    })
                })
        {
            return Err(refusal(
                "unsupported footprint keepout restriction combination",
            ));
        }
        let face = match zone.required_child("layer")?.required_atom(1)? {
            "F.Cu" => FootprintFace::Front,
            "B.Cu" => FootprintFace::Back,
            _ => return Err(refusal("unsupported footprint keepout layer")),
        };
        let polygon = zone.required_child("polygon")?;
        if polygon.items().len() != 2 {
            return Err(refusal("unsupported composite footprint keepout"));
        }
        let mut points = polygon
            .required_child("pts")?
            .items()
            .iter()
            .skip(1)
            .map(|p| {
                if p.tag() != Some("xy") || p.items().len() != 3 {
                    return Err(refusal("unsupported curved keepout boundary"));
                }
                point(p)
            })
            .collect::<Result<Vec<_>>>()?;
        if points.len() > 1 && points.first() == points.last() {
            points.pop();
        }
        let uuid = match zone.child("uuid").or_else(|| zone.child("tstamp")) {
            Some(node) => uuid::Uuid::parse_str(node.required_atom(1)?)
                .map_err(|_| refusal("invalid footprint keepout UUID"))?,
            None => identity(source, &format!("keepout:{i}")),
        };
        let area = CopperPourKeepout {
            uuid,
            name: zone
                .child("name")
                .map(|n| n.required_atom(1).map(str::to_owned))
                .transpose()?,
            face,
            boundary: crate::ir::geometry::Polygon::new(points),
        };
        area.validate().map_err(|e| refusal(e.to_string()))?;
        if !ids.insert(uuid) {
            return Err(refusal("duplicate footprint keepout identity"));
        }
        areas.push(area);
    }
    Ok(areas)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        board::{PlacedPackage, Stackup, StackupLayer, StackupLayerType},
        ir::geometry::Point,
    };
    const RULE: &str = r#"(zone (net 0) (layer "F.Cu") (name "No Copper Fill")
        (uuid "3f4856a8-02c3-4dbb-894c-c56707300b1b")
        (keepout (tracks allowed)(vias allowed)(pads allowed)(copperpour not_allowed)(footprints allowed))
        (polygon (pts (xy 1 2)(xy 4 2)(xy 4 3)(xy 1 3))))"#;
    fn areas(rule: &str) -> Result<Vec<CopperPourKeepout>> {
        let node = crate::import::kicad_library::sexpr::parse(&format!("(footprint X {rule})"))?;
        convert(&node, "rectangular-rule-fixture")
    }
    #[test]
    fn copper_pour_only_rule_preserves_scope_and_follows_placement() {
        let area = areas(RULE).unwrap().pop().unwrap();
        assert_eq!(area.name.as_deref(), Some("No Copper Fill"));
        let mut package = PlacedPackage {
            uuid: uuid::Uuid::new_v4(),
            part: uuid::Uuid::new_v4(),
            package: uuid::Uuid::new_v4(),
            reference: "U1".into(),
            value: String::new(),
            position: Point::new(9_000_000, 1_000_000),
            rotation: 90,
            layer: 7,
            locked: false,
        };
        let stackup = Stackup {
            layers: [7, 31, 63]
                .map(|id| StackupLayer::new(id, "copper", StackupLayerType::Copper, 1))
                .to_vec(),
        };
        let top = area.placed(&package, &stackup).unwrap();
        assert_eq!(top.kind, "copper");
        assert_eq!(top.layers, [7]);
        assert_eq!(top.polygon.vertices[0], Point::new(7_000_000, 2_000_000));
        package.layer = 63;
        let back = area.placed(&package, &stackup).unwrap();
        assert_eq!(back.layers, [63]);
        assert_eq!(top.uuid, back.uuid);
        assert_eq!(back.polygon.vertices[0], Point::new(7_000_000, 0));
        for invalid in [
            RULE.replace("vias allowed", "vias not_allowed"),
            RULE.replace("(xy 4 2)(xy 4 3)", "(xy 4 3)(xy 4 2)"),
            RULE.replace("F.Cu", "F.Mask"),
        ] {
            assert!(areas(&invalid).is_err());
        }
    }
    #[test]
    #[ignore = "requires installed KiCad Nordic nRF9160 source"]
    fn real_nordic_retains_keepout_and_pad_thermal_orientation() {
        let path = std::path::Path::new(
            "/usr/share/kicad/footprints/Package_LGA.pretty/Nordic_nRF9160-SIxx_LGA-102-59EP_16.0x10.5mm_P0.5mm.kicad_mod",
        );
        let part = super::super::convert(path).unwrap();
        assert_eq!(part.footprint.pour_keepouts.len(), 1);
        let area = &part.footprint.pour_keepouts[0];
        assert_eq!(
            area.uuid.to_string(),
            "3f4856a8-02c3-4dbb-894c-c56707300b1b"
        );
        assert_eq!(
            area.boundary.bounding_box().unwrap().min,
            Point::new(-7_600_000, -4_850_000)
        );
        assert_eq!(part.padstacks.len(), 161);
        assert!(part.padstacks.iter().all(|s| {
            s.thermal.as_ref().and_then(|t| t.bridge_angle_microdegrees) == Some(45_000_000)
        }));
    }
}
