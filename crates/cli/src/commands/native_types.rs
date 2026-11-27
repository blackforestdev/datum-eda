use std::collections::BTreeMap;

use eda_engine::board::{PadExpansionSetup, PadShape};
use eda_engine::pool::ModelRef;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    NativeComponentMechanicalArc, NativeComponentMechanicalCircle, NativeComponentMechanicalLine,
    NativeComponentMechanicalPolygon, NativeComponentMechanicalPolyline,
    NativeComponentMechanicalText,
};
use crate::{
    NativeComponentSilkscreenArc, NativeComponentSilkscreenCircle, NativeComponentSilkscreenLine,
    NativeComponentSilkscreenPolygon, NativeComponentSilkscreenPolyline,
    NativeComponentSilkscreenText,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct NativeBoardRoot {
    pub(crate) schema_version: u32,
    pub(crate) uuid: Uuid,
    pub(crate) name: String,
    pub(crate) stackup: NativeStackup,
    #[serde(default)]
    pub(crate) pad_expansion_setup: PadExpansionSetup,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) process_source_capability:
        Option<eda_engine::pool::process::ProcessSourceCapability>,
    pub(crate) outline: NativeOutline,
    #[serde(default)]
    pub(crate) packages: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    pub(crate) component_silkscreen: BTreeMap<String, Vec<NativeComponentSilkscreenLine>>,
    #[serde(default)]
    pub(crate) component_silkscreen_texts: BTreeMap<String, Vec<NativeComponentSilkscreenText>>,
    #[serde(default)]
    pub(crate) component_silkscreen_arcs: BTreeMap<String, Vec<NativeComponentSilkscreenArc>>,
    #[serde(default)]
    pub(crate) component_silkscreen_circles: BTreeMap<String, Vec<NativeComponentSilkscreenCircle>>,
    #[serde(default)]
    pub(crate) component_silkscreen_polygons:
        BTreeMap<String, Vec<NativeComponentSilkscreenPolygon>>,
    #[serde(default)]
    pub(crate) component_silkscreen_polylines:
        BTreeMap<String, Vec<NativeComponentSilkscreenPolyline>>,
    #[serde(default)]
    pub(crate) component_mechanical_lines: BTreeMap<String, Vec<NativeComponentMechanicalLine>>,
    #[serde(default)]
    pub(crate) component_mechanical_texts: BTreeMap<String, Vec<NativeComponentMechanicalText>>,
    #[serde(default)]
    pub(crate) component_mechanical_polygons:
        BTreeMap<String, Vec<NativeComponentMechanicalPolygon>>,
    #[serde(default)]
    pub(crate) component_mechanical_polylines:
        BTreeMap<String, Vec<NativeComponentMechanicalPolyline>>,
    #[serde(default)]
    pub(crate) component_mechanical_circles: BTreeMap<String, Vec<NativeComponentMechanicalCircle>>,
    #[serde(default)]
    pub(crate) component_mechanical_arcs: BTreeMap<String, Vec<NativeComponentMechanicalArc>>,
    #[serde(default)]
    pub(crate) component_footprint_sources: BTreeMap<String, serde_json::Value>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) component_courtyard_projections: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    pub(crate) component_pads: BTreeMap<String, Vec<NativeComponentPad>>,
    #[serde(default)]
    pub(crate) component_models_3d: BTreeMap<String, Vec<ModelRef>>,
    #[serde(default)]
    pub(crate) pads: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    pub(crate) tracks: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    pub(crate) vias: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    pub(crate) zones: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    pub(crate) nets: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    pub(crate) net_classes: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    pub(crate) keepouts: Vec<serde_json::Value>,
    #[serde(default)]
    pub(crate) dimensions: Vec<serde_json::Value>,
    #[serde(default)]
    pub(crate) texts: Vec<serde_json::Value>,
    // Read-only projection. The canonical writer retains actual map presence.
    #[serde(default)]
    pub(crate) graphics: BTreeMap<Uuid, eda_engine::board::graphics::BoardGraphic>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct NativeStackup {
    pub(crate) layers: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct NativeOutline {
    pub(crate) vertices: Vec<NativePoint>,
    pub(crate) closed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct NativePoint {
    pub(crate) x: i64,
    pub(crate) y: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct NativeComponentPad {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) source_binding:
        Option<eda_engine::substrate::component_pad_source::ComponentPadSourceBinding>,
    pub(crate) uuid: Uuid,
    pub(crate) name: String,
    pub(crate) position: NativePoint,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) rotation: Option<i32>,
    pub(crate) padstack: Uuid,
    pub(crate) layer: i32,
    #[serde(default)]
    pub(crate) drill_nm: Option<i64>,
    #[serde(default)]
    pub(crate) shape: Option<PadShape>,
    #[serde(default)]
    pub(crate) diameter_nm: i64,
    #[serde(default)]
    pub(crate) width_nm: i64,
    #[serde(default)]
    pub(crate) height_nm: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) roundrect_rratio_ppm: Option<u32>,
}
