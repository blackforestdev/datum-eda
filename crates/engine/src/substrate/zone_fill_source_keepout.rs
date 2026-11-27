//! Exact copper around a single footprint pour restriction strictly inside a rectangle.
use crate::ir::geometry::{Point, Polygon, Rect};

/// Walk both sides from the leftmost to the rightmost vertex. In a simple
/// x-monotone polygon they share only their ends. Positive signed area
/// puts the forward walk on the smaller-y side in Cartesian coordinates.
pub(crate) fn monotone_sides(polygon: &Polygon) -> Option<[Vec<Point>; 2]> {
    crate::board::occupied_copper::validate_polygon(polygon).ok()?;
    let points = &polygon.vertices;
    let mut unique = std::collections::BTreeSet::new();
    if !points.iter().all(|p| unique.insert((p.x, p.y))) {
        return None;
    }
    let n = points.len();
    let key = |&i: &usize| (points[i].x, points[i].y);
    let left = (0..n).min_by_key(key)?;
    let right = (0..n).max_by_key(key)?;
    let mut sides = [Vec::new(), Vec::new()];
    let mut area = 0i128;
    for i in 0..n {
        let (a, b) = (points[i], points[(i + 1) % n]);
        area = area.checked_add(
            (i128::from(a.x) * i128::from(b.y)).checked_sub(i128::from(a.y) * i128::from(b.x))?,
        )?;
    }
    for (direction, side) in sides.iter_mut().enumerate() {
        let mut i = left;
        side.push(points[i]);
        while i != right {
            let next = if direction == 0 {
                (i + 1) % n
            } else {
                (i + n - 1) % n
            };
            if points[next].x < points[i].x {
                return None;
            }
            side.push(points[next]);
            i = next;
        }
    }
    if area < 0 {
        sides.swap(0, 1);
    }
    Some(sides)
}

pub(super) fn interior_cutout(zone: Rect, hole: &Polygon) -> Option<Vec<Polygon>> {
    let bounds = hole.bounding_box()?;
    if bounds.min.x <= zone.min.x
        || bounds.max.x >= zone.max.x
        || bounds.min.y <= zone.min.y
        || bounds.max.y >= zone.max.y
    {
        return None;
    }
    let mut sides = monotone_sides(hole)?;
    let mut islands = Vec::with_capacity(2);
    // Horizontal bridges lie strictly outside the hole, apart from their
    // endpoints. Each bridge is shared by the two closed copper islands.
    for (side, outer_y) in sides.iter_mut().zip([zone.min.y, zone.max.y]) {
        let left = side.first()?.y;
        let right = side.last()?.y;
        side.extend([
            Point::new(zone.max.x, right),
            Point::new(zone.max.x, outer_y),
            Point::new(zone.min.x, outer_y),
            Point::new(zone.min.x, left),
        ]);
        let island = Polygon::new(std::mem::take(side));
        crate::board::occupied_copper::validate_polygon(&island).ok()?;
        islands.push(island);
    }
    Some(islands)
}

pub(super) fn fill(
    zone: &crate::board::Zone,
    context: &super::ZoneFillCopperContext,
) -> Result<Option<Vec<Polygon>>, &'static str> {
    use super::zone_fill_geometry::{pad_applies_to_layer, via_applies_to_layer};
    use crate::board::{nominal_geometry::DistanceBoundary::Inclusive, occupied_copper as copper};
    let mut candidates = context
        .footprint_polygon_keepouts
        .iter()
        .filter(|area| area.layers.contains(&zone.layer));
    let Some(first) = candidates.next() else {
        return Ok(None);
    };
    let bounds = zone
        .polygon
        .bounding_box()
        .ok_or("zone boundary unavailable")?;
    let mut hole = None;
    for area in std::iter::once(first).chain(candidates) {
        let extent = area
            .polygon
            .bounding_box()
            .ok_or("source pour keepout boundary unavailable")?;
        if extent.intersects(&bounds) {
            if area.kind != "copper" || hole.replace(&area.polygon).is_some() {
                return Err("multiple or unsupported source polygon pour restrictions");
            }
        }
    }
    let Some(hole) = hole else { return Ok(None) };
    if !super::zone_fill::is_axis_aligned_rectangle(&zone.polygon)
        || copper::validate_polygon(&zone.polygon).is_err()
    {
        return Err("source polygon cutout requires a simple rectangular zone");
    }
    let intersects = |result: Result<bool, _>| match result {
        Ok(false) => Ok(()),
        Ok(true) => Err("source pour cutout interacts with another obstacle or its clearance"),
        Err(_) => Err("source pour cutout obstacle clearance could not be certified"),
    };
    for area in context
        .keepouts
        .iter()
        .filter(|a| a.layers.contains(&zone.layer))
    {
        intersects(copper::polygons_within(
            &zone.polygon,
            &area.polygon,
            0,
            Inclusive,
        ))?;
    }
    let clearance = || {
        context
            .net_clearance_nm
            .get(&zone.net)
            .copied()
            .filter(|n| *n > 0)
            .ok_or("foreign copper clearance unavailable")
    };
    for (_, region) in context
        .mark_regions
        .iter()
        .filter(|(layer, _)| *layer == zone.layer)
    {
        intersects(copper::polygons_within(
            &zone.polygon,
            region,
            clearance()?,
            Inclusive,
        ))?;
    }
    let thermal = zone.thermal_relief || zone.thermal_gap != 0 || zone.thermal_spoke_width != 0;
    for pad in context
        .pads
        .iter()
        .filter(|p| pad_applies_to_layer(p, zone.layer))
    {
        let distance = if pad.net != Some(zone.net) {
            clearance()?
        } else {
            match context.pad_zone_connections.get(&pad.uuid) {
                Some(crate::pool::PadZoneConnection::Solid) => continue,
                None if !thermal => continue,
                _ => 0,
            }
        };
        intersects(copper::pad_polygon_within(
            pad,
            &zone.polygon,
            distance,
            Inclusive,
        ))?;
    }
    for track in context
        .tracks
        .iter()
        .filter(|t| t.layer == zone.layer && t.net != zone.net)
    {
        intersects(copper::track_polygon_within(
            track,
            &zone.polygon,
            clearance()?,
            Inclusive,
        ))?;
    }
    for via in context
        .vias
        .iter()
        .filter(|v| via_applies_to_layer(v, zone.layer))
    {
        if via.net != zone.net || thermal {
            let distance = if via.net == zone.net { 0 } else { clearance()? };
            intersects(copper::via_polygon_within(
                via,
                &zone.polygon,
                distance,
                Inclusive,
            ))?;
        }
    }
    interior_cutout(bounds, hole)
        .map(Some)
        .ok_or("source pour keepout must be simple, x-monotone and strictly inside the zone")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wide_zone_cutout_survives_persisted_island_validation() {
        let zone = Rect::new(
            Point::new(-6_000_000_000_000_000_000, -50),
            Point::new(6_000_000_000_000_000_000, 50),
        );
        let hole = Polygon::new(vec![
            Point::new(-10, 0),
            Point::new(0, -10),
            Point::new(10, 0),
            Point::new(0, 10),
        ]);
        let islands = interior_cutout(zone, &hole).unwrap();
        for polygon in islands {
            assert!(!crate::substrate::zone_fill_geometry::polygon_self_intersects(&polygon));
        }
    }
}
