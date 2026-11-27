mod graphic_comparison;
pub(crate) use graphic_comparison::compare_native_project_gerber_mechanical_layer;
use std::collections::BTreeMap;

#[path = "mechanical_support.rs"]
mod support;
use self::support::{
    count_native_board_dimensions, count_native_board_texts,
    count_native_component_mechanical_arcs, count_native_component_mechanical_circles,
    count_native_component_mechanical_lines, count_native_component_mechanical_polygons,
    count_native_component_mechanical_polylines, native_board_dimension_to_stroke,
    native_board_text_to_strokes, native_component_mechanical_arc_to_strokes,
    native_component_mechanical_circle_to_strokes, native_component_mechanical_line_to_stroke,
    native_component_mechanical_polygon_to_polygon,
    native_component_mechanical_polyline_to_strokes, native_component_mechanical_text_to_strokes,
};
use crate::{
    LoadedNativeProject, NativeBoardRoot, NativePoint, NativeProjectGerberMechanicalComparisonView,
    NativeProjectGerberMechanicalExportView, NativeProjectGerberMechanicalValidationView,
    ParsedGerber, ParsedGerberGeometry, compare_entry_views, parse_rs274x_subset,
    render_parsed_flash_geometry, render_region_geometry, render_stroke_geometry,
};
use anyhow::{Context, Result, bail};
use eda_engine::board::{
    BoardText, Dimension, Keepout, PlacedPackage, StackupLayer, StackupLayerType,
};
use eda_engine::export::{MechanicalStroke, render_rs274x_mechanical_layer};
use eda_engine::ir::geometry::Polygon;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct NativeComponentMechanicalLine {
    pub(crate) from: NativePoint,
    pub(crate) to: NativePoint,
    pub(crate) width_nm: i64,
    pub(crate) layer: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct NativeComponentMechanicalPolygon {
    pub(crate) vertices: Vec<NativePoint>,
    pub(crate) layer: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct NativeComponentMechanicalPolyline {
    pub(crate) vertices: Vec<NativePoint>,
    pub(crate) width_nm: i64,
    pub(crate) layer: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct NativeComponentMechanicalCircle {
    pub(crate) center: NativePoint,
    pub(crate) radius_nm: i64,
    pub(crate) width_nm: i64,
    pub(crate) layer: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct NativeComponentMechanicalArc {
    pub(crate) center: NativePoint,
    pub(crate) radius_nm: i64,
    pub(crate) start_angle: i32,
    pub(crate) end_angle: i32,
    pub(crate) width_nm: i64,
    pub(crate) layer: i32,
}

pub(crate) type NativeComponentMechanicalText = super::NativeComponentSilkscreenText;

// Established multi-value signature; a tuple type alias would not improve clarity.
#[allow(clippy::type_complexity)]
pub(crate) fn resolve_native_project_mechanical_context(
    project: &LoadedNativeProject,
    layer: i32,
) -> Result<(
    StackupLayer,
    Vec<Polygon>,
    Vec<Polygon>,
    Vec<MechanicalStroke>,
    Vec<MechanicalStroke>,
    Vec<MechanicalStroke>,
    Vec<MechanicalStroke>,
    Vec<MechanicalStroke>,
    Vec<MechanicalStroke>,
    Vec<MechanicalStroke>,
)> {
    let layers = project
        .board
        .stackup
        .layers
        .iter()
        .cloned()
        .map(|entry| serde_json::from_value(entry).context("failed to parse board stackup layer"))
        .collect::<Result<Vec<StackupLayer>>>()?;
    let front = layers
        .iter()
        .find(|l| l.layer_type == StackupLayerType::Copper)
        .map(|l| l.id);
    let mechanical_layer = layers
        .into_iter()
        .find(|entry| entry.id == layer)
        .ok_or_else(|| {
            anyhow::anyhow!("board stackup layer not found in native project: {layer}")
        })?;
    if mechanical_layer
        .artwork_function()
        .is_some_and(|role| role.is_boundary())
    {
        bail!("placement boundary has no fabrication output: {layer}");
    }
    if !mechanical_layer.layer_type.is_mechanical() {
        bail!("board stackup layer is not a mechanical layer: {layer}");
    }

    let polygons = project
        .board
        .keepouts
        .iter()
        .cloned()
        .map(|entry| serde_json::from_value(entry).context("failed to parse board keepout"))
        .collect::<Result<Vec<Keepout>>>()?
        .into_iter()
        .filter(|keepout| keepout.layers.contains(&layer))
        .map(|keepout| keepout.polygon)
        .collect::<Vec<_>>();
    let dimension_strokes = project
        .board
        .dimensions
        .iter()
        .cloned()
        .map(|entry| serde_json::from_value(entry).context("failed to parse board dimension"))
        .collect::<Result<Vec<Dimension>>>()?
        .into_iter()
        .filter(|dimension| dimension.layer == layer)
        .map(native_board_dimension_to_stroke)
        .collect::<Vec<_>>();
    let board_text_strokes = project
        .board
        .texts
        .iter()
        .cloned()
        .map(|entry| serde_json::from_value(entry).context("failed to parse board text"))
        .collect::<Result<Vec<BoardText>>>()?
        .into_iter()
        .filter(|text| text.layer == layer)
        .map(|text| native_board_text_to_strokes(&text))
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
    let component_text_strokes = project
        .board
        .component_mechanical_texts
        .iter()
        .filter_map(|(component_uuid, entries)| {
            let component = project.board.packages.get(component_uuid)?;
            let component: PlacedPackage = serde_json::from_value(component.clone()).ok()?;
            Some(
                entries
                    .iter()
                    .filter(|entry| entry.layer == layer && entry.source_style.emits())
                    .map(|entry| {
                        native_component_mechanical_text_to_strokes(&component, entry, front)
                    })
                    .collect::<Result<Vec<_>>>(),
            )
        })
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .flatten()
        .flatten()
        .collect::<Vec<_>>();

    let component_polygons = project
        .board
        .component_mechanical_polygons
        .iter()
        .filter_map(|(component_uuid, polygons)| {
            let component = project.board.packages.get(component_uuid)?;
            let component: PlacedPackage = serde_json::from_value(component.clone()).ok()?;
            Some(
                polygons
                    .iter()
                    .filter(|polygon| polygon.layer == layer)
                    .filter_map(|polygon| {
                        native_component_mechanical_polygon_to_polygon(&component, polygon)
                    })
                    .collect::<Vec<_>>(),
            )
        })
        .flatten()
        .collect::<Vec<_>>();

    let component_strokes = project
        .board
        .component_mechanical_lines
        .iter()
        .filter_map(|(component_uuid, lines)| {
            let component = project.board.packages.get(component_uuid)?;
            let component: PlacedPackage = serde_json::from_value(component.clone()).ok()?;
            Some(
                lines
                    .iter()
                    .filter(|line| line.layer == layer)
                    .map(|line| native_component_mechanical_line_to_stroke(&component, line))
                    .collect::<Vec<_>>(),
            )
        })
        .flatten()
        .collect::<Vec<_>>();

    let component_polyline_strokes = project
        .board
        .component_mechanical_polylines
        .iter()
        .filter_map(|(component_uuid, polylines)| {
            let component = project.board.packages.get(component_uuid)?;
            let component: PlacedPackage = serde_json::from_value(component.clone()).ok()?;
            Some(
                polylines
                    .iter()
                    .filter(|polyline| polyline.layer == layer)
                    .flat_map(|polyline| {
                        native_component_mechanical_polyline_to_strokes(&component, polyline)
                    })
                    .collect::<Vec<_>>(),
            )
        })
        .flatten()
        .collect::<Vec<_>>();

    let component_circle_strokes = project
        .board
        .component_mechanical_circles
        .iter()
        .filter_map(|(component_uuid, circles)| {
            let component = project.board.packages.get(component_uuid)?;
            let component: PlacedPackage = serde_json::from_value(component.clone()).ok()?;
            Some(
                circles
                    .iter()
                    .filter(|circle| circle.layer == layer)
                    .flat_map(|circle| {
                        native_component_mechanical_circle_to_strokes(&component, circle)
                    })
                    .collect::<Vec<_>>(),
            )
        })
        .flatten()
        .collect::<Vec<_>>();
    let component_arc_strokes = project
        .board
        .component_mechanical_arcs
        .iter()
        .filter_map(|(component_uuid, arcs)| {
            let component = project.board.packages.get(component_uuid)?;
            let component: PlacedPackage = serde_json::from_value(component.clone()).ok()?;
            Some(
                arcs.iter()
                    .filter(|arc| arc.layer == layer)
                    .flat_map(|arc| native_component_mechanical_arc_to_strokes(&component, arc))
                    .collect::<Vec<_>>(),
            )
        })
        .flatten()
        .collect::<Vec<_>>();

    Ok((
        mechanical_layer,
        polygons,
        component_polygons,
        component_strokes,
        component_polyline_strokes,
        component_circle_strokes,
        component_arc_strokes,
        dimension_strokes,
        board_text_strokes,
        component_text_strokes,
    ))
}

pub(crate) fn export_native_project_gerber_mechanical_layer(
    root: &std::path::Path,
    layer: i32,
    output_path: &std::path::Path,
) -> Result<NativeProjectGerberMechanicalExportView> {
    let project = crate::commands::gerber::artwork::load_output_board(root)?;
    let dimension_count = count_native_board_dimensions(&project.board, layer);
    let board_text_count = count_native_board_texts(&project.board, layer);
    let component_text_count = project
        .board
        .component_mechanical_texts
        .values()
        .map(|entries| {
            entries
                .iter()
                .filter(|entry| entry.layer == layer && entry.source_style.emits())
                .count()
        })
        .sum::<usize>();
    let component_polygon_count = count_native_component_mechanical_polygons(&project.board, layer);
    let component_stroke_count = count_native_component_mechanical_lines(&project.board, layer);
    let component_polyline_count =
        count_native_component_mechanical_polylines(&project.board, layer);
    let component_circle_count = count_native_component_mechanical_circles(&project.board, layer);
    let component_arc_count = count_native_component_mechanical_arcs(&project.board, layer);
    let (
        _mechanical_layer,
        polygons,
        component_polygons,
        component_strokes,
        component_polyline_strokes,
        component_circle_strokes,
        component_arc_strokes,
        dimension_strokes,
        board_text_strokes,
        component_text_strokes,
    ) = resolve_native_project_mechanical_context(&project, layer)?;
    let all_polygons = polygons
        .iter()
        .cloned()
        .chain(component_polygons.iter().cloned())
        .collect::<Vec<_>>();
    let all_strokes = component_strokes
        .iter()
        .copied()
        .chain(component_polyline_strokes.iter().copied())
        .chain(component_circle_strokes.iter().copied())
        .chain(component_arc_strokes.iter().copied())
        .chain(dimension_strokes.iter().copied())
        .chain(board_text_strokes.iter().copied())
        .chain(component_text_strokes.iter().copied())
        .collect::<Vec<_>>();
    let artwork = super::artwork::board_artwork(&project, true, Some(layer))?;
    let gerber = render_rs274x_mechanical_layer(layer, &all_polygons, &all_strokes)
        .and_then(|base| eda_engine::export::append_rs274x_board_graphics(&base, layer, &artwork))
        .context("failed to render native board mechanical layer as RS-274X")?;
    std::fs::write(output_path, gerber)
        .with_context(|| format!("failed to write {}", output_path.display()))?;
    Ok(NativeProjectGerberMechanicalExportView {
        action: "export_gerber_mechanical_layer".to_string(),
        production_classification: "manual_debug_export".to_string(),
        project_root: project.root.display().to_string(),
        board_path: project.board_path.display().to_string(),
        gerber_path: output_path.display().to_string(),
        layer,
        board_graphic_count: project
            .board
            .graphics
            .values()
            .filter(|g| g.layer == layer)
            .count(),
        keepout_count: polygons.len(),
        dimension_count,
        board_text_count,
        component_text_count,
        component_polygon_count,
        component_stroke_count,
        component_polyline_count,
        component_circle_count,
        component_arc_count,
    })
}

pub(crate) fn validate_native_project_gerber_mechanical_layer(
    root: &std::path::Path,
    layer: i32,
    gerber_path: &std::path::Path,
) -> Result<NativeProjectGerberMechanicalValidationView> {
    let project = crate::commands::gerber::artwork::load_output_board(root)?;
    let dimension_count = count_native_board_dimensions(&project.board, layer);
    let board_text_count = count_native_board_texts(&project.board, layer);
    let component_text_count = project
        .board
        .component_mechanical_texts
        .values()
        .map(|entries| {
            entries
                .iter()
                .filter(|entry| entry.layer == layer && entry.source_style.emits())
                .count()
        })
        .sum::<usize>();
    let component_polygon_count = count_native_component_mechanical_polygons(&project.board, layer);
    let component_stroke_count = count_native_component_mechanical_lines(&project.board, layer);
    let component_polyline_count =
        count_native_component_mechanical_polylines(&project.board, layer);
    let component_circle_count = count_native_component_mechanical_circles(&project.board, layer);
    let component_arc_count = count_native_component_mechanical_arcs(&project.board, layer);
    let (
        _mechanical_layer,
        polygons,
        component_polygons,
        component_strokes,
        component_polyline_strokes,
        component_circle_strokes,
        component_arc_strokes,
        dimension_strokes,
        board_text_strokes,
        component_text_strokes,
    ) = resolve_native_project_mechanical_context(&project, layer)?;
    let all_polygons = polygons
        .iter()
        .cloned()
        .chain(component_polygons.iter().cloned())
        .collect::<Vec<_>>();
    let all_strokes = component_strokes
        .iter()
        .copied()
        .chain(component_polyline_strokes.iter().copied())
        .chain(component_circle_strokes.iter().copied())
        .chain(component_arc_strokes.iter().copied())
        .chain(dimension_strokes.iter().copied())
        .chain(board_text_strokes.iter().copied())
        .chain(component_text_strokes.iter().copied())
        .collect::<Vec<_>>();
    let artwork = super::artwork::board_artwork(&project, true, Some(layer))?;
    let expected = render_rs274x_mechanical_layer(layer, &all_polygons, &all_strokes)
        .and_then(|base| eda_engine::export::append_rs274x_board_graphics(&base, layer, &artwork))
        .context("failed to render expected native board mechanical layer as RS-274X")?;
    let actual = std::fs::read_to_string(gerber_path)
        .with_context(|| format!("failed to read {}", gerber_path.display()))?;

    Ok(NativeProjectGerberMechanicalValidationView {
        action: "validate_gerber_mechanical_layer".to_string(),
        project_root: project.root.display().to_string(),
        board_path: project.board_path.display().to_string(),
        gerber_path: gerber_path.display().to_string(),
        layer,
        board_graphic_count: project
            .board
            .graphics
            .values()
            .filter(|g| g.layer == layer)
            .count(),
        matches_expected: actual == expected,
        expected_bytes: expected.len(),
        actual_bytes: actual.len(),
        keepout_count: polygons.len(),
        dimension_count,
        board_text_count,
        component_text_count,
        component_polygon_count,
        component_stroke_count,
        component_polyline_count,
        component_circle_count,
        component_arc_count,
    })
}

// CLI command handler threads individually parsed flag values.
#[allow(clippy::too_many_arguments)]
pub(crate) fn gerber_mechanical_expected_entries(
    keepout_polygons: &[Polygon],
    component_polygons: &[Polygon],
    component_strokes: &[MechanicalStroke],
    component_polyline_strokes: &[MechanicalStroke],
    component_circle_strokes: &[MechanicalStroke],
    component_arc_strokes: &[MechanicalStroke],
    dimension_strokes: &[MechanicalStroke],
    board_text_strokes: &[MechanicalStroke],
    component_text_strokes: &[MechanicalStroke],
) -> BTreeMap<(String, String), usize> {
    let mut entries = BTreeMap::new();
    for polygon in keepout_polygons {
        let (kind, signature) = if polygon.closed {
            (
                "keepout".to_string(),
                render_polygon_region_geometry(polygon),
            )
        } else {
            (
                "outline".to_string(),
                render_stroke_geometry(
                    super::DEFAULT_GERBER_OUTLINE_APERTURE_NM,
                    &polygon.vertices,
                ),
            )
        };
        *entries.entry((kind, signature)).or_insert(0) += 1;
    }
    for polygon in component_polygons {
        let signature = render_polygon_region_geometry(polygon);
        *entries
            .entry(("component_polygon".to_string(), signature))
            .or_insert(0) += 1;
    }
    for stroke in component_strokes {
        *entries
            .entry((
                "component_stroke".to_string(),
                render_stroke_geometry(stroke.width_nm, &[stroke.from, stroke.to]),
            ))
            .or_insert(0) += 1;
    }
    for stroke in component_polyline_strokes {
        *entries
            .entry((
                "component_polyline_stroke".to_string(),
                render_stroke_geometry(stroke.width_nm, &[stroke.from, stroke.to]),
            ))
            .or_insert(0) += 1;
    }
    for stroke in component_circle_strokes {
        *entries
            .entry((
                "component_circle_stroke".to_string(),
                render_stroke_geometry(stroke.width_nm, &[stroke.from, stroke.to]),
            ))
            .or_insert(0) += 1;
    }
    for stroke in component_arc_strokes {
        *entries
            .entry((
                "component_arc_stroke".to_string(),
                render_stroke_geometry(stroke.width_nm, &[stroke.from, stroke.to]),
            ))
            .or_insert(0) += 1;
    }
    for stroke in dimension_strokes {
        *entries
            .entry((
                "dimension_span".to_string(),
                render_stroke_geometry(stroke.width_nm, &[stroke.from, stroke.to]),
            ))
            .or_insert(0) += 1;
    }
    for stroke in board_text_strokes {
        *entries
            .entry((
                "board_text_stroke".to_string(),
                render_stroke_geometry(stroke.width_nm, &[stroke.from, stroke.to]),
            ))
            .or_insert(0) += 1;
    }
    for stroke in component_text_strokes {
        *entries
            .entry((
                "component_text_stroke".to_string(),
                render_stroke_geometry(stroke.width_nm, &[stroke.from, stroke.to]),
            ))
            .or_insert(0) += 1;
    }
    entries
}

fn render_polygon_region_geometry(polygon: &Polygon) -> String {
    let mut points = polygon.vertices.clone();
    if polygon.closed && !points.is_empty() && points.first() != points.last() {
        points.push(points[0]);
    }
    render_region_geometry(&points)
}

// CLI command handler threads individually parsed flag values.
#[allow(clippy::too_many_arguments)]
pub(crate) fn gerber_mechanical_actual_entries(
    gerber: &ParsedGerber,
    expected_component_polygons: &std::collections::BTreeSet<String>,
    expected_component_strokes: &std::collections::BTreeSet<String>,
    expected_component_polyline_strokes: &std::collections::BTreeSet<String>,
    expected_component_circle_strokes: &std::collections::BTreeSet<String>,
    expected_component_arc_strokes: &std::collections::BTreeSet<String>,
    expected_dimension_strokes: &std::collections::BTreeSet<String>,
    expected_board_text_strokes: &std::collections::BTreeSet<String>,
    expected_component_text_strokes: &std::collections::BTreeSet<String>,
) -> BTreeMap<(String, String), usize> {
    let mut entries = BTreeMap::new();
    for geometry in &gerber.geometries {
        let (kind, signature) = match geometry {
            ParsedGerberGeometry::Stroke {
                aperture_diameter_nm,
                points,
            } => {
                let signature = render_stroke_geometry(*aperture_diameter_nm, points);
                let kind = if expected_component_strokes.contains(&signature) {
                    "component_stroke".to_string()
                } else if expected_component_polyline_strokes.contains(&signature) {
                    "component_polyline_stroke".to_string()
                } else if expected_component_circle_strokes.contains(&signature) {
                    "component_circle_stroke".to_string()
                } else if expected_component_arc_strokes.contains(&signature) {
                    "component_arc_stroke".to_string()
                } else if expected_dimension_strokes.contains(&signature) {
                    "dimension_span".to_string()
                } else if expected_board_text_strokes.contains(&signature) {
                    "board_text_stroke".to_string()
                } else if expected_component_text_strokes.contains(&signature) {
                    "component_text_stroke".to_string()
                } else {
                    "outline".to_string()
                };
                (kind, signature)
            }
            ParsedGerberGeometry::Flash { aperture, position } => (
                "flash".to_string(),
                render_parsed_flash_geometry(aperture, position),
            ),
            ParsedGerberGeometry::Arc { .. } => (
                "arc".to_string(),
                super::semantics::graphic_semantics::arc_signature(geometry),
            ),
            ParsedGerberGeometry::Region { points } => {
                let signature = render_region_geometry(points);
                let kind = if expected_component_polygons.contains(&signature) {
                    "component_polygon".to_string()
                } else {
                    "keepout".to_string()
                };
                (kind, signature)
            }
        };
        *entries.entry((kind, signature)).or_insert(0) += 1;
    }
    entries
}
