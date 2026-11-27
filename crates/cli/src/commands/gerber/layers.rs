use crate::*;
use eda_engine::substrate::DesignModel;
use std::collections::BTreeSet;
#[path = "copper_projection.rs"]
mod command_project_gerber_copper_projection;
use command_project_gerber_copper_projection::render_native_project_gerber_copper_projection;
use eda_engine::substrate::zone_fill_copper_projection_zones;
#[path = "copper_context.rs"]
mod copper_context;
use copper_context::{NativeCopperLayerContext, resolve_native_project_copper_layer_context};
#[path = "process_context.rs"]
mod process_context;

use process_context::{resolve_native_project_mask_context, resolve_native_project_paste_context};
pub(crate) fn export_native_project_gerber_outline(
    root: &Path,
    output_path: &Path,
) -> Result<NativeProjectGerberOutlineExportView> {
    let project = crate::commands::gerber::artwork::load_output_board(root)?;
    let outline = native_outline_to_polygon(&project.board.outline);
    let gerber = render_rs274x_outline_default(&outline)
        .context("failed to render native board outline as RS-274X")?;
    std::fs::write(output_path, gerber)
        .with_context(|| format!("failed to write {}", output_path.display()))?;
    Ok(NativeProjectGerberOutlineExportView {
        action: "export_gerber_outline".to_string(),
        production_classification: "manual_debug_export".to_string(),
        project_root: project.root.display().to_string(),
        board_path: project.board_path.display().to_string(),
        gerber_path: output_path.display().to_string(),
        outline_vertex_count: project.board.outline.vertices.len(),
        outline_closed: project.board.outline.closed,
    })
}
pub(crate) fn export_native_project_gerber_copper_layer(
    root: &Path,
    layer: i32,
    output_path: &Path,
) -> Result<NativeProjectGerberCopperExportView> {
    let projection = render_native_project_gerber_copper_projection(root, layer)?;
    std::fs::write(output_path, &projection.gerber)
        .with_context(|| format!("failed to write {}", output_path.display()))?;
    Ok(NativeProjectGerberCopperExportView {
        action: "export_gerber_copper_layer".to_string(),
        production_classification: "manual_debug_export".to_string(),
        project_root: projection.project_root,
        board_path: projection.board_path,
        gerber_path: output_path.display().to_string(),
        layer: projection.layer,
        pad_count: projection.context.pads.len(),
        track_count: projection.context.tracks.len(),
        zone_count: projection.context.zones.len(),
        unfilled_zone_count: projection.context.unfilled_zone_count,
        unfilled_zone_ids: projection.context.unfilled_zone_ids,
        via_count: projection.context.vias.len(),
        production_projection: projection.production_projection,
    })
}
pub(crate) fn export_native_project_gerber_soldermask_layer(
    root: &Path,
    layer: i32,
    output_path: &Path,
) -> Result<NativeProjectGerberSoldermaskExportView> {
    let project = crate::commands::gerber::artwork::load_output_board(root)?;
    let (_mask_layer, source_copper_layer, pads, windows) =
        resolve_native_project_mask_context(&project, layer)?;
    let gerber = process_context::render(&project, layer, &pads, false, windows.as_ref())
        .context("failed to render native board soldermask layer as RS-274X")?;
    std::fs::write(output_path, gerber)
        .with_context(|| format!("failed to write {}", output_path.display()))?;
    Ok(NativeProjectGerberSoldermaskExportView {
        action: "export_gerber_soldermask_layer".to_string(),
        production_classification: "manual_debug_export".to_string(),
        project_root: project.root.display().to_string(),
        board_path: project.board_path.display().to_string(),
        gerber_path: output_path.display().to_string(),
        layer,
        source_copper_layer,
        pad_count: pads.len()
            + process_context::flash_count(
                windows.as_ref(),
                eda_engine::export::ProcessFlashKind::Pad,
            ),
        mask_opening_count: process_context::flash_count(
            windows.as_ref(),
            eda_engine::export::ProcessFlashKind::MaskOpening,
        ),
    })
}

pub(crate) fn export_native_project_gerber_silkscreen_layer(
    root: &Path,
    layer: i32,
    output_path: &Path,
) -> Result<NativeProjectGerberSilkscreenExportView> {
    let project = crate::commands::gerber::artwork::load_output_board(root)?;
    let component_text_count = count_native_component_silkscreen_texts(&project.board, layer);
    let component_line_count = count_native_component_silkscreen_lines(&project.board, layer);
    let (artwork, component_arc_count, component_circle_count) =
        super::artwork::silkscreen_artwork(&project, layer)?;
    let component_polygon_count = count_native_component_silkscreen_polygons(&project.board, layer);
    let component_polyline_count =
        count_native_component_silkscreen_polylines(&project.board, layer);
    let (_silk_layer, texts, component_strokes) =
        resolve_native_project_silkscreen_context(&project, layer)?;

    let gerber = render_rs274x_silkscreen_layer(layer, &texts, &component_strokes)
        .and_then(|base| eda_engine::export::append_rs274x_board_graphics(&base, layer, &artwork))
        .context("failed to render native board silkscreen layer as RS-274X")?;
    std::fs::write(output_path, gerber)
        .with_context(|| format!("failed to write {}", output_path.display()))?;
    Ok(NativeProjectGerberSilkscreenExportView {
        action: "export_gerber_silkscreen_layer".to_string(),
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
        text_count: texts.len().saturating_sub(component_text_count),
        component_text_count,
        component_stroke_count: component_line_count,
        component_arc_count,
        component_circle_count,
        component_polygon_count,
        component_polyline_count,
    })
}

pub(crate) fn export_native_project_gerber_paste_layer(
    root: &Path,
    layer: i32,
    output_path: &Path,
) -> Result<NativeProjectGerberPasteExportView> {
    let project = crate::commands::gerber::artwork::load_output_board(root)?;
    let (_paste_layer, source_copper_layer, pads, windows) =
        resolve_native_project_paste_context(&project, layer)?;
    let gerber = process_context::render(&project, layer, &pads, true, windows.as_ref())
        .context("failed to render native board paste layer as RS-274X")?;
    std::fs::write(output_path, gerber)
        .with_context(|| format!("failed to write {}", output_path.display()))?;
    Ok(NativeProjectGerberPasteExportView {
        action: "export_gerber_paste_layer".to_string(),
        production_classification: "manual_debug_export".to_string(),
        project_root: project.root.display().to_string(),
        board_path: project.board_path.display().to_string(),
        gerber_path: output_path.display().to_string(),
        layer,
        source_copper_layer,
        stencil_window_count: windows.as_ref().map_or(0, Vec::len),
        pad_count: pads.len(),
    })
}

pub(crate) fn validate_native_project_gerber_outline(
    root: &Path,
    gerber_path: &Path,
) -> Result<NativeProjectGerberOutlineValidationView> {
    let project = crate::commands::gerber::artwork::load_output_board(root)?;
    let outline = native_outline_to_polygon(&project.board.outline);
    let expected = render_rs274x_outline_default(&outline)
        .context("failed to render expected native board outline as RS-274X")?;
    let actual = std::fs::read_to_string(gerber_path)
        .with_context(|| format!("failed to read {}", gerber_path.display()))?;

    Ok(NativeProjectGerberOutlineValidationView {
        action: "validate_gerber_outline".to_string(),
        project_root: project.root.display().to_string(),
        board_path: project.board_path.display().to_string(),
        gerber_path: gerber_path.display().to_string(),
        matches_expected: actual == expected,
        expected_bytes: expected.len(),
        actual_bytes: actual.len(),
        outline_vertex_count: project.board.outline.vertices.len(),
        outline_closed: project.board.outline.closed,
    })
}

pub(crate) fn validate_native_project_gerber_copper_layer(
    root: &Path,
    layer: i32,
    gerber_path: &Path,
) -> Result<NativeProjectGerberCopperValidationView> {
    let projection = render_native_project_gerber_copper_projection(root, layer)?;
    let actual = std::fs::read_to_string(gerber_path)
        .with_context(|| format!("failed to read {}", gerber_path.display()))?;

    Ok(NativeProjectGerberCopperValidationView {
        action: "validate_gerber_copper_layer".to_string(),
        project_root: projection.project_root,
        board_path: projection.board_path,
        gerber_path: gerber_path.display().to_string(),
        layer: projection.layer,
        matches_expected: actual == projection.gerber,
        expected_bytes: projection.gerber.len(),
        actual_bytes: actual.len(),
        pad_count: projection.context.pads.len(),
        track_count: projection.context.tracks.len(),
        zone_count: projection.context.zones.len(),
        unfilled_zone_count: projection.context.unfilled_zone_count,
        unfilled_zone_ids: projection.context.unfilled_zone_ids,
        via_count: projection.context.vias.len(),
        production_projection: projection.production_projection,
    })
}

pub(crate) fn validate_native_project_gerber_soldermask_layer(
    root: &Path,
    layer: i32,
    gerber_path: &Path,
) -> Result<NativeProjectGerberSoldermaskValidationView> {
    let project = crate::commands::gerber::artwork::load_output_board(root)?;
    let (_mask_layer, source_copper_layer, pads, windows) =
        resolve_native_project_mask_context(&project, layer)?;
    let expected = process_context::render(&project, layer, &pads, false, windows.as_ref())
        .context("failed to render expected native board soldermask layer as RS-274X")?;
    let actual = std::fs::read_to_string(gerber_path)
        .with_context(|| format!("failed to read {}", gerber_path.display()))?;

    Ok(NativeProjectGerberSoldermaskValidationView {
        action: "validate_gerber_soldermask_layer".to_string(),
        project_root: project.root.display().to_string(),
        board_path: project.board_path.display().to_string(),
        gerber_path: gerber_path.display().to_string(),
        layer,
        source_copper_layer,
        matches_expected: actual == expected,
        expected_bytes: expected.len(),
        actual_bytes: actual.len(),
        pad_count: pads.len()
            + process_context::flash_count(
                windows.as_ref(),
                eda_engine::export::ProcessFlashKind::Pad,
            ),
        mask_opening_count: process_context::flash_count(
            windows.as_ref(),
            eda_engine::export::ProcessFlashKind::MaskOpening,
        ),
    })
}

pub(crate) fn validate_native_project_gerber_silkscreen_layer(
    root: &Path,
    layer: i32,
    gerber_path: &Path,
) -> Result<NativeProjectGerberSilkscreenValidationView> {
    let project = crate::commands::gerber::artwork::load_output_board(root)?;
    let component_text_count = count_native_component_silkscreen_texts(&project.board, layer);
    let component_line_count = count_native_component_silkscreen_lines(&project.board, layer);
    let (artwork, component_arc_count, component_circle_count) =
        super::artwork::silkscreen_artwork(&project, layer)?;
    let component_polygon_count = count_native_component_silkscreen_polygons(&project.board, layer);
    let component_polyline_count =
        count_native_component_silkscreen_polylines(&project.board, layer);
    let (_silk_layer, texts, component_strokes) =
        resolve_native_project_silkscreen_context(&project, layer)?;

    let expected = render_rs274x_silkscreen_layer(layer, &texts, &component_strokes)
        .and_then(|base| eda_engine::export::append_rs274x_board_graphics(&base, layer, &artwork))
        .context("failed to render expected native board silkscreen layer as RS-274X")?;
    let actual = std::fs::read_to_string(gerber_path)
        .with_context(|| format!("failed to read {}", gerber_path.display()))?;

    Ok(NativeProjectGerberSilkscreenValidationView {
        action: "validate_gerber_silkscreen_layer".to_string(),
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
        text_count: texts.len().saturating_sub(component_text_count),
        component_text_count,
        component_stroke_count: component_line_count,
        component_arc_count,
        component_circle_count,
        component_polygon_count,
        component_polyline_count,
    })
}

pub(crate) fn validate_native_project_gerber_paste_layer(
    root: &Path,
    layer: i32,
    gerber_path: &Path,
) -> Result<NativeProjectGerberPasteValidationView> {
    let project = crate::commands::gerber::artwork::load_output_board(root)?;
    let (_paste_layer, source_copper_layer, pads, windows) =
        resolve_native_project_paste_context(&project, layer)?;
    let expected = process_context::render(&project, layer, &pads, true, windows.as_ref())
        .context("failed to render expected native board paste layer as RS-274X")?;
    let actual = std::fs::read_to_string(gerber_path)
        .with_context(|| format!("failed to read {}", gerber_path.display()))?;

    Ok(NativeProjectGerberPasteValidationView {
        action: "validate_gerber_paste_layer".to_string(),
        project_root: project.root.display().to_string(),
        board_path: project.board_path.display().to_string(),
        gerber_path: gerber_path.display().to_string(),
        layer,
        source_copper_layer,
        stencil_window_count: windows.as_ref().map_or(0, Vec::len),
        matches_expected: actual == expected,
        expected_bytes: expected.len(),
        actual_bytes: actual.len(),
        pad_count: pads.len(),
    })
}

pub(crate) fn compare_native_project_gerber_outline(
    root: &Path,
    gerber_path: &Path,
) -> Result<NativeProjectGerberOutlineComparisonView> {
    let project = crate::commands::gerber::artwork::load_output_board(root)?;
    let outline = native_outline_to_polygon(&project.board.outline);
    let actual_gerber = std::fs::read_to_string(gerber_path)
        .with_context(|| format!("failed to read {}", gerber_path.display()))?;
    let parsed = parse_rs274x_subset(&actual_gerber)
        .context("failed to parse Gerber outline for semantic comparison")?;

    let expected_entries = gerber_outline_expected_entries(&outline);
    let actual_entries = gerber_outline_actual_entries(&parsed);
    let (matched_count, missing_count, extra_count, matched, missing, extra) =
        compare_entry_views(expected_entries, actual_entries);

    Ok(NativeProjectGerberOutlineComparisonView {
        action: "compare_gerber_outline".to_string(),
        project_root: project.root.display().to_string(),
        board_path: project.board_path.display().to_string(),
        gerber_path: gerber_path.display().to_string(),
        expected_outline_count: 1,
        actual_geometry_count: parsed.geometries.len(),
        matched_count,
        missing_count,
        extra_count,
        matched,
        missing,
        extra,
    })
}

pub(crate) fn compare_native_project_gerber_copper_layer(
    root: &Path,
    layer: i32,
    gerber_path: &Path,
) -> Result<NativeProjectGerberCopperComparisonView> {
    let (project, model) = crate::commands::gerber::artwork::load_output_board_and_model(root)?;
    let context = resolve_native_project_copper_layer_context(&project, Some(&model), layer)?;
    let actual_gerber = std::fs::read_to_string(gerber_path)
        .with_context(|| format!("failed to read {}", gerber_path.display()))?;
    let mut parsed = parse_rs274x_subset(&actual_gerber)
        .context("failed to parse Gerber copper layer for semantic comparison")?;
    let (art_expected, art_actual) =
        super::artwork::separate_graphics(&mut parsed, layer, &context.graphics)?;

    let expected_pad_signatures = context
        .pads
        .iter()
        .map(|pad| {
            if let Some(region) = context.source_bound.polygon_region(pad, layer)? {
                return Ok(crate::commands::gerber::semantics::closed_region_signature(
                    &region,
                ));
            }
            Ok(crate::commands::gerber::semantics::process_signature(
                context.source_bound.flash(pad, layer)?,
                &pad.position,
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    let mut expected_entries = gerber_copper_expected_entries(
        &expected_pad_signatures,
        &context.tracks,
        &context.zones,
        &context.vias,
    );
    for pad in &context.pads {
        if let eda_engine::board::PadShape::Polygon(land) = &pad.shape
            && let Some(width) = land.stroke_width_nm.filter(|w| *w > 0)
            && let Some(region) = context.source_bound.polygon_region(pad, layer)?
        {
            let mut path = region.vertices;
            path.push(path[0]);
            let signature = super::semantics::render_stroke_geometry(width, &path);
            *expected_entries
                .entry(("pad_boundary".into(), signature))
                .or_default() += 1;
        }
    }
    let mut actual_entries = gerber_copper_actual_entries(&parsed, &expected_entries);
    super::artwork::include_graphics(&mut expected_entries, art_expected);
    super::artwork::include_graphics(&mut actual_entries, art_actual);
    let actual_pad_count = actual_entries
        .iter()
        .filter(|((kind, _), _)| kind == "pad")
        .map(|(_, count)| *count)
        .sum();
    let actual_via_count = actual_entries
        .iter()
        .filter(|((kind, _), _)| kind == "via")
        .map(|(_, count)| *count)
        .sum();
    let actual_zone_count = actual_entries
        .iter()
        .filter(|((kind, _), _)| kind == "zone")
        .map(|(_, count)| *count)
        .sum();
    let (matched_count, missing_count, extra_count, matched, missing, extra) =
        compare_entry_views(expected_entries, actual_entries);
    let actual_track_count = parsed
        .geometries
        .iter()
        .filter(|geometry| matches!(geometry, ParsedGerberGeometry::Stroke { .. }))
        .count();

    Ok(NativeProjectGerberCopperComparisonView {
        action: "compare_gerber_copper_layer".to_string(),
        project_root: project.root.display().to_string(),
        board_path: project.board_path.display().to_string(),
        gerber_path: gerber_path.display().to_string(),
        layer,
        expected_pad_count: context.pads.len(),
        actual_pad_count,
        expected_track_count: context.tracks.len(),
        actual_track_count,
        expected_zone_count: context.zones.len(),
        actual_zone_count,
        unfilled_zone_count: context.unfilled_zone_count,
        unfilled_zone_ids: context.unfilled_zone_ids,
        expected_via_count: context.vias.len(),
        actual_via_count,
        matched_count,
        missing_count,
        extra_count,
        matched,
        missing,
        extra,
    })
}

pub(crate) fn compare_native_project_gerber_soldermask_layer(
    root: &Path,
    layer: i32,
    gerber_path: &Path,
) -> Result<NativeProjectGerberSoldermaskComparisonView> {
    let project = crate::commands::gerber::artwork::load_output_board(root)?;
    let (_mask_layer, source_copper_layer, pads, windows) =
        resolve_native_project_mask_context(&project, layer)?;
    let actual_gerber = std::fs::read_to_string(gerber_path)
        .with_context(|| format!("failed to read {}", gerber_path.display()))?;
    let mut parsed = parse_rs274x_subset(&actual_gerber)
        .context("failed to parse Gerber soldermask layer for semantic comparison")?;
    let (art_expected, art_actual) = super::artwork::separate_graphics(
        &mut parsed,
        layer,
        &super::artwork::fabrication_graphics(&project, layer)?,
    )?;

    let pads = if windows.is_some() {
        pads
    } else {
        legacy_process_outlines(pads)
    };
    let mut expected_entries = process_context::expected(&pads, windows.as_ref())?;
    let mut actual_entries = gerber_soldermask_actual_entries(&parsed, &expected_entries);
    super::artwork::include_graphics(&mut expected_entries, art_expected);
    super::artwork::include_graphics(&mut actual_entries, art_actual);
    let actual_pad_count = actual_entries
        .iter()
        .filter(|((kind, _), _)| kind == "pad")
        .map(|(_, count)| count)
        .sum();
    let actual_mask_opening_count = actual_entries
        .iter()
        .filter(|((kind, _), _)| kind == "mask_opening")
        .map(|(_, count)| count)
        .sum();
    let (matched_count, missing_count, extra_count, matched, missing, extra) =
        compare_entry_views(expected_entries, actual_entries);

    Ok(NativeProjectGerberSoldermaskComparisonView {
        action: "compare_gerber_soldermask_layer".to_string(),
        project_root: project.root.display().to_string(),
        board_path: project.board_path.display().to_string(),
        gerber_path: gerber_path.display().to_string(),
        layer,
        source_copper_layer,
        expected_pad_count: pads.len()
            + process_context::flash_count(
                windows.as_ref(),
                eda_engine::export::ProcessFlashKind::Pad,
            ),
        actual_pad_count,
        matched_count,
        missing_count,
        extra_count,
        matched,
        missing,
        extra,
        expected_mask_opening_count: process_context::flash_count(
            windows.as_ref(),
            eda_engine::export::ProcessFlashKind::MaskOpening,
        ),
        actual_mask_opening_count,
    })
}

pub(crate) fn compare_native_project_gerber_silkscreen_layer(
    root: &Path,
    layer: i32,
    gerber_path: &Path,
) -> Result<NativeProjectGerberSilkscreenComparisonView> {
    let project = crate::commands::gerber::artwork::load_output_board(root)?;
    let component_text_count = count_native_component_silkscreen_texts(&project.board, layer);
    let component_line_count = count_native_component_silkscreen_lines(&project.board, layer);
    let (artwork, component_arc_count, component_circle_count) =
        super::artwork::silkscreen_artwork(&project, layer)?;
    let component_polygon_count = count_native_component_silkscreen_polygons(&project.board, layer);
    let component_polyline_count =
        count_native_component_silkscreen_polylines(&project.board, layer);
    let (_silk_layer, texts, component_strokes) =
        resolve_native_project_silkscreen_context(&project, layer)?;

    let expected_gerber = render_rs274x_silkscreen_layer(layer, &texts, &component_strokes)
        .and_then(|base| eda_engine::export::append_rs274x_board_graphics(&base, layer, &artwork))
        .context("failed to render expected native board silkscreen layer as RS-274X")?;
    let actual_gerber = std::fs::read_to_string(gerber_path)
        .with_context(|| format!("failed to read {}", gerber_path.display()))?;
    let expected_parsed = parse_rs274x_subset(&expected_gerber)
        .context("failed to parse expected Gerber silkscreen layer for semantic comparison")?;
    let actual_parsed = parse_rs274x_subset(&actual_gerber)
        .context("failed to parse Gerber silkscreen layer for semantic comparison")?;

    let expected_entries = gerber_silkscreen_expected_entries(&expected_parsed);
    let actual_entries = gerber_silkscreen_expected_entries(&actual_parsed);
    let (matched_count, missing_count, extra_count, matched, missing, extra) =
        compare_entry_views(expected_entries, actual_entries);

    Ok(NativeProjectGerberSilkscreenComparisonView {
        action: "compare_gerber_silkscreen_layer".to_string(),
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
        expected_text_count: texts.len().saturating_sub(component_text_count),
        expected_component_text_count: component_text_count,
        expected_component_stroke_count: component_line_count,
        expected_component_arc_count: component_arc_count,
        expected_component_circle_count: component_circle_count,
        expected_component_polygon_count: component_polygon_count,
        expected_component_polyline_count: component_polyline_count,
        actual_geometry_count: actual_parsed.geometries.len(),
        matched_count,
        missing_count,
        extra_count,
        matched,
        missing,
        extra,
    })
}

pub(crate) fn compare_native_project_gerber_paste_layer(
    root: &Path,
    layer: i32,
    gerber_path: &Path,
) -> Result<NativeProjectGerberPasteComparisonView> {
    let project = crate::commands::gerber::artwork::load_output_board(root)?;
    let (_paste_layer, source_copper_layer, pads, windows) =
        resolve_native_project_paste_context(&project, layer)?;
    let actual_gerber = std::fs::read_to_string(gerber_path)
        .with_context(|| format!("failed to read {}", gerber_path.display()))?;
    let mut parsed = parse_rs274x_subset(&actual_gerber)
        .context("failed to parse Gerber paste layer for semantic comparison")?;
    let (art_expected, art_actual) = super::artwork::separate_graphics(
        &mut parsed,
        layer,
        &super::artwork::fabrication_graphics(&project, layer)?,
    )?;

    let pads = if windows.is_some() {
        pads
    } else {
        legacy_process_outlines(pads)
    };
    let mut expected_entries = process_context::expected(&pads, windows.as_ref())?;
    let mut actual_entries = gerber_soldermask_actual_entries(&parsed, &expected_entries);
    super::artwork::include_graphics(&mut expected_entries, art_expected);
    super::artwork::include_graphics(&mut actual_entries, art_actual);
    let actual_pad_count = actual_entries
        .iter()
        .filter(|((kind, _), _)| kind == "pad")
        .map(|(_, count)| count)
        .sum();
    let actual_stencil_window_count = actual_entries
        .iter()
        .filter(|((kind, _), _)| kind == "stencil_window")
        .map(|(_, count)| count)
        .sum();
    let (matched_count, missing_count, extra_count, matched, missing, extra) =
        compare_entry_views(expected_entries, actual_entries);

    Ok(NativeProjectGerberPasteComparisonView {
        action: "compare_gerber_paste_layer".to_string(),
        project_root: project.root.display().to_string(),
        board_path: project.board_path.display().to_string(),
        gerber_path: gerber_path.display().to_string(),
        layer,
        source_copper_layer,
        expected_stencil_window_count: windows.as_ref().map_or(0, Vec::len),
        actual_stencil_window_count,
        expected_pad_count: pads.len(),
        actual_pad_count,
        matched_count,
        missing_count,
        extra_count,
        matched,
        missing,
        extra,
    })
}

// Pre-capability boards historically use the copper bounding aperture. Preserve
// that exchange behavior until the designer adopts explicit process authority.
fn legacy_process_outlines(mut pads: Vec<PlacedPad>) -> Vec<PlacedPad> {
    for pad in &mut pads {
        if matches!(
            pad.shape,
            eda_engine::board::PadShape::RoundRect | eda_engine::board::PadShape::Oval
        ) {
            pad.shape = eda_engine::board::PadShape::Rect;
        }
    }
    pads
}

/// Resolve every planned process adapter before any set artifact or journal mutation.
pub(crate) fn preflight_process_set(
    root: &Path,
    plan: &crate::NativeProjectGerberPlanView,
) -> Result<()> {
    let (project, model) = crate::commands::gerber::artwork::load_output_board_and_model(root)?;
    if !project.board.component_footprint_sources.is_empty()
        || project
            .board
            .graphics
            .values()
            .any(|g| g.artwork_origin.is_some())
    {
        let artwork = super::artwork::board_artwork(&project, true, None)?;
        let base = render_rs274x_silkscreen_layer(0, &[], &[])?;
        for layer in artwork
            .iter()
            .filter(|g| !project.board.graphics.contains_key(&g.uuid) || g.artwork_origin.is_some())
            .map(|g| g.layer)
            .collect::<BTreeSet<_>>()
        {
            anyhow::ensure!(
                plan.artifacts.iter().any(|a| a.layer_id == Some(layer)),
                "footprint drawing layer {layer} is absent from the fabrication set"
            );
            eda_engine::export::append_rs274x_board_graphics(&base, layer, &artwork)?;
        }
    }
    for artifact in &plan.artifacts {
        match (artifact.kind.as_str(), artifact.layer_id) {
            ("copper", Some(layer)) => {
                let copper =
                    resolve_native_project_copper_layer_context(&project, Some(&model), layer)?;
                command_project_gerber_copper_projection::render_copper_context(layer, &copper)?;
            }
            ("soldermask", Some(layer)) => {
                resolve_native_project_mask_context(&project, layer)?;
            }
            ("paste", Some(layer)) => {
                resolve_native_project_paste_context(&project, layer)?;
            }
            _ => {}
        }
    }
    Ok(())
}
