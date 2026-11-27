//! Shared supported Footprint graphics projection, authenticated from current sources.
use crate::{
    board::{PlacedPackage, StackupLayer, StackupLayerType},
    error::EngineError,
    pool::{Footprint, Package, Primitive},
    substrate::{DesignModel, SourceShardKind, SourceShardTaxon, component_pad_source as source},
};
use serde_json::{Value, json};
use uuid::Uuid;

pub fn materialize(
    model: &DesignModel,
    placement: &PlacedPackage,
    footprint: Uuid,
) -> Result<Value, EngineError> {
    let pin = source::capture_root(model, footprint, SourceShardTaxon::PoolFootprint)?;
    let raw_footprint = source::source_value(model, &pin)?;
    let footprint: Footprint = serde_json::from_value(raw_footprint.clone())?;
    footprint.validate_annotations()?;
    let pin = source::capture_root(model, placement.package, SourceShardTaxon::PoolPackage)?;
    let package: Package = serde_json::from_value(source::source_value(model, &pin)?)?;
    if footprint.package != placement.package {
        return Err(EngineError::Validation(
            "Footprint graphics Package mismatch".into(),
        ));
    }
    let board = model.materialized_source_shard_value(SourceShardKind::BoardRoot)?;
    source::process::validate_stencil_placement(&footprint, placement, &board)?;
    let layers: Vec<StackupLayer> = serde_json::from_value(board["stackup"]["layers"].clone())?;
    let layer = layers
        .iter()
        .filter(|l| l.layer_type == StackupLayerType::Silkscreen)
        .min_by_key(|l| ((i64::from(l.id) - i64::from(placement.layer)).abs(), l.id))
        .ok_or_else(|| {
            EngineError::Validation("Footprint graphics require a board silkscreen layer".into())
        })?
        .id;
    let drawings = footprint.fabrication_drawings().into_owned();
    let has_features = footprint.has_placement_features();
    let mut lines = vec![];
    let mut arcs = vec![];
    let mut circles = vec![];
    let mut texts = vec![];
    let mut polygons = vec![];
    let mut polylines = vec![];
    for primitive in footprint.silkscreen_primitives().cloned() {
        match primitive {
            Primitive::Line { from, to, width } => lines.push(json!({"from":from,"to":to,"width_nm":width,"layer":layer})),
            Primitive::Rect { min, max, width } => polygons.push(json!({"vertices":[min,crate::ir::geometry::Point::new(max.x,min.y),max,crate::ir::geometry::Point::new(min.x,max.y)],"width_nm":width,"layer":layer})),
            Primitive::Circle { center, radius, width } => circles.push(json!({"center":center,"radius_nm":radius,"width_nm":width,"layer":layer})),
            Primitive::Polygon { polygon, width } => {
                let payload = json!({"vertices":polygon.vertices,"width_nm":width,"layer":layer});
                if polygon.closed { polygons.push(payload); } else { polylines.push(payload); }
            }
            Primitive::Arc { arc, width } => arcs.push(json!({"center":arc.center,"radius_nm":arc.radius,"start_angle":arc.start_angle,"end_angle":arc.end_angle,"width_nm":width,"layer":layer})),
            Primitive::Text { text, position, rotation, options } => {
                let target = options.resolve_layer(&layers, placement.layer, layer)?;
                let mut entry = json!({
                    "text": text,
                    "position": position,
                    "rotation": rotation,
                    "height_nm": options.height_nm.unwrap_or(1_000_000),
                    "stroke_width_nm": options.stroke_width_nm.unwrap_or(150_000),
                    "layer": target
                });
                if !options.is_empty() { entry["source_style"] = serde_json::to_value(options)?; }
                texts.push(entry);
            }
        }
    }
    // Current imports own their exact courtyard artwork. Older native records
    // retain the original materialization of their polygon.
    let authored_courtyard = footprint.fabrication.courtyard.courtyard_state.is_some()
        || !footprint
            .fabrication
            .courtyard
            .courtyard_boundaries
            .is_empty();
    let courtyard: Vec<_> = std::iter::once(footprint.courtyard)
        .chain(footprint.additional_courtyards)
        .filter(|p| !authored_courtyard && p.closed && p.vertices.len() >= 3)
        .map(|p| json!({"vertices":p.vertices,"layer":41}))
        .collect();
    let models = if footprint.models_3d.is_empty() {
        package.models_3d
    } else {
        footprint.models_3d
    };
    let mut payload = json!({"component_silkscreen":lines,"component_silkscreen_arcs":arcs,
        "component_silkscreen_circles":circles,"component_silkscreen_texts":texts,
        "component_silkscreen_polygons":polygons,"component_silkscreen_polylines":polylines,
        "component_mechanical_polygons":courtyard,"component_models_3d":models});
    if has_features {
        let stackup = crate::board::Stackup { layers };
        if !footprint.fabrication.is_empty() {
            let process = crate::substrate::process_operations::capability_from_board(&board)?;
            footprint
                .fabrication
                .placed(&[], placement, &stackup, process.as_ref())?;
        }
        for dimension in &footprint.dimensions {
            dimension.placed(placement, &stackup.layers)?;
        }
        for area in &footprint.pour_keepouts {
            area.placed(placement, &stackup)?;
        }
        crate::pool::placed_footprint_drawings(&drawings, placement, &stackup)?;
        payload["component_footprint_sources"] = raw_footprint;
    }
    Ok(payload)
}
