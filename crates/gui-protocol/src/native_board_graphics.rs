//! PM057 projection and qualification consume recorded sources, never scene IDs.
use crate::selection_geometry::Rational as R;
use crate::selection_geometry_catalog::{LayoutPoint, QualificationGeometry as Q};
use crate::{BoardGraphicPrimitive, PointNm, layer_id};
use eda_engine::board::graphics::{BoardGraphic, GraphicGeometry as G};
use eda_engine::ir::geometry::Point;
use serde_json::Value;
pub(crate) mod courtyards;
mod openings;
pub(crate) use openings::{aperture_path, opening_path};

fn point(p: Point) -> PointNm {
    PointNm { x: p.x, y: p.y }
}
fn ring(points: &[Point]) -> Vec<PointNm> {
    points.iter().copied().map(point).collect()
}
fn corners(a: Point, b: Point) -> Vec<Point> {
    vec![a, Point::new(b.x, a.y), b, Point::new(a.x, b.y)]
}
fn polygon(points: &[Point]) -> Vec<LayoutPoint> {
    points
        .iter()
        .map(|p| [R::integer(p.x.into()), R::integer(p.y.into())])
        .collect()
}

pub(super) fn project(board: &Value) -> anyhow::Result<(Vec<BoardGraphicPrimitive>, Vec<String>)> {
    let empty = Value::Object(Default::default());
    let map = board.get("graphics").unwrap_or(&empty);
    let mut result = Vec::new();
    let mut notices = Vec::new();
    for (key, value) in map
        .as_object()
        .ok_or_else(|| anyhow::anyhow!("Invalid graphic source map"))?
    {
        let graphic: BoardGraphic = serde_json::from_value(value.clone())?;
        graphic
            .validate()
            .map_err(|e| anyhow::anyhow!("Invalid graphic source: {e:?}"))?;
        anyhow::ensure!(
            key == &graphic.uuid.to_string(),
            "Graphic key/source mismatch"
        );
        let paths = match &graphic.geometry {
            G::Strokes { segments } => segments
                .iter()
                .map(|pair| ("line", ring(pair), vec![]))
                .collect(),
            geometry => vec![display_geometry(geometry)?],
        };
        for (index, (kind, path, holes)) in paths.into_iter().enumerate() {
            result.push(BoardGraphicPrimitive {
                object_id: if index == 0 {
                    format!("board-graphic:{}", graphic.uuid)
                } else {
                    format!("board-graphic:{}:{index}", graphic.uuid)
                },
                object_kind: "board_graphic".into(),
                primitive_kind: kind.into(),
                source_object_uuid: graphic.uuid.to_string(),
                layer_id: layer_id(graphic.layer),
                path,
                holes,
                width_nm: (graphic.width > 0).then_some(graphic.width),
            });
        }
    }
    if let Some(drawings) = board
        .get("component_footprint_sources")
        .and_then(Value::as_object)
    {
        let stackup = serde_json::from_value(board["stackup"].clone())?;
        let process = eda_engine::substrate::process_operations::capability_from_board(board)?;
        for (id, raw) in drawings {
            let package: eda_engine::board::PlacedPackage =
                serde_json::from_value(board["packages"][id].clone())?;
            let local = eda_engine::pool::Footprint::from_frozen_source(
                raw,
                board["component_courtyard_projections"].get(id),
            )?;
            let projection = eda_engine::pool::instance_delta::placed_drawings(
                &local,
                &board["packages"][id],
                &stackup,
                process.as_ref(),
            )?;
            for finding in &projection.unavailable {
                notices.push(format!("{}: {}", package.reference, finding.message()));
            }
            for boundary in local.open_source_courtyards() {
                notices.push(format!(
                    "{}: {}",
                    package.reference,
                    boundary.placed(&package, &stackup)?.message()
                ));
            }
            for area in &local.pour_keepouts {
                let placed = area.placed(&package, &stackup)?;
                result.push(BoardGraphicPrimitive {
                    object_id: format!("footprint-pour-keepout:{}", placed.uuid),
                    source_object_uuid: id.clone(),
                    object_kind: "footprint".into(),
                    primitive_kind: "pour_keepout".into(),
                    layer_id: layer_id(placed.layers[0]),
                    path: closed(ring(&placed.polygon.vertices)),
                    holes: Vec::new(),
                    width_nm: None,
                });
            }
            for hole in &local.mounting_holes {
                let center = hole.placed_center(&package, &stackup)?;
                let path = aperture_path(
                    &hole.aperture(hole.diameter_nm)?,
                    center,
                    package.rotation,
                    None,
                );
                result.push(BoardGraphicPrimitive {
                    object_id: format!(
                        "mounting-hole:{}",
                        uuid::Uuid::new_v5(&package.uuid, hole.uuid.as_bytes())
                    ),
                    source_object_uuid: id.clone(),
                    object_kind: "footprint".into(),
                    primitive_kind: "mounting_bore".into(),
                    layer_id: layer_id(package.layer),
                    path,
                    holes: Vec::new(),
                    width_nm: None,
                });
            }
            if !projection.unassigned_mechanical.is_empty() {
                notices.push(format!(
                    "{} has {} mechanical drawings awaiting their named board layers.",
                    package.reference,
                    projection.unassigned_mechanical.len()
                ));
            }
            for graphic in projection.graphics {
                let (kind, path, holes) = display_geometry(&graphic.geometry)?;
                result.push(BoardGraphicPrimitive {
                    object_id: format!("footprint-drawing:{}", graphic.uuid),
                    source_object_uuid: id.clone(),
                    object_kind: "footprint".into(),
                    primitive_kind: kind.into(),
                    layer_id: layer_id(graphic.layer),
                    path,
                    holes,
                    width_nm: (graphic.width > 0).then_some(graphic.width),
                });
            }
        }
    }
    openings::project(board, &mut result)?;
    Ok((result, notices))
}
fn closed(mut path: Vec<PointNm>) -> Vec<PointNm> {
    if let Some(&first) = path.first() {
        path.push(first);
    }
    path
}

pub(super) fn qualification(value: &Value) -> Option<Q> {
    let graphic: BoardGraphic = serde_json::from_value(value.clone()).ok()?;
    graphic.validate().ok()?;
    Some(match graphic.geometry {
        G::Line { from, to } => Q::Anchors(ring(&[from, to])),
        G::Strokes { segments } => Q::Anchors(segments.into_iter().flatten().map(point).collect()),
        G::Polyline { points } => Q::Anchors(ring(&points)),
        G::Arc { from, midpoint, to } => Q::Anchors(ring(&[from, midpoint, to])),
        G::Rectangle { from, to, filled } => {
            let c = corners(from, to);
            if filled {
                Q::Filled(vec![polygon(&c)])
            } else {
                Q::Anchors(ring(&c))
            }
        }
        G::Circle { center, radius, .. } => Q::Disk {
            center: point(center),
            radius,
        },
        G::Polygon {
            outer,
            holes,
            filled,
        } => {
            if filled {
                Q::Filled(vec![polygon(&outer)])
            } else {
                Q::Anchors(ring(
                    &outer
                        .into_iter()
                        .chain(holes.into_iter().flatten())
                        .collect::<Vec<_>>(),
                ))
            }
        }
    })
}

#[cfg(test)]
mod tests;

pub(crate) fn display_geometry(
    geometry: &G,
) -> anyhow::Result<(&'static str, Vec<PointNm>, Vec<Vec<PointNm>>)> {
    let filled = geometry.filled();
    Ok(match geometry {
        G::Strokes { .. } => anyhow::bail!("Disconnected strokes require separate display paths"),
        G::Line { from, to } => ("line", ring(&[*from, *to]), vec![]),
        G::Polyline { points } => ("polyline", ring(points), vec![]),
        G::Arc { from, midpoint, to } => (
            "arc",
            crate::kicad_scene_import::kicad_interpolate_arc_world(
                point(*from),
                point(*midpoint),
                point(*to),
            ),
            vec![],
        ),
        G::Rectangle { from, to, .. } => (
            if filled { "polygon" } else { "polyline" },
            closed(ring(&corners(*from, *to))),
            vec![],
        ),
        G::Circle { center, radius, .. } => {
            // Display sampling is deliberately excluded from source qualification.
            let mut path = Vec::new();
            for i in 0..=64 {
                let angle = std::f64::consts::TAU * f64::from(i) / 64.0;
                path.push(PointNm {
                    x: center
                        .x
                        .checked_add((*radius as f64 * angle.cos()).round() as i64)
                        .ok_or_else(|| anyhow::anyhow!("Circle display range"))?,
                    y: center
                        .y
                        .checked_add((*radius as f64 * angle.sin()).round() as i64)
                        .ok_or_else(|| anyhow::anyhow!("Circle display range"))?,
                });
            }
            (if filled { "polygon" } else { "polyline" }, path, vec![])
        }
        G::Polygon { outer, holes, .. } => (
            if filled { "polygon" } else { "polyline" },
            closed(ring(outer)),
            holes.iter().map(|h| closed(ring(h))).collect(),
        ),
    })
}
