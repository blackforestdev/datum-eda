use super::{Node, Result, identity, length, point, refusal};
use crate::pool::{
    Pad, PadFunction, Padstack, PadstackAperture as A, PadstackLayerSpan as S,
    PadstackMaskPolicy as M, PadstackPastePolicy as P, StencilFace, StencilWindow,
};
use std::collections::HashMap;

#[derive(Debug, PartialEq)]
pub(super) struct ConvertedPads {
    pub pads: HashMap<uuid::Uuid, Pad>,
    pub padstacks: Vec<Padstack>,
    pub stencil_windows: Vec<StencilWindow>,
    pub mask_openings: Vec<crate::pool::ProcessOpening>,
    pub mounting_holes: Vec<crate::pool::MountingHole>,
}

pub(super) fn convert(root: &Node, source: &str) -> Result<ConvertedPads> {
    let footprint_connection = zone_connection(root)?;
    let mut ratios = root
        .children("solder_paste_ratio")
        .chain(root.children("solder_paste_margin_ratio"));
    let footprint_paste_ratio = ratios.next();
    if ratios.next().is_some() || footprint_paste_ratio.is_some_and(|r| r.items().len() != 2) {
        return Err(refusal("ambiguous footprint paste margin ratio"));
    }
    let mut pads = HashMap::new();
    let mut stacks = Vec::new();
    let mut windows = Vec::new();
    let mut mask_openings = Vec::new();
    let mut opening_ids = std::collections::HashSet::new();
    let mut holes = Vec::new();
    for (index, node) in root.children("pad").enumerate() {
        if node.atom(2) == Some("np_thru_hole") {
            let hole = super::mounting_holes::convert(node, root, source, index)?;
            if holes
                .iter()
                .any(|h: &crate::pool::MountingHole| h.uuid == hole.uuid)
            {
                return Err(refusal("duplicate mounting hole identity"));
            }
            holes.push(hole);
            continue;
        }
        let custom = node.atom(3) == Some("custom");
        if custom && (node.atom(2) != Some("smd") || node.child("drill").is_some()) {
            return Err(refusal("custom copper requires an undrilled surface land"));
        }
        let connection = zone_connection(node)?.or(footprint_connection);
        let mut pad_function =
            (node.atom(2) == Some("connect")).then_some(PadFunction::ConnectorContact);
        for child in node.items().iter().skip(4) {
            if child.tag().is_none() {
                return Err(refusal("unsupported pad flag alters copper membership"));
            }
            // Through padstacks already retain copper on every traversed layer.
            if child.tag() == Some("remove_unused_layers")
                && node.atom(2) == Some("thru_hole")
                && child.items().len() == 2
                && child.atom(1) == Some("no")
            {
                continue;
            }
            if child.tag() == Some("property") {
                let role = match (child.atom(1), child.items().len()) {
                    (Some("pad_prop_bga"), 2) => PadFunction::Bga,
                    (Some("pad_prop_heatsink"), 2) => PadFunction::Heatsink,
                    (Some("pad_prop_fiducial_loc"), 2) => {
                        return Err(refusal(format!(
                            "pad {index}: fiducial requires a nonterminal land"
                        )));
                    }
                    _ => return Err(refusal(format!("pad {index}: unsupported pad property"))),
                };
                if pad_function.replace(role).is_some() {
                    return Err(refusal(format!("pad {index}: duplicate pad property")));
                }
                continue;
            }
            if custom && matches!(child.tag(), Some("options" | "primitives")) {
                continue;
            }
            if !matches!(
                child.tag(),
                Some(
                    "at" | "size"
                        | "layers"
                        | "drill"
                        | "zone_connect"
                        | "thermal_bridge_angle"
                        | "roundrect_rratio"
                        | "solder_mask_margin"
                        | "solder_paste_margin"
                        | "solder_paste_margin_ratio"
                        | "uuid"
                        | "tstamp"
                )
            ) {
                return Err(refusal(format!(
                    "pad {index}: unsupported {}",
                    child.tag().unwrap_or("feature")
                )));
            }
        }
        let name = node.required_atom(1)?.to_owned();
        if pad_function.is_some() && name.is_empty() {
            return Err(refusal(format!(
                "pad {index}: physical pad function requires a nonterminal land"
            )));
        }
        let through = match node.required_atom(2)? {
            "smd" | "connect" => false,
            "thru_hole" => true,
            other => return Err(refusal(format!("pad {name}: unsupported mounting {other}"))),
        };
        let at = node.required_child("at")?;
        let anchor = point(at)?;
        let size = node.required_child("size")?;
        let (mut w, mut h) = (length(size, 1)?, length(size, 2)?);
        if w <= 0 || h <= 0 {
            return Err(refusal(format!("pad {name}: nonpositive size")));
        }
        let shape = node.required_atom(3)?;
        let angle = pad_angle(at)?;
        let layers: Vec<_> = node
            .required_child("layers")?
            .items()
            .iter()
            .skip(1)
            .map(|n| match n {
                Node::Atom(s) => Ok(s.as_str()),
                _ => Err(refusal("invalid pad layers")),
            })
            .collect::<Result<_>>()?;
        let stencil_face = match layers.as_slice() {
            ["F.Paste"] | ["F.Mask"] | ["F.Mask", "F.Paste"] | ["F.Paste", "F.Mask"] => {
                Some(StencilFace::Front)
            }
            ["B.Paste"] | ["B.Mask"] | ["B.Mask", "B.Paste"] | ["B.Paste", "B.Mask"] => {
                Some(StencilFace::Back)
            }
            _ => None,
        };
        if stencil_face.is_none() && shape != "circle" {
            match angle {
                0 | 180 => {}
                90 | 270 => std::mem::swap(&mut w, &mut h),
                _ => {
                    return Err(refusal(format!(
                        "pad {name}: noncardinal rotation is not supported"
                    )));
                }
            }
        }
        let aperture = match shape {
            "custom" if stencil_face.is_none() => {
                A::Polygon(super::custom_pads::polygon_land(node)?)
            }
            "circle" if w == h => A::Circle { diameter_nm: w },
            "rect" => A::Rect {
                width_nm: w,
                height_nm: h,
            },
            "roundrect" => {
                let field = node.required_child("roundrect_rratio")?;
                if field.items().len() != 2 || node.children("roundrect_rratio").count() != 1 {
                    return Err(refusal("ambiguous rounded pad radius ratio"));
                }
                let token = field.required_atom(1)?;
                match crate::ir::units::parse_ratio_ppm(token) {
                    Ok(ratio) if (0..=500_000).contains(&ratio) => A::RoundRect {
                        width_nm: w,
                        height_nm: h,
                        rratio_ppm: ratio as u32,
                        chamfer: Default::default(),
                    },
                    Ok(_) => return Err(refusal("rounded pad radius ratio outside 0..0.5")),
                    Err(_) => A::SourceRoundRect {
                        width_nm: w,
                        height_nm: h,
                        corner: crate::pool::SourceCornerRadius::from_source(token, w, h).map_err(
                            |e| refusal(format!("invalid rounded pad source ratio: {e:?}")),
                        )?,
                    },
                }
            }
            // A capsule is exactly a rounded rectangle with half-minimum radius.
            "oval" => A::RoundRect {
                width_nm: w,
                height_nm: h,
                rratio_ppm: 500_000,
                chamfer: Default::default(),
            },
            other => return Err(refusal(format!("pad {name}: unsupported shape {other}"))),
        };
        if let Some(face) = stencil_face {
            let explicit_margin = [
                "solder_mask_margin",
                "solder_paste_margin",
                "solder_paste_margin_ratio",
            ]
            .iter()
            .any(|key| node.child(key).is_some() || root.child(key).is_some())
                || footprint_paste_ratio.is_some();
            if explicit_margin && root.child("version").and_then(|v| v.atom(1)) != Some("20241229")
            {
                return Err(refusal(
                    "unknown source semantics for copper-free process opening with margin overrides",
                ));
            }
            if through
                || pad_function.is_some()
                || node.child("thermal_bridge_angle").is_some()
                || !name.is_empty()
                || node.child("drill").is_some()
            {
                return Err(refusal(format!(
                    "pad {index}: unsupported stencil-only overrides, drill or terminal"
                )));
            }
            let uuid = match node.child("uuid").or_else(|| node.child("tstamp")) {
                Some(id) => uuid::Uuid::parse_str(id.required_atom(1)?)
                    .map_err(|_| refusal("invalid source stencil window identity"))?,
                None => identity(source, &format!("stencil:{index}")),
            };
            if !opening_ids.insert(uuid) {
                return Err(refusal("duplicate stencil window identity"));
            }
            let opening = StencilWindow {
                uuid,
                face,
                center: anchor,
                rotation: angle as i32,
                aperture,
            };
            if layers.iter().any(|l| l.ends_with(".Mask")) {
                mask_openings.push(opening.clone());
            }
            if layers.iter().any(|l| l.ends_with(".Paste")) {
                windows.push(opening);
            }
            continue;
        }
        let (layer, expected): (_, &[&str]) = if through {
            (
                1,
                &[
                    "*.Cu", "*.Mask", "F.Mask", "B.Mask", "*.Paste", "F.Paste", "B.Paste",
                ],
            )
        } else if layers.contains(&"B.Cu") {
            (31, &["B.Cu", "B.Mask", "B.Paste"])
        } else {
            (1, &["F.Cu", "F.Mask", "F.Paste"])
        };
        if layers.iter().any(|l| !expected.contains(l)) || !layers.contains(&expected[0]) {
            return Err(refusal(format!(
                "pad {name}: unsupported copper/process layer membership"
            )));
        }
        let process_faces = if !through {
            let face = if layer == 31 {
                crate::pool::FootprintFace::Back
            } else {
                crate::pool::FootprintFace::Front
            };
            Some(crate::pool::PadstackProcessFaces {
                mask: layers.iter().any(|l| l.ends_with(".Mask")).then_some(face),
                paste: layers.iter().any(|l| l.ends_with(".Paste")).then_some(face),
            })
        } else if layers
            .iter()
            .any(|l| matches!(*l, "F.Mask" | "B.Mask" | "*.Paste" | "F.Paste" | "B.Paste"))
        {
            let side = |front: &str,
                        back: &str,
                        both: &str|
             -> Result<Option<crate::pool::FootprintFace>> {
                let (f, b) = (layers.contains(&front), layers.contains(&back));
                if (f || b) && layers.contains(&both) {
                    return Err(refusal("ambiguous through-pad process face membership"));
                }
                Ok(match (f, b) {
                    (true, false) => Some(crate::pool::FootprintFace::Front),
                    (false, true) => Some(crate::pool::FootprintFace::Back),
                    _ => None,
                })
            };
            Some(crate::pool::PadstackProcessFaces {
                mask: side("F.Mask", "B.Mask", "*.Mask")?,
                paste: side("F.Paste", "B.Paste", "*.Paste")?,
            })
        } else {
            None
        };
        let (position, routing_anchor_offset_nm) = if through {
            (anchor, None)
        } else {
            surface_land(node, anchor, angle)?
        };
        let (drill_nm, bore) = if through {
            let (diameter, bore) = super::slots::plated(node.required_child("drill")?, at, w, h)?;
            (Some(diameter), bore)
        } else {
            (None, Default::default())
        };
        let margin = |tag| -> Result<Option<i64>> {
            node.child(tag)
                .or_else(|| root.child(tag))
                .map(|n| length(n, 1))
                .transpose()
        };
        let mask_margin = margin("solder_mask_margin")?;
        let paste_margin = margin("solder_paste_margin")?;
        let paste_ratio = node
            .child("solder_paste_margin_ratio")
            .or(footprint_paste_ratio)
            .map(ratio_ppm)
            .transpose()?;
        if (mask_margin.is_some() || paste_margin.is_some() || paste_ratio.is_some())
            && root.child("version").and_then(|v| v.atom(1)) != Some("20241229")
        {
            return Err(refusal(
                "explicit process overrides require the supported 20241229 source version; legacy override inheritance is ambiguous",
            ));
        }
        let mask_policy = if !layers.iter().any(|l| l.ends_with(".Mask")) {
            M::Tented
        } else {
            match mask_margin {
                Some(n) => M::ExpansionNm(n),
                None => M::Inherit,
            }
        };
        let paste_policy = if !layers.iter().any(|l| l.ends_with(".Paste")) {
            P::None
        } else {
            match (paste_margin, paste_ratio) {
                (None, None) => P::Inherit,
                (Some(n), Some(0)) => P::ExpansionNm(n),
                (margin_nm, ratio_ppm) => P::PerEdgeOverrides {
                    margin_nm,
                    ratio_ppm,
                },
            }
        };
        let uuid = identity(source, &format!("pad:{index}"));
        // Padstack identity is minted from content once every field is populated
        // (below), so the seed here is a placeholder. The composed name is still
        // built so an absent source footprint name still refuses exactly as
        // before, then dropped (PM068 D2(b)) since identity no longer depends on
        // it and the parent-footprint prefix is what blocks cross-footprint reuse.
        let mut stack = Padstack::new(
            uuid::Uuid::nil(),
            format!("{} pad {} ({index})", root.required_atom(1)?, name),
        );
        let mut bridge_angles = node.children("thermal_bridge_angle");
        if let Some(bridge) = bridge_angles.next() {
            if bridge_angles.next().is_some() || bridge.items().len() != 2 || angle != 0 {
                return Err(refusal("ambiguous or rotated pad thermal bridge angle"));
            }
            let degrees = crate::ir::units::parse_decimal_degrees(
                bridge.required_atom(1)?,
                crate::ir::units::CanonicalAngleScale::new(1_000_000),
                true,
            )
            .map_err(|_| refusal("invalid pad thermal bridge angle"))?;
            stack.thermal = Some(crate::pool::PadstackThermal {
                bridge_angle_microdegrees: Some(
                    degrees.canonical_value.rem_euclid(360_000_000) as i32
                ),
                ..Default::default()
            });
        }
        stack.zone_connection = connection;
        stack.mask_geometry =
            (shape == "rect").then_some(crate::pool::PadstackMaskGeometry::OffsetRectangle);
        stack.routing_anchor_offset_nm = routing_anchor_offset_nm;
        stack.process_faces = process_faces;
        stack.pad_function = pad_function;
        stack.aperture = Some(aperture);
        stack.drill_nm = drill_nm;
        stack.bore = bore;
        stack.plated = Some(through);
        stack.layer_span = if through {
            S::Through
        } else if layer == 31 {
            S::BackSurface
        } else {
            S::FrontSurface
        };
        stack.mask_policy = mask_policy;
        stack.paste_policy = paste_policy;
        // Mint the shared content-addressed identity over the fully-built
        // padstack (the Coalesce remap and this import assign the SAME UUID for
        // identical content, so a re-import is idempotent against the remapped
        // store) and de-embed the composed name (PM068 D2(b)). The pad use keeps
        // its provenance identity.
        let (_address, padstack_uuid) =
            crate::substrate::padstack_content_address::content_identity(&serde_json::to_value(
                &stack,
            )?)?;
        stack.uuid = padstack_uuid;
        stack.name = String::new();
        pads.insert(
            uuid,
            Pad {
                rotation: 0,
                uuid,
                name,
                position,
                padstack: padstack_uuid,
                layer,
            },
        );
        stacks.push(stack);
    }
    Ok(ConvertedPads {
        pads,
        padstacks: stacks,
        stencil_windows: windows,
        mask_openings,
        mounting_holes: holes,
    })
}

pub(super) fn pad_angle(at: &Node) -> Result<i64> {
    let Some(token) = at.atom(3) else {
        return Ok(0);
    };
    crate::ir::units::parse_decimal_degrees(
        token,
        crate::ir::units::CanonicalAngleScale::new(1),
        true,
    )
    .map(|angle| angle.canonical_value.rem_euclid(360))
    .map_err(|_| refusal("invalid pad rotation"))
}

/// KiCad pad angles rotate local vectors clockwise in footprint coordinates.
pub(super) fn pad_vector(delta: crate::ir::geometry::Point, angle: i64) -> Result<(i128, i128)> {
    let (x, y) = (i128::from(delta.x), i128::from(delta.y));
    match angle {
        0 => Ok((x, y)),
        90 => Ok((y, -x)),
        180 => Ok((-x, -y)),
        270 => Ok((-y, x)),
        _ => Err(refusal("unsupported noncardinal pad vector")),
    }
}

/// KiCad uses a drill block without a bore size containing only (offset x y) to
/// displace an undrilled surface land from its routing point.
fn surface_land(
    node: &Node,
    anchor: crate::ir::geometry::Point,
    angle: i64,
) -> Result<(
    crate::ir::geometry::Point,
    Option<crate::ir::geometry::Point>,
)> {
    use crate::ir::geometry::Point;
    let mut drills = node.children("drill");
    let Some(drill) = drills.next() else {
        return Ok((anchor, None));
    };
    let offset = drill
        .child("offset")
        .filter(|n| drill.items().len() == 2 && n.items().len() == 3)
        .ok_or_else(|| refusal("SMD pad cannot contain a physical bore"))?;
    if drills.next().is_some() {
        return Err(refusal("ambiguous SMD pad offset"));
    }
    let delta = point(offset)?;
    if delta == Point::zero() {
        return Ok((anchor, None));
    }
    let (dx, dy) = pad_vector(delta, angle)?;
    let coordinate =
        |v| i64::try_from(v).map_err(|_| refusal("SMD land offset outside coordinate range"));
    Ok((
        Point::new(
            coordinate(i128::from(anchor.x) + dx)?,
            coordinate(i128::from(anchor.y) + dy)?,
        ),
        Some(Point::new(coordinate(-dx)?, coordinate(-dy)?)),
    ))
}

fn ratio_ppm(node: &Node) -> Result<i64> {
    if node.items().len() != 2 {
        return Err(refusal("invalid ratio field"));
    }
    let field = node.required_atom(0)?;
    crate::ir::units::parse_ratio_ppm(node.required_atom(1)?).map_err(|reason| {
        refusal(format!(
            "{field} requires a dimensionless ratio exactly representable in ppm ({reason:?})"
        ))
    })
}

fn zone_connection(node: &Node) -> Result<Option<crate::pool::PadZoneConnection>> {
    use crate::pool::PadZoneConnection;
    let mut values = node.children("zone_connect");
    let Some(value) = values.next() else {
        return Ok(None);
    };
    if values.next().is_some() || value.items().len() != 2 {
        return Err(refusal("ambiguous zone connection"));
    }
    match value.required_atom(1)? {
        "-1" => Ok(None),
        "0" => Ok(Some(PadZoneConnection::Isolated)),
        "1" => Ok(Some(PadZoneConnection::Thermal)),
        "2" => Ok(Some(PadZoneConnection::Solid)),
        _ => Err(refusal("unsupported source zone connection")),
    }
}
