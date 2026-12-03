//! Typed board-scene geometry and display payloads shared by GUI consumers.

use crate::{BoardReviewSceneV1, PointNm, RectNm};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BoardGraphicPrimitive {
    pub object_id: String,
    /// Always `"board_graphic"` — coarse selection/filtering vocabulary.
    pub object_kind: String,
    /// Fine-grained shape class: `"line"`, `"arc"`, `"polyline"`, or `"polygon"`.
    pub primitive_kind: String,
    pub source_object_uuid: String,
    pub layer_id: String,
    pub path: Vec<PointNm>,
    #[serde(default)]
    pub holes: Vec<Vec<PointNm>>,
    #[serde(default)]
    pub width_nm: Option<i64>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UnroutedPrimitive {
    /// Physical pad identities in from/to order. Older payloads omit these.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub endpoint_pad_uuids: Option<[Uuid; 2]>,
    pub object_id: String,
    pub object_kind: String,
    pub source_object_uuid: String,
    pub net_uuid: String,
    pub from_component: String,
    pub from_pin: String,
    pub to_component: String,
    pub to_pin: String,
    pub path: Vec<PointNm>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NetDisplayEntry {
    pub net_uuid: String,
    pub net_name: String,
    pub airwire_color_rgb: [f32; 3],
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ComponentGraphicPrimitive {
    pub graphic_id: String,
    pub component_uuid: String,
    pub layer_id: Option<String>,
    pub primitive_kind: String,
    pub render_role: String,
    pub width_nm: Option<i64>,
    pub closed: bool,
    pub path: Vec<PointNm>,
    #[serde(default)]
    pub holes: Vec<Vec<PointNm>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ComponentTextPrimitive {
    pub text_id: String,
    pub component_uuid: String,
    pub layer_id: Option<String>,
    pub render_role: String,
    pub text: String,
    pub position: PointNm,
    pub rotation_degrees: f32,
    pub height_nm: i64,
    #[serde(default)]
    pub face_name: Option<String>,
    #[serde(default)]
    pub stroke_width_nm: Option<i64>,
    #[serde(default)]
    pub cached_polygons: Vec<Vec<PointNm>>,
}

/// Native footprints turn clockwise in board space; stroke text uses Y-up bearings.
pub(super) fn native_text_angle(local_angle: i32, footprint_angle: i32) -> f32 {
    (local_angle.rem_euclid(360) - footprint_angle.rem_euclid(360)).rem_euclid(360) as f32
}

impl ComponentTextPrimitive {
    /// Attach the evidence produced by the active engine projection. The row
    /// index belongs to this import pass only; editing/rebinding uses the
    /// resolved package and element identities.
    pub(crate) fn bind_native_reference(&mut self, board: &serde_json::Value) {
        let map = match self.render_role.as_str() {
            "component_silkscreen" => "component_silkscreen_texts",
            "component_mechanical" => "component_mechanical_texts",
            _ => return,
        };
        let Some(index) = self
            .text_id
            .rsplit(':')
            .next()
            .and_then(|s| s.parse::<usize>().ok())
        else {
            return;
        };
        let Some(row) = board
            .get(map)
            .and_then(|rows| rows.get(&self.component_uuid))
            .and_then(|rows| rows.get(index))
        else {
            return;
        };
        let Some(element) = row
            .get("placed_reference_element")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<uuid::Uuid>().ok())
        else {
            return;
        };
        self.text_id = format!("placed-reference:{}:{element}", self.component_uuid);
    }

    /// Only the native placement projection emits this element qualification.
    pub fn pcb_reference_owner(&self) -> Option<(uuid::Uuid, uuid::Uuid)> {
        let (package, element) = self
            .text_id
            .strip_prefix("placed-reference:")?
            .split_once(':')?;
        (package == self.component_uuid).then_some((package.parse().ok()?, element.parse().ok()?))
    }
}

impl BoardReviewSceneV1 {
    /// Invert the placed graphic projection used by both silk strokes and text.
    pub fn pcb_reference_local_position(&self, key: &str, at: PointNm) -> Option<PointNm> {
        let (text, _, _) = self.pcb_reference_field(key)?;
        let component = self
            .components
            .iter()
            .find(|c| c.component_uuid == text.component_uuid)?;
        display_to_local(component.position, component.rotation_degrees, at)
    }

    pub fn pcb_reference_field(
        &self,
        key: &str,
    ) -> Option<(&ComponentTextPrimitive, uuid::Uuid, uuid::Uuid)> {
        let mut rows = self.component_texts.iter().filter(|t| t.text_id == key);
        let text = rows.next()?;
        let (package, element) = text.pcb_reference_owner()?;
        rows.next().is_none().then_some((text, package, element))
    }
}

fn display_to_local(origin: PointNm, rotation: f32, at: PointNm) -> Option<PointNm> {
    let x = at.x.checked_sub(origin.x)?;
    let y = at.y.checked_sub(origin.y)?;
    let angle = (-rotation).rem_euclid(360.0);
    let (x, y) = match angle {
        0.0 => (x, y),
        90.0 => (y.checked_neg()?, x),
        180.0 => (x.checked_neg()?, y.checked_neg()?),
        270.0 => (y, x.checked_neg()?),
        _ => {
            let (sin, cos) = f64::from(angle).to_radians().sin_cos();
            let x = x as f64;
            let y = y as f64;
            let rotate = |v: f64| {
                let v = v.round();
                (v >= i64::MIN as f64 && v < -(i64::MIN as f64)).then_some(v as i64)
            };
            (rotate(x * cos - y * sin)?, rotate(x * sin + y * cos)?)
        }
    };
    Some(PointNm { x, y })
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SceneBounds {
    pub min_x: i64,
    pub min_y: i64,
    pub max_x: i64,
    pub max_y: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SceneLayer {
    pub layer_id: String,
    pub name: String,
    pub kind: String,
    pub render_order: u32,
    pub visible_by_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OutlinePolyline {
    pub object_id: String,
    pub object_kind: String,
    pub source_object_uuid: String,
    #[serde(default = "default_outline_layer_id")]
    pub layer_id: String,
    pub path: Vec<PointNm>,
}

fn default_outline_layer_id() -> String {
    // Scene-level layer key for Edge.Cuts under the `L{n}` convention used by
    // `scene.layers` and the layer-visibility map. KiCad's Edge.Cuts is
    // canonically layer id 44; we use that as the default so existing fixture
    // JSON round-trips to a key that matches the visibility map.
    "L44".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ComponentBounds {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub courtyard_state: Option<eda_engine::pool::courtyard::CourtyardState>,
    /// Existing authored Package lock; schematic symbols have no lock in S5A.
    #[serde(default)]
    pub locked: bool,
    pub object_id: String,
    pub object_kind: String,
    pub source_object_uuid: String,
    pub component_uuid: String,
    pub reference: String,
    pub value: Option<String>,
    pub placement_layer: String,
    pub position: PointNm,
    pub rotation_degrees: f32,
    pub bounds: RectNm,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TrackPrimitive {
    pub object_id: String,
    pub object_kind: String,
    pub source_object_uuid: String,
    pub track_uuid: String,
    pub net_uuid: Option<String>,
    pub layer_id: String,
    pub width_nm: i64,
    pub path: Vec<PointNm>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ViaPrimitive {
    pub object_id: String,
    pub object_kind: String,
    pub source_object_uuid: String,
    pub via_uuid: String,
    pub net_uuid: Option<String>,
    pub position: PointNm,
    pub drill_nm: i64,
    pub diameter_nm: i64,
    pub start_layer_id: String,
    pub end_layer_id: String,
}

pub(crate) fn standard_layer_name(id: i32) -> Option<&'static str> {
    match id {
        0 => Some("F.Cu"),
        31 => Some("B.Cu"),
        34 => Some("B.Paste"),
        35 => Some("F.Paste"),
        36 => Some("B.SilkS"),
        37 => Some("F.SilkS"),
        38 => Some("B.Mask"),
        39 => Some("F.Mask"),
        40 => Some("Dwgs.User"),
        41 => Some("Cmts.User"),
        42 => Some("Eco1.User"),
        43 => Some("Eco2.User"),
        44 => Some("Edge.Cuts"),
        45 => Some("Margin"),
        46 => Some("PlacementBoundary,Bot"),
        47 => Some("PlacementBoundary,Top"),
        48 => Some("B.Fab"),
        49 => Some("F.Fab"),
        _ => None,
    }
}

#[cfg(test)]
#[path = "placed_reference_scene_tests.rs"]
mod placed_reference_scene_tests;
