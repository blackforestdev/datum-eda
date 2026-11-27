use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::board::{Keepout, PlacedPad, Track, Via, Zone};
use crate::error::EngineError;
use crate::ir::geometry::Polygon;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::generated_evidence::{persist_generated_evidence, validate_filename_uuid};
use super::zone_fill_geometry::{
    collect_foreign_pad_obstacles, collect_foreign_track_obstacles, collect_foreign_via_obstacles,
    collect_keepout_obstacles, inherited_thermal_anchor, polygon_has_area, polygon_self_intersects,
    rectangular_cutout_islands, rectangular_multi_cutout_islands,
};
use super::{
    DesignModel, DomainObject, ModelRevision, ObjectId, ObjectRevision, ResolveDiagnostic,
    SourceShardKind, SourceShardRef, materialized_shard_value, read_json_value,
    source_shard_ref_builders::source_shard_ref_for_bytes,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ZoneFillState {
    Filled,
    Unfilled,
    Stale,
    Unsupported,
}

pub const ZONE_FILL_SCHEMA_VERSION: u64 = 2;

fn default_zone_fill_schema_version() -> u64 {
    1
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ZoneFill {
    #[serde(default = "default_zone_fill_schema_version")]
    pub schema_version: u64,
    pub zone_id: ObjectId,
    pub state: ZoneFillState,
    pub source_zone_revision: ObjectRevision,
    pub model_revision: ModelRevision,
    pub islands: Vec<Polygon>,
    pub provenance: Option<String>,
}

impl DesignModel {
    /// One generated-fill owner supplies the current copper basis to immutable
    /// membership, succession and nominal checking consumers.
    pub fn current_zone_fill(&self, id: Uuid) -> Option<&ZoneFill> {
        self.zone_fills.get(&id).filter(|fill| {
            fill.zone_id == id
                && fill.state == ZoneFillState::Filled
                && fill.model_revision == self.model_revision
                && self
                    .objects
                    .get(&id)
                    .is_some_and(|object| object.object_revision == fill.source_zone_revision)
        })
    }
}

#[derive(Debug, Clone, Default)]
pub struct ZoneFillCopperContext {
    pub pads: Vec<PlacedPad>,
    pub pad_zone_connections: BTreeMap<Uuid, crate::pool::PadZoneConnection>,
    pub tracks: Vec<Track>,
    pub vias: Vec<Via>,
    pub keepouts: Vec<Keepout>,
    pub mark_regions: Vec<(i32, Polygon)>,
    pub footprint_polygon_keepouts: Vec<Keepout>,
    pub net_clearance_nm: BTreeMap<Uuid, i64>,
}

impl ZoneFillCopperContext {
    pub fn add_footprint_pour_keepouts(&mut self, keepouts: Vec<Keepout>) {
        for area in keepouts {
            if is_axis_aligned_rectangle(&area.polygon) {
                self.keepouts.push(area);
            } else {
                self.footprint_polygon_keepouts.push(area);
            }
        }
    }

    /// Bound the fully placed copper, preserving its actual occupied layers.
    pub fn push_qualified_pad(&mut self, mut pad: PlacedPad) -> Result<(), String> {
        use crate::board::{PadShape, occupied_copper};
        occupied_copper::validate_pad(&pad)
            .map_err(|e| format!("Pad {} geometry unavailable: {e:?}", pad.uuid))?;
        if matches!(pad.shape, PadShape::Polygon(_)) {
            self.pads.push(pad);
            return Ok(());
        }
        if pad.shape != PadShape::Circle {
            if pad.rotation.rem_euclid(90) != 0 {
                return Err(format!("Pad {} needs rotated obstacle support", pad.uuid));
            }
            if pad.rotation.rem_euclid(180) != 0 {
                std::mem::swap(&mut pad.width, &mut pad.height);
            }
            pad.rotation = 0;
        }
        if (pad.shape == PadShape::Circle && pad.diameter % 2 != 0)
            || (pad.shape != PadShape::Circle && (pad.width % 2 != 0 || pad.height % 2 != 0))
        {
            return Err(format!(
                "Pad {} requires half-nanometre cutout bounds",
                pad.uuid
            ));
        }
        self.pads.push(pad);
        Ok(())
    }
}

pub fn compute_bounded_zone_fill(
    zone: &Zone,
    context: &ZoneFillCopperContext,
) -> (ZoneFillState, Vec<Polygon>, String) {
    match super::zone_fill_source_keepout::fill(zone, context) {
        Err(reason) => return unsupported(reason),
        Ok(Some(islands)) => {
            return (
                ZoneFillState::Filled,
                islands,
                "datum-eda fill-zones: exact interior source polygon pour cutout".into(),
            );
        }
        Ok(None) => {}
    }
    // The bounded cutout producer has no certified arc obstacle construction.
    // Refuse by authored source instead of passing a curve through chord bounds.
    if let Some(track) = context
        .tracks
        .iter()
        .filter(|track| {
            track.layer == zone.layer && track.net != zone.net && track.midpoint.is_some()
        })
        .min_by_key(|track| track.uuid)
    {
        return unsupported(&format!(
            "datum-eda fill-zones: unsupported nominal arc obstacle {}; no chord fallback",
            track.uuid
        ));
    }
    if let Some(reason) = super::zone_fill_geometry::unsupported_pad_connection(context, zone) {
        return unsupported(&reason);
    }
    let thermal_requested =
        zone.thermal_relief || zone.thermal_gap != 0 || zone.thermal_spoke_width != 0;
    let inherited = if thermal_requested {
        match inherited_thermal_anchor(context, zone) {
            Ok(anchor) => anchor,
            Err(reason) => return unsupported(&reason),
        }
    } else {
        None
    };
    if let Some((id, kind)) = inherited {
        let reason = "datum-eda fill-zones: unsupported because thermal relief generation for same-net pad/via anchors is not implemented";
        if context.pad_zone_connections.is_empty() {
            return unsupported(reason);
        }
        return unsupported(&format!("{reason}; {kind} {id} inherits the zone setting"));
    }
    if !polygon_has_area(&zone.polygon) {
        return unsupported(
            "datum-eda fill-zones: unsupported because zone polygon is open or degenerate",
        );
    }
    if !is_axis_aligned_rectangle(&zone.polygon) {
        return unsupported(
            "datum-eda fill-zones: unsupported because bounded rectangular fill only supports axis-aligned rectangular zone polygons",
        );
    }
    let mut foreign_obstacles = Vec::new();
    let keepout_obstacle_count = collect_keepout_obstacles(context, zone, &mut foreign_obstacles);
    for (_, region) in context
        .mark_regions
        .iter()
        .filter(|(layer, _)| *layer == zone.layer)
    {
        let Some(clearance) = context.net_clearance_nm.get(&zone.net).copied() else {
            return unsupported("Copper mark clearance unavailable");
        };
        match crate::board::occupied_copper::polygons_within(
            region,
            &zone.polygon,
            clearance,
            crate::board::nominal_geometry::DistanceBoundary::Inclusive,
        ) {
            Ok(false) => continue,
            Ok(true) if is_axis_aligned_rectangle(region) => {
                foreign_obstacles.push(region.bounding_box().unwrap())
            }
            Ok(true) => {
                return unsupported("Zone requires a clearance cutout for a polygon copper mark");
            }
            Err(_) => return unsupported("Copper mark intersection unavailable"),
        }
    }
    if let Some(reason) = collect_foreign_pad_obstacles(context, zone, &mut foreign_obstacles) {
        return unsupported(reason);
    }
    let has_non_orthogonal_track =
        match collect_foreign_track_obstacles(context, zone, &mut foreign_obstacles) {
            Ok(has_non_orthogonal_track) => has_non_orthogonal_track,
            Err(reason) => return unsupported(reason),
        };
    collect_foreign_via_obstacles(context, zone, &mut foreign_obstacles);
    if let Some(obstacle) = foreign_obstacles.first() {
        let has_foreign_copper_obstacles = foreign_obstacles.len() > keepout_obstacle_count;
        let clearance_nm = if has_foreign_copper_obstacles {
            let Some(clearance_nm) = context.net_clearance_nm.get(&zone.net).copied() else {
                return unsupported(
                    "datum-eda fill-zones: unsupported because zone net clearance is unavailable",
                );
            };
            if clearance_nm <= 0 {
                return unsupported(
                    "datum-eda fill-zones: unsupported because zone net clearance is not positive",
                );
            }
            clearance_nm
        } else {
            0
        };
        if foreign_obstacles.len() > 1 {
            let Some((islands, merged_obstacles, clipped_obstacles)) =
                rectangular_multi_cutout_islands(
                    zone,
                    &foreign_obstacles,
                    clearance_nm,
                    keepout_obstacle_count,
                )
            else {
                return unsupported(
                    "datum-eda fill-zones: unsupported because obstacle cutouts cover the bounded rectangular solver envelope",
                );
            };
            let provenance = if keepout_obstacle_count > 0 {
                "datum-eda fill-zones: bounded rectangular obstacle cutout fill v6; keepout bounds removed from copper before fill"
            } else if has_non_orthogonal_track {
                "datum-eda fill-zones: bounded rectangular obstacle cutout fill v7; non-orthogonal foreign track bounds conservatively removed before fill"
            } else if clipped_obstacles {
                "datum-eda fill-zones: bounded rectangular obstacle cutout fill v5; edge-crossing foreign pad/via/orthogonal-track clearances clipped to zone bounds before fill"
            } else if merged_obstacles {
                "datum-eda fill-zones: bounded rectangular obstacle cutout fill v4; overlapping foreign pad/via/orthogonal-track clearances conservatively unioned before fill"
            } else {
                "datum-eda fill-zones: bounded rectangular obstacle cutout fill v3; multiple non-overlapping foreign pads/vias/orthogonal tracks inflated by netclass clearance"
            };
            return (
                ZoneFillState::Filled,
                islands,
                zone_fill_provenance(provenance, thermal_requested, context),
            );
        }
        let Some((islands, clipped_obstacle)) =
            rectangular_cutout_islands(zone, *obstacle, clearance_nm)
        else {
            return unsupported(
                "datum-eda fill-zones: unsupported because obstacle cutout covers the bounded rectangular solver envelope",
            );
        };
        let provenance = if keepout_obstacle_count > 0 {
            "datum-eda fill-zones: bounded rectangular obstacle cutout fill v6; keepout bounds removed from copper before fill"
        } else if has_non_orthogonal_track {
            "datum-eda fill-zones: bounded rectangular obstacle cutout fill v7; non-orthogonal foreign track bounds conservatively removed before fill"
        } else if clipped_obstacle {
            "datum-eda fill-zones: bounded rectangular obstacle cutout fill v5; edge-crossing foreign pad/via/orthogonal-track clearances clipped to zone bounds before fill"
        } else {
            "datum-eda fill-zones: bounded rectangular obstacle cutout fill v2; one foreign pad/via/orthogonal track inflated by netclass clearance"
        };
        return (
            ZoneFillState::Filled,
            islands,
            zone_fill_provenance(provenance, thermal_requested, context),
        );
    }
    (
        ZoneFillState::Filled,
        vec![zone.polygon.clone()],
        zone_fill_provenance(
            "datum-eda fill-zones: bounded same-net polygon island fill v1; no clearance subtraction required",
            thermal_requested,
            context,
        ),
    )
}

pub(super) fn is_axis_aligned_rectangle(polygon: &Polygon) -> bool {
    if !polygon.closed {
        return false;
    }
    let Some(bounds) = polygon.bounding_box() else {
        return false;
    };
    if bounds.min.x == bounds.max.x || bounds.min.y == bounds.max.y {
        return false;
    }
    let expected = [
        (bounds.min.x, bounds.min.y),
        (bounds.min.x, bounds.max.y),
        (bounds.max.x, bounds.min.y),
        (bounds.max.x, bounds.max.y),
    ];
    let mut unique = Vec::new();
    for point in &polygon.vertices {
        let corner = (point.x, point.y);
        if !expected.contains(&corner) {
            return false;
        }
        if !unique.contains(&corner) {
            unique.push(corner);
        }
    }
    unique.len() == 4
}

fn unsupported(reason: &str) -> (ZoneFillState, Vec<Polygon>, String) {
    (ZoneFillState::Unsupported, Vec::new(), reason.to_string())
}

fn zone_fill_provenance(
    base: &str,
    thermal_passthrough: bool,
    context: &ZoneFillCopperContext,
) -> String {
    if thermal_passthrough && !context.pad_zone_connections.is_empty() {
        format!(
            "{base}; no intersecting same-net anchor requires thermal spokes after applying pad overrides"
        )
    } else if thermal_passthrough {
        format!(
            "{base}; thermal relief requested but no same-net pad/via anchors intersected the bounded fill"
        )
    } else {
        base.to_string()
    }
}

#[allow(dead_code)]
pub(super) fn persist_zone_fill(
    project_root: &Path,
    fill: &ZoneFill,
) -> Result<PathBuf, crate::error::EngineError> {
    persist_generated_evidence(project_root, ".datum/zone_fills", &fill.zone_id, fill)
}

pub(super) fn validated_zone_fill_payload(
    expected_zone_id: Uuid,
    value: &serde_json::Value,
) -> Result<ZoneFill, EngineError> {
    let fill = serde_json::from_value::<ZoneFill>(value.clone())?;
    if fill.zone_id != expected_zone_id {
        return Err(EngineError::Validation(format!(
            "zone fill payload id {} does not match operation zone_id {}",
            fill.zone_id, expected_zone_id
        )));
    }
    validate_zone_fill(&fill).map_err(EngineError::Validation)?;
    Ok(fill)
}

pub fn zone_fill_copper_projection_zones(
    authored_zones: &[Zone],
    zone_fills: &BTreeMap<Uuid, ZoneFill>,
) -> (Vec<Zone>, Vec<String>) {
    let mut rendered_zones = Vec::new();
    let mut blocked_zone_ids = Vec::new();
    for zone in authored_zones {
        let Some(fill) = zone_fills.get(&zone.uuid) else {
            blocked_zone_ids.push(zone.uuid.to_string());
            continue;
        };
        if fill.state != ZoneFillState::Filled {
            blocked_zone_ids.push(zone.uuid.to_string());
            continue;
        }
        for (index, island) in fill.islands.iter().enumerate() {
            let mut rendered = zone.clone();
            rendered.uuid = Uuid::new_v5(
                &zone.uuid,
                format!("datum-eda:zone-fill-island:{index}").as_bytes(),
            );
            rendered.polygon = island.clone();
            rendered_zones.push(rendered);
        }
    }
    rendered_zones.sort_by(|a, b| {
        a.priority
            .cmp(&b.priority)
            .then_with(|| a.polygon.vertices.len().cmp(&b.polygon.vertices.len()))
            .then_with(|| a.uuid.cmp(&b.uuid))
    });
    blocked_zone_ids.sort();
    (rendered_zones, blocked_zone_ids)
}

#[derive(Debug, Deserialize)]
struct BoardZoneRoot {
    #[serde(default)]
    zones: BTreeMap<Uuid, Zone>,
}

pub(super) fn derive_model_zone_fills(
    model: &DesignModel,
    persisted_fills: BTreeMap<Uuid, ZoneFill>,
) -> Result<BTreeMap<Uuid, ZoneFill>, EngineError> {
    let Some(board_shard) = model
        .source_shards
        .iter()
        .find(|shard| shard.kind == SourceShardKind::BoardRoot)
    else {
        return Ok(BTreeMap::new());
    };
    let value = materialized_shard_value(model, board_shard)?;
    let board: BoardZoneRoot = serde_json::from_value(value)?;
    Ok(derive_zone_fills(
        &board.zones,
        &model.objects,
        &model.model_revision,
        persisted_fills,
    ))
}

fn derive_zone_fills(
    zones: &BTreeMap<Uuid, Zone>,
    objects: &BTreeMap<ObjectId, DomainObject>,
    model_revision: &ModelRevision,
    persisted_fills: BTreeMap<Uuid, ZoneFill>,
) -> BTreeMap<Uuid, ZoneFill> {
    let mut fills = BTreeMap::new();
    for zone_id in zones.keys() {
        let source_zone_revision = objects
            .get(zone_id)
            .map(|object| object.object_revision)
            .unwrap_or(ObjectRevision(0));
        if let Some(mut fill) = persisted_fills.get(zone_id).cloned() {
            if fill.model_revision != *model_revision
                || fill.source_zone_revision != source_zone_revision
            {
                fill.state = ZoneFillState::Stale;
            }
            fills.insert(*zone_id, fill);
            continue;
        }
        fills.insert(
            *zone_id,
            ZoneFill {
                schema_version: ZONE_FILL_SCHEMA_VERSION,
                zone_id: *zone_id,
                state: ZoneFillState::Unfilled,
                source_zone_revision,
                model_revision: model_revision.clone(),
                islands: Vec::new(),
                provenance: None,
            },
        );
    }
    fills
}

pub(super) fn read_zone_fill_shards(
    project_root: &Path,
) -> (
    Vec<SourceShardRef>,
    BTreeMap<Uuid, ZoneFill>,
    Vec<ResolveDiagnostic>,
) {
    let fill_dir = project_root.join(".datum/zone_fills");
    let mut shards = Vec::new();
    let mut fills = BTreeMap::new();
    let mut diagnostics = Vec::new();
    let Ok(entries) = std::fs::read_dir(&fill_dir) else {
        return (shards, fills, diagnostics);
    };
    let mut paths = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|value| value.to_str()) == Some("json"))
        .collect::<Vec<_>>();
    paths.sort();

    for path in paths {
        let Some(filename) = path.file_name().and_then(|value| value.to_str()) else {
            continue;
        };
        let relative_path = format!(".datum/zone_fills/{filename}");
        let path = project_root.join(&relative_path);
        match read_zone_fill_shard(path, relative_path) {
            Ok((shard, fill)) => {
                fills.insert(fill.zone_id, fill);
                shards.push(shard);
            }
            Err(error) => diagnostics.push(error),
        }
    }

    (shards, fills, diagnostics)
}

fn read_zone_fill_shard(
    path: PathBuf,
    relative_path: String,
) -> Result<(SourceShardRef, ZoneFill), ResolveDiagnostic> {
    let bytes = std::fs::read(&path).map_err(|error| ResolveDiagnostic {
        code: "missing_zone_fill".to_string(),
        message: error.to_string(),
        path: Some(path.clone()),
    })?;
    let value = read_json_value(&path).map_err(|error| ResolveDiagnostic {
        code: "invalid_zone_fill".to_string(),
        message: error.to_string(),
        path: Some(path.clone()),
    })?;
    let schema_version = value
        .get("schema_version")
        .and_then(serde_json::Value::as_u64);
    let shard = source_shard_ref_for_bytes(
        SourceShardKind::ZoneFill,
        path,
        relative_path,
        schema_version,
        &bytes,
        "invalid_zone_fill",
    )?;
    let fill = serde_json::from_value::<ZoneFill>(value).map_err(|error| ResolveDiagnostic {
        code: "invalid_zone_fill".to_string(),
        message: error.to_string(),
        path: Some(shard.path.clone()),
    })?;
    validate_filename_uuid(&shard.path, fill.zone_id, "invalid_zone_fill")?;
    validate_zone_fill(&fill).map_err(|message| ResolveDiagnostic {
        code: "invalid_zone_fill".to_string(),
        message,
        path: Some(shard.path.clone()),
    })?;
    Ok((shard, fill))
}

fn validate_zone_fill(fill: &ZoneFill) -> Result<(), String> {
    if !(1..=ZONE_FILL_SCHEMA_VERSION).contains(&fill.schema_version) {
        return Err(format!(
            "unsupported zone fill schema_version {}; supported {}",
            fill.schema_version, ZONE_FILL_SCHEMA_VERSION
        ));
    }
    match fill.state {
        ZoneFillState::Filled => {
            if fill.schema_version == 1 && fill.islands.is_empty() {
                return Err("legacy filled zone fill must contain at least one island".to_string());
            }
            if fill.provenance.as_deref().unwrap_or("").trim().is_empty() {
                return Err("filled zone fill must record provenance".to_string());
            }
            for (index, island) in fill.islands.iter().enumerate() {
                validate_filled_island(island, index)?;
            }
        }
        ZoneFillState::Unfilled | ZoneFillState::Unsupported => {
            if !fill.islands.is_empty() {
                return Err(format!(
                    "{:?} zone fill must not contain renderable islands",
                    fill.state
                ));
            }
        }
        ZoneFillState::Stale => {}
    }
    Ok(())
}

fn validate_filled_island(island: &Polygon, index: usize) -> Result<(), String> {
    if !island.closed {
        return Err(format!("filled zone island {index} must be closed"));
    }
    if island.vertices.len() < 3 {
        return Err(format!(
            "filled zone island {index} must have at least three vertices"
        ));
    }
    let Some(bounds) = island.bounding_box() else {
        return Err(format!("filled zone island {index} must have bounds"));
    };
    if bounds.min.x == bounds.max.x || bounds.min.y == bounds.max.y {
        return Err(format!(
            "filled zone island {index} must have non-zero area bounds"
        ));
    }
    let mut unique = Vec::new();
    for point in &island.vertices {
        if !unique.contains(point) {
            unique.push(*point);
        }
    }
    if unique.len() < 3 {
        return Err(format!(
            "filled zone island {index} must have at least three distinct vertices"
        ));
    }
    if polygon_self_intersects(island) {
        return Err(format!(
            "filled zone island {index} must not self-intersect"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod bounded_fill_tests {
    use super::*;
    use crate::ir::geometry::Point;
    #[test]
    fn pour_keepouts_preserve_concave_union_alongside_foreign_copper_clearance() {
        use crate::ir::geometry::Rect;
        let rect = |x, y, u, v| Rect::new(Point::new(x, y), Point::new(u, v));
        let zone = Zone {
            uuid: Uuid::from_u128(1),
            net: Uuid::from_u128(2),
            polygon: Polygon::new(vec![
                Point::new(0, 0),
                Point::new(100, 0),
                Point::new(100, 100),
                Point::new(0, 100),
            ]),
            layer: 7,
            priority: 0,
            thermal_relief: false,
            thermal_gap: 0,
            thermal_spoke_width: 0,
        };
        let (islands, _, _) = rectangular_multi_cutout_islands(
            &zone,
            &[
                rect(10, 10, 50, 20),
                rect(10, 20, 20, 50),
                rect(70, 70, 80, 80),
            ],
            5,
            2,
        )
        .unwrap();
        let filled: i64 = islands
            .iter()
            .map(|island| {
                let r = island.bounding_box().unwrap();
                (r.max.x - r.min.x) * (r.max.y - r.min.y)
            })
            .sum();
        assert_eq!(filled, 10_000 - 400 - 300 - 400);
    }
    #[test]
    fn solid_connection_applies_only_to_that_pad_and_never_overrides_another_anchor() {
        use crate::pool::PadZoneConnection as Z;
        let net = Uuid::from_u128(1);
        let mut zone = Zone {
            uuid: Uuid::from_u128(2),
            net,
            polygon: Polygon::new(vec![
                Point::new(0, 0),
                Point::new(100, 0),
                Point::new(100, 100),
                Point::new(0, 100),
            ]),
            layer: 1,
            priority: 0,
            thermal_relief: true,
            thermal_gap: 0,
            thermal_spoke_width: 0,
        };
        let pad: PlacedPad = serde_json::from_value(serde_json::json!({
            "uuid":Uuid::from_u128(5),"package":Uuid::from_u128(3),"net":net,"name":"1",
            "position":{"x":20,"y":20},"layer":1,"diameter":10
        }))
        .unwrap();
        let id = pad.uuid;
        let mut context = ZoneFillCopperContext {
            pads: vec![pad],
            ..Default::default()
        };
        assert_eq!(
            compute_bounded_zone_fill(&zone, &context).0,
            ZoneFillState::Unsupported
        );
        context.pad_zone_connections.insert(id, Z::Solid);
        assert_eq!(
            compute_bounded_zone_fill(&zone, &context).0,
            ZoneFillState::Filled
        );
        context.vias.push(Via {
            uuid: Uuid::from_u128(4),
            net,
            position: Point::new(50, 50),
            diameter: 10,
            drill: 4,
            from_layer: 1,
            to_layer: 31,
        });
        assert_eq!(
            compute_bounded_zone_fill(&zone, &context).0,
            ZoneFillState::Unsupported
        );
        context.vias.clear();
        zone.thermal_relief = false;
        for (style, reason) in [(Z::Thermal, "thermal"), (Z::Isolated, "isolated")] {
            context.pad_zone_connections.insert(id, style);
            let (state, islands, message) = compute_bounded_zone_fill(&zone, &context);
            assert_eq!(state, ZoneFillState::Unsupported);
            assert!(islands.is_empty() && message.contains(reason));
        }
    }
    #[test]
    fn polygon_notch_leaves_room_for_a_same_net_zone() {
        use crate::pool::{PadZoneConnection, PolygonLand};
        let net = Uuid::from_u128(1);
        let id = Uuid::from_u128(2);
        let outline = |points: &[(i64, i64)]| {
            Polygon::new(points.iter().map(|&(x, y)| Point::new(x, y)).collect())
        };
        let zone = Zone {
            uuid: Uuid::from_u128(3),
            net,
            polygon: outline(&[(4, 4), (8, 4), (8, 8), (4, 8)]),
            layer: 1,
            priority: 0,
            thermal_relief: true,
            thermal_gap: 0,
            thermal_spoke_width: 0,
        };
        let mut pad: PlacedPad = serde_json::from_value(serde_json::json!({
            "uuid":id, "package":Uuid::from_u128(4), "net":net, "name":"1",
            "position":{"x":0,"y":0}, "layer":1, "diameter":4
        }))
        .unwrap();
        pad.shape = crate::board::PadShape::Polygon(PolygonLand {
            boundary: outline(&[(-10, -10), (10, -10), (10, 2), (2, 2), (2, 10), (-10, 10)]),
            anchor_diameter_nm: Some(4),
            anchor: None,
            stroke_width_nm: None,
        });
        let mut context = ZoneFillCopperContext {
            pads: vec![pad],
            ..Default::default()
        };
        for style in [
            None,
            Some(PadZoneConnection::Thermal),
            Some(PadZoneConnection::Isolated),
        ] {
            if let Some(style) = style {
                context.pad_zone_connections.insert(id, style);
            }
            context.pads[0].position = Point::new(0, 0);
            assert_eq!(
                compute_bounded_zone_fill(&zone, &context).0,
                ZoneFillState::Filled
            );
            context.pads[0].position = Point::new(6, 6);
            let (state, _, reason) = compute_bounded_zone_fill(&zone, &context);
            assert_eq!(state, ZoneFillState::Unsupported);
            assert!(reason.contains(&id.to_string()), "{reason}");
        }
    }
    #[test]
    fn bounded_fill_discloses_authored_arc_instead_of_using_chord_bounds() {
        let net = Uuid::from_u128(1);
        let source = Uuid::from_u128(2);
        let zone = Zone {
            uuid: Uuid::from_u128(3),
            net,
            polygon: Polygon::new(vec![
                Point::new(0, 0),
                Point::new(100, 0),
                Point::new(100, 100),
                Point::new(0, 100),
            ]),
            layer: 1,
            priority: 0,
            thermal_relief: false,
            thermal_gap: 0,
            thermal_spoke_width: 0,
        };
        let track = Track {
            midpoint: Some(Point::new(50, 50)),
            ..Track::straight(
                source,
                Uuid::from_u128(4),
                Point::new(0, 0),
                Point::new(100, 0),
                1,
                1,
            )
        };
        let context = ZoneFillCopperContext {
            tracks: vec![track],
            ..Default::default()
        };
        let (state, copper, reason) = compute_bounded_zone_fill(&zone, &context);
        assert_eq!(state, ZoneFillState::Unsupported);
        assert!(copper.is_empty());
        assert!(reason.contains(&source.to_string()));
        assert!(reason.contains("no chord fallback"));
    }
}
