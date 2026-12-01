//! Native symbol bodies come from their qualified pool source, not an IEC stand-in.
//! Existing display tessellation remains a renderer projection; source coordinates
//! and electrical attachment positions are never changed by this composition.
use super::*;
use eda_engine::api::native_write::schematic_edit::place_local_point;
use eda_engine::ir::geometry::Point;
use eda_engine::pool::{Primitive, Symbol};
use eda_engine::schematic::PlacedSymbol;
use eda_engine::substrate::DesignModel;
use uuid::Uuid;

#[path = "native_pin_label_layout.rs"]
mod native_pin_label_layout;
#[path = "native_symbol_pins.rs"]
mod pins;

pub(crate) fn project_bodies(
    scene: &mut BoardReviewSceneV1,
    model: &DesignModel,
    source: &Schematic,
    sheet_id: Uuid,
) -> Result<()> {
    let sheet = &source.sheets[&sheet_id];
    let mut fields = super::symbol_text::ResolvedFields::default();
    for placed in sheet.symbols.values() {
        let Some(id) = placed.lib_id.as_ref().and_then(|s| s.parse::<Uuid>().ok()) else {
            continue;
        };
        let Some(object) = model
            .objects
            .get(&id)
            .filter(|o| o.domain == "pool" && o.kind == "symbols")
        else {
            continue;
        };
        let shard = model
            .source_shards
            .iter()
            .find(|s| s.shard_id == object.source_shard_id)
            .context("Native symbol source unavailable")?;
        // Native placements resolve their declared revision or authenticated
        // birth basis once at this cached document projection boundary. Legacy
        // display-only sources remain unpinned; source geometry edits refuse
        // them rather than inventing a retrospective binding.
        let definition = match model.materialized_placed_symbol_definition(placed.uuid, id) {
            Ok(definition) => definition,
            Err(error) => {
                eprintln!(
                    "datum native library source unavailable [{}]: {error}",
                    placed.uuid
                );
                unavailable_source(scene, placed);
                continue;
            }
        };
        let raw = match definition {
            Some(raw) => raw,
            None => model.materialized_source_shard_value_by_relative_path(&shard.relative_path)?,
        };
        let symbol: Symbol = serde_json::from_value(raw)?;
        replace_body_and_collect_fields(scene, placed, &symbol, &mut fields)?;
    }
    fields.install(scene);
    Ok(())
}
// Preserve materialized electrical terminals and ordinary document inspection
// when a declared source cannot be authenticated. Never substitute latest.
pub(crate) fn unavailable_source(scene: &mut BoardReviewSceneV1, placed: &PlacedSymbol) {
    let base_id = format!("schematic-symbol:{}", placed.uuid);
    scene.board_graphics.retain(|g| g.object_id != base_id);
    let mut sink = SchematicTextSink::default();
    sink.push_rotated(
        &mut Vec::new(),
        placed.uuid,
        "library-source-unavailable",
        "Library source unavailable",
        point_nm(placed.position),
        LABEL_TEXT_HEIGHT_NM,
        TextHAlign::Left,
        TextVAlign::Center,
        SCHEMATIC_ANNOTATION_TEXT_LAYER_INT,
        0,
    );
    sink.append_to(scene);
}
pub(crate) fn replace_body(
    scene: &mut BoardReviewSceneV1,
    placed: &PlacedSymbol,
    symbol: &Symbol,
) -> Result<()> {
    let mut fields = super::symbol_text::ResolvedFields::default();
    replace_body_and_collect_fields(scene, placed, symbol, &mut fields)?;
    fields.install(scene);
    Ok(())
}

fn replace_body_and_collect_fields(
    scene: &mut BoardReviewSceneV1,
    placed: &PlacedSymbol,
    symbol: &Symbol,
    fields: &mut super::symbol_text::ResolvedFields,
) -> Result<()> {
    let before = scene.board_graphics.len();
    let base_id = format!("schematic-symbol:{}", placed.uuid);
    scene.board_graphics.retain(|g| g.object_id != base_id);
    let had_placed_body = scene.board_graphics.len() < before;
    let transform = |p| display_point(p, placed.position, placed.rotation, placed.mirrored);
    let mut field_bounds = pins::project(&mut scene.board_graphics, placed, symbol)?;
    let body_start = scene.board_graphics.len();
    let mut text = SchematicTextSink::default();
    let mut text_points = Vec::new();
    for (index, drawing) in symbol.drawings.iter().enumerate() {
        let (path, kind, width) = match &drawing.geometry {
            Primitive::Line { from, to, width } => {
                (vec![transform(*from)?, transform(*to)?], "line", *width)
            }
            Primitive::Rect { min, max, width } => (
                vec![
                    transform(*min)?,
                    transform(Point { x: max.x, y: min.y })?,
                    transform(*max)?,
                    transform(Point { x: min.x, y: max.y })?,
                    transform(*min)?,
                ],
                "polyline",
                *width,
            ),
            Primitive::Polygon { polygon, width } => {
                let mut path = polygon
                    .vertices
                    .iter()
                    .map(|p| transform(*p))
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                if polygon.closed
                    && let Some(first) = path.first().copied()
                    && path.last() != Some(&first)
                {
                    path.push(first);
                }
                (path, "polyline", *width)
            }
            Primitive::Circle {
                center,
                radius,
                width,
            } => {
                let mut path = arc_path_points(eda_engine::ir::geometry::Arc {
                    center: *center,
                    radius: *radius,
                    start_angle: 0,
                    end_angle: 3600,
                });
                for p in &mut path {
                    *p = transform(Point { x: p.x, y: p.y })?;
                }
                (path, "polyline", *width)
            }
            Primitive::Arc { arc, width } => {
                let mut path = arc_path_points(*arc);
                for p in &mut path {
                    *p = transform(Point { x: p.x, y: p.y })?;
                }
                (path, "polyline", *width)
            }
            Primitive::Text {
                text: content,
                position,
                rotation,
                ..
            } => {
                let rotation = if placed.mirrored {
                    rotation
                        .checked_neg()
                        .context("Library text reflection overflow")?
                } else {
                    *rotation
                };
                text.push_rotated(
                    &mut text_points,
                    placed.uuid,
                    &format!("library:{index}"),
                    content,
                    transform(*position)?,
                    LABEL_TEXT_HEIGHT_NM,
                    TextHAlign::Left,
                    TextVAlign::Center,
                    SCHEMATIC_ANNOTATION_TEXT_LAYER_INT,
                    rotation
                        .checked_add(placed.rotation)
                        .context("Library text rotation overflow")?,
                );
                continue;
            }
        };
        scene.board_graphics.push(BoardGraphicPrimitive {
            object_id: format!("{base_id}:library:{index}"),
            object_kind: "schematic_symbol".into(),
            primitive_kind: if drawing.filled { "polygon" } else { kind }.into(),
            source_object_uuid: placed.uuid.to_string(),
            layer_id: SCHEMATIC_SYMBOL_LAYER.into(),
            path,
            holes: Vec::new(),
            width_nm: if drawing.filled && width == 0 {
                None
            } else {
                Some(width)
            },
        });
    }
    // The stand-in envelope can be much smaller than the actual capacitor plates
    // or resistor body. Lay out placed annotations against the resolved ink.
    if had_placed_body {
        field_bounds.include_graphics(
            &scene.board_graphics[body_start..],
            schematic_stroke::SYMBOL_OUTLINE_NM,
        );
        fields.add(placed, field_bounds);
    }
    text.append_to(scene);
    pins::project_labels(scene, body_start, placed, symbol, Default::default())?;
    Ok(())
}

/// Library previews retain the existing screen-space label and marker sizes.
pub(crate) fn project_preview_pin_labels_sized(
    scene: &mut BoardReviewSceneV1,
    placed: &PlacedSymbol,
    symbol: &Symbol,
    nanometers_per_pixel: f32,
    label_pixels: f32,
) -> Result<()> {
    let nm = |pixels: f32| (pixels * nanometers_per_pixel).ceil() as i64;
    let style = native_pin_label_layout::LabelStyle {
        name_height: nm(label_pixels).max(1),
        number_height: nm(label_pixels).max(1),
        terminal_radius: nm(2.0),
        stub_width: PIN_STROKE_NM,
        body_width: None,
        minimum_stroke_radius: nm(0.5),
    };
    pins::project_labels(scene, 0, placed, symbol, style)
}

/// Display projection only. Electrical pin anchors and exact placement
/// acceptance continue to use the engine's cardinal transform unchanged.
fn display_point(point: Point, origin: Point, rotation: i32, mirrored: bool) -> Result<PointNm> {
    if rotation.rem_euclid(90) == 0 {
        return Ok(point_nm(place_local_point(
            point, origin, rotation, mirrored,
        )?));
    }
    let x = if mirrored {
        point
            .x
            .checked_neg()
            .context("Symbol display reflection exceeds integer coordinates")?
    } else {
        point.x
    } as f64;
    let y = point.y as f64;
    let (sin, cos) = f64::from(rotation.rem_euclid(360)).to_radians().sin_cos();
    let rounded = |value: f64| -> Result<i64> {
        let value = value.round();
        // i64::MAX as f64 rounds UP to 2^63. Use an exclusive upper
        // bound so a saturating float cast cannot conceal overflow.
        anyhow::ensure!(
            value.is_finite() && value >= i64::MIN as f64 && value < -(i64::MIN as f64),
            "Symbol display rotation exceeds integer coordinates"
        );
        Ok(value as i64)
    };
    Ok(PointNm {
        x: origin
            .x
            .checked_add(rounded(x * cos - y * sin)?)
            .context("Symbol display translation exceeds integer coordinates")?,
        y: origin
            .y
            .checked_add(rounded(x * sin + y * cos)?)
            .context("Symbol display translation exceeds integer coordinates")?,
    })
}

#[cfg(test)]
#[path = "native_library_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "native_library_frozen_tests.rs"]
mod frozen_tests;
