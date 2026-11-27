use super::{Node, Result, length, point, refusal};
use crate::{
    ir::geometry::{Point, Polygon},
    pool::{FootprintCurve, FootprintDrawing, FootprintDrawingLayer, Primitive},
};

pub(super) struct Graphics {
    pub fabrication: crate::pool::footprint_constraints::FootprintConstraints,
    pub drawings: Vec<FootprintDrawing>,
    pub courtyard: Polygon,
    pub additional_courtyards: Vec<Polygon>,
    pub silkscreen: Vec<Primitive>,
    pub fab: Vec<Primitive>,
    pub mechanical: Vec<Primitive>,
}

pub(super) fn convert(root: &Node, source: &str, warnings: &mut Vec<String>) -> Result<Graphics> {
    let mut out = Graphics {
        fabrication: Default::default(),
        drawings: vec![],
        courtyard: Polygon::new(vec![]),
        additional_courtyards: vec![],
        silkscreen: vec![],
        fab: vec![],
        mechanical: vec![],
    };
    let mut edges = Vec::new();
    let mut rear_edges = Vec::new();
    let mut text_notice = false;
    let mut drawing_ids = std::collections::HashSet::new();
    for (ordinal, node) in root.items().iter().skip(2).enumerate() {
        let Some(tag) = node.tag() else {
            return Err(refusal("unsupported root flag"));
        };
        if !matches!(
            tag,
            "fp_line" | "fp_arc" | "fp_rect" | "fp_circle" | "fp_poly" | "fp_text" | "property"
        ) {
            if !matches!(
                tag,
                "version"
                    | "generator"
                    | "generator_version"
                    | "layer"
                    | "descr"
                    | "tags"
                    | "attr"
                    | "pad"
                    | "model"
                    | "embedded_fonts"
                    | "zone"
                    | "zone_connect"
                    | "solder_mask_margin"
                    | "solder_paste_margin"
                    | "solder_paste_ratio"
                    | "solder_paste_margin_ratio"
                    | "uuid"
                    | "tstamp"
            ) {
                return Err(refusal(format!("unsupported source feature {tag}")));
            }
            continue;
        }
        let layer = node.required_child("layer")?.required_atom(1)?;
        let target = match layer {
            "F.SilkS" => &mut out.silkscreen,
            "F.Fab" => &mut out.fab,
            "F.CrtYd" | "B.CrtYd" | "B.SilkS" | "B.Fab" | "Dwgs.User" | "Cmts.User" | "F.Adhes"
            | "B.Adhes" => &mut out.mechanical,
            _ => return Err(refusal(format!("unsupported drawing layer {layer}"))),
        };
        if matches!(tag, "fp_text" | "property") {
            if matches!(
                layer,
                "F.CrtYd"
                    | "B.CrtYd"
                    | "B.SilkS"
                    | "B.Fab"
                    | "Dwgs.User"
                    | "Cmts.User"
                    | "F.Adhes"
                    | "B.Adhes"
            ) {
                return Err(refusal("layer-specific text requires native text geometry"));
            }
            let at = node.required_child("at")?;
            let rotation = if let Some(s) = at.atom(3) {
                let angle = crate::ir::units::parse_decimal_degrees(
                    s,
                    crate::ir::units::CanonicalAngleScale::new(1),
                    true,
                )
                .map_err(|_| refusal("invalid text rotation"))?
                .canonical_value;
                i32::try_from(angle)
                    .map_err(|_| refusal("text rotation exceeds the native angle range"))?
            } else {
                0
            };
            let hidden = node.flag("hide");
            if !hidden {
                target.push(Primitive::Text {
                    options: Default::default(),
                    text: node.required_atom(2)?.into(),
                    position: point(at)?,
                    rotation,
                });
            }
            text_notice = true;
            continue;
        }
        let width = if let Some(stroke) = node.child("stroke") {
            if stroke
                .child("type")
                .is_some_and(|n| !matches!(n.atom(1), Some("solid" | "default")))
            {
                return Err(refusal("non-solid graphics stroke"));
            }
            length(stroke.required_child("width")?, 1)?
        } else {
            length(node.required_child("width")?, 1)?
        };
        let filled = match node.child("fill") {
            None => false,
            Some(fill) => match fill.required_atom(1)? {
                "no" if fill.items().len() == 2 => false,
                "yes" | "solid"
                    if matches!(tag, "fp_poly" | "fp_rect" | "fp_circle")
                        && fill.items().len() == 2 =>
                {
                    true
                }
                _ => return Err(refusal("unsupported footprint graphics fill")),
            },
        };
        if width < 0 || (width == 0 && !filled) {
            return Err(refusal("nonpositive graphics width"));
        }
        if matches!(
            layer,
            "F.CrtYd"
                | "B.CrtYd"
                | "B.SilkS"
                | "B.Fab"
                | "Dwgs.User"
                | "Cmts.User"
                | "F.Adhes"
                | "B.Adhes"
        ) && matches!(tag, "fp_line" | "fp_rect" | "fp_circle" | "fp_poly")
        {
            let boundary = if layer == "B.CrtYd" {
                &mut rear_edges
            } else {
                &mut edges
            };
            let curve = super::layer_outlines::convert(node, tag, layer, filled, boundary)?;
            store_curve(
                &mut out,
                &mut drawing_ids,
                node,
                source,
                ordinal,
                layer,
                width,
                curve,
            )?;
            continue;
        }
        if tag == "fp_poly" {
            let mut vertices = node
                .required_child("pts")?
                .items()
                .iter()
                .skip(1)
                .map(|xy| {
                    if xy.tag() != Some("xy") || xy.items().len() != 3 {
                        return Err(refusal("unsupported polygon vertex"));
                    }
                    point(xy)
                })
                .collect::<Result<Vec<_>>>()?;
            if vertices.first() == vertices.last() {
                vertices.pop();
            }
            let distinct = vertices
                .iter()
                .map(|p| (p.x, p.y))
                .collect::<std::collections::BTreeSet<_>>();
            if distinct.len() < 3 || distinct.len() != vertices.len() {
                return Err(refusal("polygon needs distinct vertices"));
            }
            let area = vertices
                .iter()
                .zip(vertices.iter().cycle().skip(1))
                .try_fold(0i128, |sum, (a, b)| {
                    let cross = i128::from(a.x)
                        .checked_mul(i128::from(b.y))?
                        .checked_sub(i128::from(b.x).checked_mul(i128::from(a.y))?)?;
                    sum.checked_add(cross)
                })
                .ok_or_else(|| refusal("polygon extent overflow"))?;
            if area == 0 {
                return Err(refusal("polygon has no area"));
            }
            // The existing native projection uses closed polygons for filled
            // regions and polylines for strokes. Repeat the first point to
            // retain an unfilled polygon's closing segment without filling it.
            if !filled {
                vertices.push(vertices[0]);
            }
            target.push(Primitive::Polygon {
                polygon: Polygon {
                    vertices,
                    closed: filled,
                },
                width,
            });
            continue;
        }
        let a = point(node.required_child(if tag == "fp_circle" {
            "center"
        } else {
            "start"
        })?)?;
        let b = point(node.required_child("end")?)?;
        let primitive = match tag {
            "fp_arc" => {
                let mid = point(node.required_child("mid")?)?;
                let curve = FootprintCurve::Arc {
                    from: a,
                    midpoint: mid,
                    to: b,
                };
                store_curve(
                    &mut out,
                    &mut drawing_ids,
                    node,
                    source,
                    ordinal,
                    layer,
                    width,
                    curve,
                )?;
                continue;
            }
            "fp_line" => Primitive::Line {
                from: a,
                to: b,
                width,
            },
            "fp_rect" => {
                let min = Point::new(a.x.min(b.x), a.y.min(b.y));
                let max = Point::new(a.x.max(b.x), a.y.max(b.y));
                let corners = [min, Point::new(max.x, min.y), max, Point::new(min.x, max.y)];
                if filled {
                    if min.x == max.x || min.y == max.y {
                        return Err(refusal("invalid filled rectangle"));
                    }
                    Primitive::Polygon {
                        polygon: Polygon::new(corners.to_vec()),
                        width,
                    }
                } else if layer == "F.SilkS" {
                    // Placement projects a native Rect into a filled board polygon.
                    // Carry the source outline as four connected strokes instead.
                    let mut vertices = corners.to_vec();
                    vertices.push(min);
                    Primitive::Polygon {
                        polygon: Polygon {
                            vertices,
                            closed: false,
                        },
                        width,
                    }
                } else {
                    Primitive::Rect { min, max, width }
                }
            }
            "fp_circle" => {
                let dx = i128::from(b.x) - i128::from(a.x);
                let dy = i128::from(b.y) - i128::from(a.y);
                let square = dx
                    .checked_mul(dx)
                    .and_then(|v| dy.checked_mul(dy).and_then(|w| v.checked_add(w)))
                    .ok_or_else(|| refusal("circle extent overflow"))?;
                let radius = (square as u128).isqrt();
                // Some fabrication drawings carry a zero-radius stroked mark.
                // Retain its exact centre, radius and pen width in the library.
                if !filled && radius * radius != square as u128 {
                    let curve = FootprintCurve::CircleThrough { center: a, rim: b };
                    store_curve(
                        &mut out,
                        &mut drawing_ids,
                        node,
                        source,
                        ordinal,
                        layer,
                        width,
                        curve,
                    )?;
                    continue;
                }
                if (radius == 0 && layer != "F.Fab")
                    || radius * radius != square as u128
                    || radius > i64::MAX as u128
                {
                    return Err(refusal("circle radius is not exact integer nanometres"));
                }
                if filled {
                    let curve = FootprintCurve::FilledCircle {
                        center: a,
                        radius: radius as i64,
                    };
                    store_curve(
                        &mut out,
                        &mut drawing_ids,
                        node,
                        source,
                        ordinal,
                        layer,
                        width,
                        curve,
                    )?;
                    continue;
                }
                Primitive::Circle {
                    center: a,
                    radius: radius as i64,
                    width,
                }
            }
            _ => unreachable!(),
        };
        target.push(primitive);
    }
    for finding in out
        .drawings
        .iter()
        .filter_map(|drawing| drawing.range_finding(false))
    {
        warnings.push(finding.message());
    }
    if text_notice {
        warnings.push("Text contents/position/rotation retained; font, size and effects use native display defaults. Original source remains in provenance.".into());
        warnings.push("Footprint preview shows copper and supported outlines; retained reference/value text is not shown in this preview.".into());
    }
    use crate::pool::FootprintFace::{Back, Front};
    for (side, edges) in [(Front, edges), (Back, rear_edges)] {
        let Some(boundary) = out
            .fabrication
            .courtyard
            .courtyard_boundaries
            .iter()
            .find(|b| b.face == side)
        else {
            continue;
        };
        let mut polygons = courtyard_contours(&boundary.outer, side, edges, warnings)?;
        if side == Front && !polygons.is_empty() {
            out.courtyard = polygons.remove(0);
            out.additional_courtyards = polygons
        }
        for finding in boundary.strokes().filter_map(|s| s.range_finding(side)) {
            warnings.push(finding.message());
        }
    }
    if out.fabrication.courtyard.courtyard_boundaries.is_empty() {
        warnings.push("No source courtyard; none has been synthesized.".into());
    }
    let boundaries = &mut out.fabrication.courtyard.courtyard_boundaries;
    *boundaries = std::mem::take(boundaries)
        .into_iter()
        .flat_map(|b| crate::pool::courtyard::CourtyardBoundary::from_strokes(b.face, b.outer))
        .collect();
    Ok(out)
}

// Both faces retain their exact native drawing paths. The legacy straight
// courtyard field is a front-face projection only.
fn courtyard_contours(
    drawings: &[crate::pool::courtyard::BoundaryStroke],
    side: crate::pool::FootprintFace,
    mut edges: Vec<(Point, Point)>,
    warnings: &mut Vec<String>,
) -> Result<Vec<Polygon>> {
    if drawings.iter().any(|d| d.range_finding(side).is_some()) {
        // Every authored stroke remains in drawings. This face has no certified clearance contour.
        return Ok(Vec::new());
    }
    if crate::pool::open_source_courtyard(drawings, side).is_some() {
        let notice =
            "source-courtyard-open: original artwork retained; courtyard clearance unresolved.";
        if !warnings.iter().any(|s| s == notice) {
            warnings.push(notice.into());
        }
        return Ok(Vec::new());
    }
    if drawings
        .iter()
        .any(|d| matches!(d.curve, FootprintCurve::Arc { .. }))
    {
        if super::curved_courtyard::closed_caps(drawings, &edges) {
            return Ok(Vec::new());
        }
        return Err(refusal("unverified curved courtyard boundary"));
    }
    let mut contours = Vec::new();
    while !edges.is_empty() {
        let contour = stitch(&mut edges)?;
        for prior in &contours {
            let overlap = crate::board::occupied_copper::polygons_within(
                prior,
                &contour,
                0,
                crate::board::nominal_geometry::DistanceBoundary::Inclusive,
            )
            .map_err(|e| refusal(format!("courtyard contour comparison: {e:?}")))?;
            if overlap {
                return Err(refusal(
                    "touching or nested courtyard contours require source review",
                ));
            }
        }
        contours.push(contour);
    }
    super::curved_courtyard::validate_separate_circles(drawings, &contours)?;
    Ok(contours)
}

fn stitch(edges: &mut Vec<(Point, Point)>) -> Result<Polygon> {
    let (start, mut end) = edges.remove(0);
    let mut points = vec![start];
    while end != start {
        points.push(end);
        let candidates: Vec<_> = edges
            .iter()
            .enumerate()
            .filter(|(_, e)| e.0 == end || e.1 == end)
            .map(|(i, _)| i)
            .collect();
        if candidates.len() != 1 {
            return Err(refusal("courtyard is open, branching or ambiguous"));
        }
        let edge = edges.remove(candidates[0]);
        end = if edge.0 == end { edge.1 } else { edge.0 };
    }
    if points.len() < 3 {
        return Err(refusal("degenerate courtyard contour"));
    }
    let polygon = Polygon::new(points);
    crate::board::occupied_copper::validate_polygon(&polygon)
        .map_err(|e| refusal(format!("invalid courtyard contour: {e:?}")))?;
    Ok(polygon)
}

fn store_curve(
    out: &mut Graphics,
    ids: &mut std::collections::HashSet<uuid::Uuid>,
    node: &Node,
    source: &str,
    ordinal: usize,
    layer: &str,
    width: i64,
    curve: FootprintCurve,
) -> Result<()> {
    let uuid = match node.child("uuid").or_else(|| node.child("tstamp")) {
        Some(id) => uuid::Uuid::parse_str(id.required_atom(1)?)
            .map_err(|_| refusal("invalid source drawing UUID"))?,
        None => super::identity(source, &format!("drawing:{ordinal}")),
    };
    if !ids.insert(uuid) {
        return Err(refusal("duplicate footprint drawing identity"));
    }
    use crate::pool::{
        FootprintFace::{Back, Front},
        courtyard::{BoundaryStroke, CourtyardBoundary},
    };
    if matches!(layer, "F.CrtYd" | "B.CrtYd") {
        let face = if layer == "F.CrtYd" { Front } else { Back };
        let stroke = BoundaryStroke {
            uuid,
            width_nm: width,
            curve,
        };
        let list = &mut out.fabrication.courtyard.courtyard_boundaries;
        if let Some(boundary) = list.iter_mut().find(|b| b.face == face) {
            boundary.outer.push(stroke);
        } else {
            list.push(CourtyardBoundary {
                face,
                outer: vec![stroke],
                holes: vec![],
            });
        }
        return Ok(());
    }
    if matches!(layer, "F.Adhes" | "B.Adhes") {
        let face = if layer == "F.Adhes" { Front } else { Back };
        return crate::pool::legacy_footprint::classify(
            uuid,
            face,
            width,
            curve,
            &mut out.fabrication.process_definition,
            &mut out.fabrication.body_features,
        )
        .map_err(|e| refusal(e.to_string()));
    }
    let layer = match layer {
        "F.SilkS" => FootprintDrawingLayer::FrontSilkscreen,
        "F.Fab" => FootprintDrawingLayer::FrontFabrication,
        "B.Fab" => FootprintDrawingLayer::BackFabrication,
        "B.SilkS" => FootprintDrawingLayer::BackSilkscreen,
        "Dwgs.User" => FootprintDrawingLayer::UserDrawings,
        "Cmts.User" => FootprintDrawingLayer::UserComments,
        _ => return Err(refusal("unsupported footprint curve layer")),
    };
    let drawing = FootprintDrawing {
        render_intent: None,
        emit_to_fabrication: None,
        uuid,
        layer,
        width,
        curve,
    };
    if drawing.range_finding(false).is_some() {
        out.drawings.push(drawing);
        return Ok(());
    }
    for geometry in drawing
        .curve
        .projected_geometry(Ok)
        .map_err(|e| refusal(e.to_string()))?
    {
        let graphic = crate::board::graphics::BoardGraphic {
            artwork_origin: None,
            uuid,
            layer: 0,
            width,
            geometry,
            import_key: None,
        };
        graphic
            .validate()
            .map_err(|e| refusal(format!("invalid footprint curve: {e:?}")))?;
    }
    out.drawings.push(drawing);
    Ok(())
}
