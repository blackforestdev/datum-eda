use crate::board::{PlacedPad, Track, Via, Zone};
use crate::ir::geometry::{LayerId, Point, Polygon, Rect};

use super::ZoneFillCopperContext;

pub(super) fn polygon_has_area(polygon: &Polygon) -> bool {
    if !polygon.closed || polygon.vertices.len() < 3 {
        return false;
    }
    let Some(bounds) = polygon.bounding_box() else {
        return false;
    };
    if bounds.min.x == bounds.max.x || bounds.min.y == bounds.max.y {
        return false;
    }
    let mut unique = Vec::new();
    for point in &polygon.vertices {
        if !unique.contains(point) {
            unique.push(*point);
        }
    }
    unique.len() >= 3 && !polygon_self_intersects(polygon)
}

pub(super) fn collect_keepout_obstacles(
    context: &ZoneFillCopperContext,
    zone: &Zone,
    obstacles: &mut Vec<Rect>,
) -> usize {
    let mut count = 0;
    for keepout in &context.keepouts {
        if !keepout.layers.contains(&zone.layer)
            || !polygons_may_intersect(&keepout.polygon, &zone.polygon)
        {
            continue;
        }
        let Some(bounds) = keepout.polygon.bounding_box() else {
            continue;
        };
        obstacles.push(bounds);
        count += 1;
    }
    count
}

pub(super) fn collect_foreign_pad_obstacles<'a>(
    context: &'a ZoneFillCopperContext,
    zone: &Zone,
    obstacles: &mut Vec<Rect>,
) -> Option<&'a str> {
    for pad in &context.pads {
        if !pad_applies_to_layer(pad, zone.layer) {
            continue;
        }
        if matches!(pad.shape, crate::board::PadShape::Polygon(_)) && pad.net != Some(zone.net) {
            let Some(distance) = context.net_clearance_nm.get(&zone.net).copied() else {
                return Some("foreign polygon pad clearance unavailable");
            };
            match crate::board::occupied_copper::pad_polygon_within(
                pad,
                &zone.polygon,
                distance,
                crate::board::nominal_geometry::DistanceBoundary::Inclusive,
            ) {
                Ok(false) => continue,
                _ => return Some("zone requires a clearance cutout for a polygon copper pad"),
            }
        }
        let Some(bounds) = pad_bounds(pad) else {
            continue;
        };
        if !rect_intersects_polygon(&bounds, &zone.polygon) {
            continue;
        }
        match pad.net {
            Some(net) if net == zone.net => {}
            Some(_) => obstacles.push(bounds),
            None => {
                return Some(
                    "datum-eda fill-zones: unsupported because an unresolved pad intersects the zone",
                );
            }
        }
    }
    None
}

pub(super) fn collect_foreign_track_obstacles<'a>(
    context: &'a ZoneFillCopperContext,
    zone: &Zone,
    obstacles: &mut Vec<Rect>,
) -> Result<bool, &'a str> {
    let mut has_non_orthogonal_track = false;
    for track in &context.tracks {
        if track.layer != zone.layer || track.net == zone.net {
            continue;
        }
        let clearance = context
            .net_clearance_nm
            .get(&zone.net)
            .copied()
            .unwrap_or_default();
        if track.midpoint.is_some() {
            match crate::board::occupied_copper::track_polygon_within(
                track,
                &zone.polygon,
                clearance,
                crate::board::nominal_geometry::DistanceBoundary::Inclusive,
            ) {
                Ok(false) => continue,
                Ok(true) => return Err("Zone needs a clearance cutout for curved copper"),
                Err(_) => return Err("Cannot verify curved copper against zone"),
            }
        }
        let bounds = track_bounds(track);
        if !rect_intersects_polygon(&inflate_rect(bounds, clearance), &zone.polygon) {
            continue;
        }
        if track.width <= 0 {
            return Err(
                "datum-eda fill-zones: unsupported because a different-net track has nonpositive width",
            );
        }
        if track.from.x != track.to.x && track.from.y != track.to.y {
            has_non_orthogonal_track = true;
        }
        obstacles.push(bounds);
    }
    Ok(has_non_orthogonal_track)
}

pub(super) fn collect_foreign_via_obstacles(
    context: &ZoneFillCopperContext,
    zone: &Zone,
    obstacles: &mut Vec<Rect>,
) {
    for via in &context.vias {
        if via_applies_to_layer(via, zone.layer) && via.net != zone.net {
            let bounds = via_bounds(via);
            let clearance = context
                .net_clearance_nm
                .get(&zone.net)
                .copied()
                .unwrap_or_default();
            if rect_intersects_polygon(&inflate_rect(bounds, clearance), &zone.polygon) {
                obstacles.push(bounds);
            }
        }
    }
}

fn same_net_pad_contact(pad: &PlacedPad, zone: &Zone) -> Result<bool, String> {
    if pad.net != Some(zone.net) || !pad_applies_to_layer(pad, zone.layer) {
        return Ok(false);
    }
    if matches!(pad.shape, crate::board::PadShape::Polygon(_)) {
        return crate::board::occupied_copper::pad_polygon_within(
            pad,
            &zone.polygon,
            0,
            crate::board::nominal_geometry::DistanceBoundary::Inclusive,
        )
        .map_err(|e| {
            format!(
                "datum-eda fill-zones: cannot certify polygon pad {} contact with zone {}: {e:?}",
                pad.uuid, zone.uuid
            )
        });
    }
    Ok(pad_bounds(pad).is_some_and(|bounds| rect_intersects_polygon(&bounds, &zone.polygon)))
}

pub(super) fn unsupported_pad_connection(
    context: &ZoneFillCopperContext,
    zone: &Zone,
) -> Option<String> {
    use crate::pool::PadZoneConnection as Z;
    let mut first = None;
    for pad in &context.pads {
        let reason = match context.pad_zone_connections.get(&pad.uuid) {
            Some(Z::Thermal) => "thermal relief",
            Some(Z::Isolated) => "isolated cutout",
            _ => continue,
        };
        match same_net_pad_contact(pad, zone) {
            Err(reason) => return Some(reason),
            Ok(true) => {
                let candidate = (pad.uuid, reason);
                first = Some(first.map_or(candidate, |old| std::cmp::min(old, candidate)));
            }
            Ok(false) => {}
        }
    }
    first.map(|(id, reason)| {
        format!("datum-eda fill-zones: unsupported {reason} for same-net pad {id}")
    })
}

pub(super) fn inherited_thermal_anchor(
    context: &ZoneFillCopperContext,
    zone: &Zone,
) -> Result<Option<(uuid::Uuid, &'static str)>, String> {
    let mut first = None;
    for pad in &context.pads {
        if !context.pad_zone_connections.contains_key(&pad.uuid) && same_net_pad_contact(pad, zone)?
        {
            let candidate = (pad.uuid, "pad");
            first = Some(first.map_or(candidate, |old| std::cmp::min(old, candidate)));
        }
    }
    let vias = context
        .vias
        .iter()
        .filter(|v| {
            v.net == zone.net
                && via_applies_to_layer(v, zone.layer)
                && rect_intersects_polygon(&via_bounds(v), &zone.polygon)
        })
        .map(|v| (v.uuid, "via"));
    Ok(first.into_iter().chain(vias).min())
}

pub(super) fn pad_applies_to_layer(pad: &PlacedPad, layer: LayerId) -> bool {
    if pad.copper_layers.is_empty() {
        pad.layer == layer
    } else {
        pad.copper_layers.contains(&layer)
    }
}

pub(super) fn via_applies_to_layer(via: &Via, layer: LayerId) -> bool {
    layer >= via.from_layer.min(via.to_layer) && layer <= via.from_layer.max(via.to_layer)
}

fn pad_bounds(pad: &PlacedPad) -> Option<Rect> {
    let half_width = match pad.shape {
        crate::board::PadShape::Polygon(ref land) => {
            return land
                .oriented_boundary(pad.position, pad.rotation, false)
                .ok()?
                .bounding_box();
        }
        crate::board::PadShape::Circle => pad.diameter / 2,
        crate::board::PadShape::Rect
        | crate::board::PadShape::Oval
        | crate::board::PadShape::ChamferedRoundRect(_)
        | crate::board::PadShape::RoundRect
        | crate::board::PadShape::SourceRoundRect(_) => pad.width / 2,
    };
    let half_height = match pad.shape {
        crate::board::PadShape::Polygon(ref land) => {
            return land
                .oriented_boundary(pad.position, pad.rotation, false)
                .ok()?
                .bounding_box();
        }
        crate::board::PadShape::Circle => pad.diameter / 2,
        crate::board::PadShape::Rect
        | crate::board::PadShape::Oval
        | crate::board::PadShape::ChamferedRoundRect(_)
        | crate::board::PadShape::RoundRect
        | crate::board::PadShape::SourceRoundRect(_) => pad.height / 2,
    };
    if half_width <= 0 || half_height <= 0 {
        return None;
    }
    Some(Rect::new(
        Point::new(pad.position.x - half_width, pad.position.y - half_height),
        Point::new(pad.position.x + half_width, pad.position.y + half_height),
    ))
}

fn track_bounds(track: &Track) -> Rect {
    let half = (track.width / 2).max(0);
    Rect::new(
        Point::new(
            track.from.x.min(track.to.x) - half,
            track.from.y.min(track.to.y) - half,
        ),
        Point::new(
            track.from.x.max(track.to.x) + half,
            track.from.y.max(track.to.y) + half,
        ),
    )
}

fn via_bounds(via: &Via) -> Rect {
    let half = (via.diameter / 2).max(0);
    Rect::new(
        Point::new(via.position.x - half, via.position.y - half),
        Point::new(via.position.x + half, via.position.y + half),
    )
}

pub(super) fn rectangular_cutout_islands(
    zone: &Zone,
    obstacle: Rect,
    clearance_nm: i64,
) -> Option<(Vec<Polygon>, bool)> {
    let zone_bounds = rectangular_polygon_bounds(&zone.polygon)?;
    let inflated = inflate_rect(obstacle, clearance_nm);
    let clipped = clip_rect_to_bounds(inflated, zone_bounds)?;
    let clipped_obstacle = clipped != inflated;
    let mut islands = Vec::new();
    push_rect_island(
        &mut islands,
        Rect::new(
            zone_bounds.min,
            Point::new(clipped.min.x, zone_bounds.max.y),
        ),
    );
    push_rect_island(
        &mut islands,
        Rect::new(
            Point::new(clipped.max.x, zone_bounds.min.y),
            zone_bounds.max,
        ),
    );
    push_rect_island(
        &mut islands,
        Rect::new(
            Point::new(clipped.min.x, zone_bounds.min.y),
            Point::new(clipped.max.x, clipped.min.y),
        ),
    );
    push_rect_island(
        &mut islands,
        Rect::new(
            Point::new(clipped.min.x, clipped.max.y),
            Point::new(clipped.max.x, zone_bounds.max.y),
        ),
    );
    Some((islands, clipped_obstacle))
}

pub(super) fn rectangular_multi_cutout_islands(
    zone: &Zone,
    obstacles: &[Rect],
    clearance_nm: i64,
    keepout_count: usize,
) -> Option<(Vec<Polygon>, bool, bool)> {
    let zone_bounds = rectangular_polygon_bounds(&zone.polygon)?;
    let mut inflated_obstacles = Vec::new();
    let mut clipped_obstacles = false;
    for (i, obstacle) in obstacles.iter().enumerate() {
        let inflated = inflate_rect(*obstacle, if i < keepout_count { 0 } else { clearance_nm });
        let clipped = clip_rect_to_bounds(inflated, zone_bounds)?;
        clipped_obstacles |= clipped != inflated;
        inflated_obstacles.push(clipped);
    }
    // Keepout boundaries have no net clearance. Retain each exact rectangle
    // so the cell decomposition preserves the concave corners of their union.
    let foreign = inflated_obstacles.split_off(keepout_count);
    let original_count = foreign.len();
    let foreign = merge_overlapping_or_touching_rects(foreign);
    let merged_obstacles = foreign.len() != original_count;
    inflated_obstacles.extend(foreign);

    let mut x_edges = vec![zone_bounds.min.x, zone_bounds.max.x];
    let mut y_edges = vec![zone_bounds.min.y, zone_bounds.max.y];
    for obstacle in &inflated_obstacles {
        x_edges.push(obstacle.min.x);
        x_edges.push(obstacle.max.x);
        y_edges.push(obstacle.min.y);
        y_edges.push(obstacle.max.y);
    }
    x_edges.sort_unstable();
    x_edges.dedup();
    y_edges.sort_unstable();
    y_edges.dedup();

    let mut islands = Vec::new();
    for x_pair in x_edges.windows(2) {
        for y_pair in y_edges.windows(2) {
            let cell = Rect::new(
                Point::new(x_pair[0], y_pair[0]),
                Point::new(x_pair[1], y_pair[1]),
            );
            if rect_is_covered_by_any(&cell, &inflated_obstacles) {
                continue;
            }
            push_rect_island(&mut islands, cell);
        }
    }
    Some((islands, merged_obstacles, clipped_obstacles))
}

fn merge_overlapping_or_touching_rects(mut rects: Vec<Rect>) -> Vec<Rect> {
    let mut changed = true;
    while changed {
        changed = false;
        'outer: for index in 0..rects.len() {
            for other_index in (index + 1)..rects.len() {
                if rects[index].intersects(&rects[other_index]) {
                    let merged = rect_union(rects[index], rects[other_index]);
                    rects[index] = merged;
                    rects.remove(other_index);
                    changed = true;
                    break 'outer;
                }
            }
        }
    }
    rects
}

fn rect_union(a: Rect, b: Rect) -> Rect {
    Rect::new(
        Point::new(a.min.x.min(b.min.x), a.min.y.min(b.min.y)),
        Point::new(a.max.x.max(b.max.x), a.max.y.max(b.max.y)),
    )
}

fn rect_is_covered_by_any(cell: &Rect, obstacles: &[Rect]) -> bool {
    obstacles.iter().any(|obstacle| {
        cell.min.x >= obstacle.min.x
            && cell.max.x <= obstacle.max.x
            && cell.min.y >= obstacle.min.y
            && cell.max.y <= obstacle.max.y
    })
}

fn rectangular_polygon_bounds(polygon: &Polygon) -> Option<Rect> {
    if !polygon.closed || polygon.vertices.len() != 4 {
        return None;
    }
    let bounds = polygon.bounding_box()?;
    let corners = [
        bounds.min,
        Point::new(bounds.max.x, bounds.min.y),
        bounds.max,
        Point::new(bounds.min.x, bounds.max.y),
    ];
    corners
        .iter()
        .all(|corner| polygon.vertices.contains(corner))
        .then_some(bounds)
}

fn inflate_rect(rect: Rect, amount: i64) -> Rect {
    Rect::new(
        Point::new(
            rect.min.x.saturating_sub(amount),
            rect.min.y.saturating_sub(amount),
        ),
        Point::new(
            rect.max.x.saturating_add(amount),
            rect.max.y.saturating_add(amount),
        ),
    )
}

fn clip_rect_to_bounds(rect: Rect, bounds: Rect) -> Option<Rect> {
    let clipped = Rect::new(
        Point::new(rect.min.x.max(bounds.min.x), rect.min.y.max(bounds.min.y)),
        Point::new(rect.max.x.min(bounds.max.x), rect.max.y.min(bounds.max.y)),
    );
    (clipped.min.x < clipped.max.x && clipped.min.y < clipped.max.y).then_some(clipped)
}

fn push_rect_island(islands: &mut Vec<Polygon>, rect: Rect) {
    if rect.min.x >= rect.max.x || rect.min.y >= rect.max.y {
        return;
    }
    islands.push(Polygon {
        vertices: vec![
            rect.min,
            Point::new(rect.max.x, rect.min.y),
            rect.max,
            Point::new(rect.min.x, rect.max.y),
        ],
        closed: true,
    });
}

fn rect_intersects_polygon(rect: &Rect, polygon: &Polygon) -> bool {
    polygon
        .bounding_box()
        .is_some_and(|bounds| rect.intersects(&bounds))
}

fn polygons_may_intersect(a: &Polygon, b: &Polygon) -> bool {
    match (a.bounding_box(), b.bounding_box()) {
        (Some(a_bounds), Some(b_bounds)) => a_bounds.intersects(&b_bounds),
        _ => false,
    }
}

pub(super) fn polygon_self_intersects(polygon: &Polygon) -> bool {
    let edge_count = polygon.vertices.len();
    if edge_count < 4 {
        return false;
    }
    for edge_a in 0..edge_count {
        let a0 = polygon.vertices[edge_a];
        let a1 = polygon.vertices[(edge_a + 1) % edge_count];
        for edge_b in (edge_a + 1)..edge_count {
            if edges_are_adjacent(edge_a, edge_b, edge_count) {
                continue;
            }
            let b0 = polygon.vertices[edge_b];
            let b1 = polygon.vertices[(edge_b + 1) % edge_count];
            if segments_intersect(a0, a1, b0, b1) {
                return true;
            }
        }
    }
    false
}

fn edges_are_adjacent(a: usize, b: usize, edge_count: usize) -> bool {
    a == b || a + 1 == b || (a == 0 && b + 1 == edge_count)
}

fn segments_intersect(a0: Point, a1: Point, b0: Point, b1: Point) -> bool {
    let o1 = orientation(a0, a1, b0);
    let o2 = orientation(a0, a1, b1);
    let o3 = orientation(b0, b1, a0);
    let o4 = orientation(b0, b1, a1);

    if o1 != o2 && o3 != o4 {
        return true;
    }

    (o1 == 0 && point_on_segment(b0, a0, a1))
        || (o2 == 0 && point_on_segment(b1, a0, a1))
        || (o3 == 0 && point_on_segment(a0, b0, b1))
        || (o4 == 0 && point_on_segment(a1, b0, b1))
}

fn point_on_segment(point: Point, from: Point, to: Point) -> bool {
    point.x >= from.x.min(to.x)
        && point.x <= from.x.max(to.x)
        && point.y >= from.y.min(to.y)
        && point.y <= from.y.max(to.y)
}

fn orientation(a: Point, b: Point, c: Point) -> i32 {
    // Each difference spans at most u64::MAX. Compare signed products by
    // magnitude so even opposite i64 extremes need no 129-bit subtraction.
    let product = |u: i128, v: i128| (u.signum() * v.signum(), u.unsigned_abs() * v.unsigned_abs());
    let x = |p: Point| i128::from(p.x);
    let y = |p: Point| i128::from(p.y);
    let left = product(y(b) - y(a), x(c) - x(b));
    let right = product(x(b) - x(a), y(c) - y(b));
    let order = left.0.cmp(&right.0).then_with(|| {
        if left.0 < 0 {
            right.1.cmp(&left.1)
        } else {
            left.1.cmp(&right.1)
        }
    });
    match order {
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
        std::cmp::Ordering::Less => 2,
    }
}
