use crate::*;
use std::collections::BTreeMap;
use std::path::Path;

use crate::{
    LoadedNativeProject, NativeProjectDrillComparisonView, NativeProjectDrillExportView,
    NativeProjectDrillHoleClassBucketView, NativeProjectDrillHoleClassReportView,
    NativeProjectDrillInspectionRowView, NativeProjectDrillInspectionView,
    NativeProjectDrillValidationView, NativeProjectExcellonDrillComparisonView,
    NativeProjectExcellonDrillExportView, NativeProjectExcellonDrillHitDriftView,
    NativeProjectExcellonDrillInspectionView, NativeProjectExcellonDrillToolView,
    NativeProjectExcellonDrillValidationView, classify_via_hole_class, csv_escape, render_mm_6,
};
use anyhow::{Context, Result, bail};
use eda_engine::board::{StackupLayer, StackupLayerType, Via};
use eda_engine::export::{DrillHit, render_excellon_hits};
use eda_engine::ir::geometry::Point;
use uuid::Uuid;
#[path = "component_hits.rs"]
mod component_hits;
use component_hits::query_native_project_component_drill_hits;
#[path = "csv.rs"]
mod command_project_drill_csv;
#[path = "panel.rs"]
mod command_project_drill_panel;
#[path = "projection.rs"]
mod command_project_drill_projection;
use command_project_drill_csv::{
    csv_drill_row_from_via, parse_native_project_drill_csv, parse_native_project_drill_csv_rows,
};
pub(crate) use command_project_drill_panel::{
    export_native_project_panel_drill, render_expected_native_project_panel_drill_csv,
    render_expected_native_project_panel_excellon_drill,
};
pub(crate) use command_project_drill_projection::{DeclaredNcFile, declared_nc_files};
use command_project_drill_projection::{
    render_native_project_excellon_drill_projection,
    render_native_project_excellon_drill_projection_from_hits,
};

pub(crate) fn export_native_project_drill(
    root: &Path,
    output_path: &Path,
) -> Result<NativeProjectDrillExportView> {
    let project = crate::commands::gerber::artwork::load_output_board(root)?;
    let vias = sorted_native_project_board_vias(&project)?;
    write_native_project_drill_csv(output_path, &vias)?;
    Ok(NativeProjectDrillExportView {
        action: "export_drill".to_string(),
        production_classification: "manual_debug_export".to_string(),
        project_root: project.root.display().to_string(),
        drill_path: output_path.display().to_string(),
        rows: vias.len(),
    })
}

pub(crate) fn validate_native_project_drill(
    root: &Path,
    drill_path: &Path,
) -> Result<NativeProjectDrillValidationView> {
    let project = crate::commands::gerber::artwork::load_output_board(root)?;
    let vias = sorted_native_project_board_vias(&project)?;
    let expected = render_native_project_drill_csv(&vias);
    let actual = std::fs::read_to_string(drill_path)
        .with_context(|| format!("failed to read {}", drill_path.display()))?;

    Ok(NativeProjectDrillValidationView {
        action: "validate_drill".to_string(),
        project_root: project.root.display().to_string(),
        drill_path: drill_path.display().to_string(),
        matches_expected: actual == expected,
        expected_bytes: expected.len(),
        actual_bytes: actual.len(),
        rows: vias.len(),
    })
}
pub(crate) fn compare_native_project_drill(
    root: &Path,
    drill_path: &Path,
) -> Result<NativeProjectDrillComparisonView> {
    let project = crate::commands::gerber::artwork::load_output_board(root)?;
    let expected = sorted_native_project_board_vias(&project)?
        .into_iter()
        .map(csv_drill_row_from_via)
        .collect::<BTreeMap<_, _>>();
    let actual = parse_native_project_drill_csv(drill_path)?;

    let matched = expected
        .iter()
        .filter_map(|(via_uuid, expected_row)| {
            actual
                .get(via_uuid)
                .filter(|actual_row| *actual_row == expected_row)
                .map(|_| via_uuid.to_string())
        })
        .collect::<Vec<_>>();
    let missing = expected
        .keys()
        .filter(|via_uuid| !actual.contains_key(*via_uuid))
        .map(Uuid::to_string)
        .collect::<Vec<_>>();
    let extra = actual
        .keys()
        .filter(|via_uuid| !expected.contains_key(*via_uuid))
        .map(Uuid::to_string)
        .collect::<Vec<_>>();
    let drift = expected
        .iter()
        .filter_map(|(via_uuid, expected_row)| {
            actual.get(via_uuid).and_then(|actual_row| {
                if actual_row == expected_row {
                    None
                } else {
                    Some(via_uuid.to_string())
                }
            })
        })
        .collect::<Vec<_>>();

    Ok(NativeProjectDrillComparisonView {
        action: "compare_drill".to_string(),
        project_root: project.root.display().to_string(),
        drill_path: drill_path.display().to_string(),
        expected_row_count: expected.len(),
        actual_row_count: actual.len(),
        matched_count: matched.len(),
        missing_count: missing.len(),
        extra_count: extra.len(),
        drift_count: drift.len(),
        matched,
        missing,
        extra,
        drift,
    })
}

pub(crate) fn inspect_native_project_drill(
    drill_path: &Path,
) -> Result<NativeProjectDrillInspectionView> {
    let rows = parse_native_project_drill_csv_rows(drill_path)?
        .into_iter()
        .map(|(via_uuid, row)| NativeProjectDrillInspectionRowView {
            via_uuid: via_uuid.to_string(),
            net_uuid: row.net_uuid.to_string(),
            x_nm: row.x_nm,
            y_nm: row.y_nm,
            drill_nm: row.drill_nm,
            diameter_nm: row.diameter_nm,
            from_layer: row.from_layer,
            to_layer: row.to_layer,
        })
        .collect::<Vec<_>>();
    Ok(NativeProjectDrillInspectionView {
        action: "inspect_drill".to_string(),
        drill_path: drill_path.display().to_string(),
        row_count: rows.len(),
        rows,
    })
}

pub(crate) fn export_native_project_excellon_drill(
    root: &Path,
    output_path: &Path,
) -> Result<NativeProjectExcellonDrillExportView> {
    let projection = render_native_project_excellon_drill_projection(root)?;
    write_native_project_excellon_drill(output_path, &projection.excellon)?;
    Ok(NativeProjectExcellonDrillExportView {
        action: "export_excellon_drill".to_string(),
        production_classification: "manual_debug_export".to_string(),
        project_root: projection.project_root,
        board_path: projection.board_path,
        drill_path: output_path.display().to_string(),
        via_count: projection.via_count,
        component_pad_count: projection.component_pad_count,
        hit_count: projection.hit_count,
        tool_count: projection.tool_count,
        tools: projection.tools,
        production_projection: projection.production_projection,
    })
}

pub(crate) fn validate_native_project_excellon_drill(
    root: &Path,
    drill_path: &Path,
) -> Result<NativeProjectExcellonDrillValidationView> {
    let projection = render_native_project_excellon_drill_projection(root)?;
    let actual = std::fs::read_to_string(drill_path)
        .with_context(|| format!("failed to read {}", drill_path.display()))?;

    Ok(NativeProjectExcellonDrillValidationView {
        action: "validate_excellon_drill".to_string(),
        project_root: projection.project_root,
        board_path: projection.board_path,
        drill_path: drill_path.display().to_string(),
        matches_expected: actual == projection.excellon,
        expected_bytes: projection.excellon.len(),
        actual_bytes: actual.len(),
        via_count: projection.via_count,
        component_pad_count: projection.component_pad_count,
        hit_count: projection.hit_count,
        tool_count: projection.tool_count,
        tools: projection.tools,
        production_projection: projection.production_projection,
    })
}

#[path = "nc_inspection.rs"]
mod nc_inspection;
pub(crate) use nc_inspection::{
    compare_native_project_excellon_drill, inspect_excellon_contents, inspect_excellon_drill,
};

pub(crate) fn report_native_project_drill_hole_classes(
    root: &Path,
) -> Result<NativeProjectDrillHoleClassReportView> {
    let (project, model) = crate::commands::gerber::artwork::load_output_board_and_model(root)?;
    let drill_hits = query_native_project_drill_hits(&project, &model)?;
    let copper_layers = native_project_copper_layers(&project)?;
    let top_copper = copper_layers.first().copied();
    let bottom_copper = copper_layers.last().copied();

    let mut grouped = BTreeMap::<(String, i32, i32, Option<bool>), Vec<NativeDrillHit>>::new();
    for hit in drill_hits.iter().cloned() {
        let ends = |layer| {
            copper_layers
                .iter()
                .position(|id| *id == layer)
                .with_context(|| {
                    format!("drill {} references missing copper layer {layer}", hit.uuid)
                })
        };
        let (a, b) = (ends(hit.from_layer)?, ends(hit.to_layer)?);
        let (start, end) = (copper_layers[a.min(b)], copper_layers[a.max(b)]);
        let class = classify_via_hole_class(start, end, top_copper, bottom_copper);
        grouped
            .entry((class, start, end, hit.plated))
            .or_default()
            .push(hit);
    }

    let classes = grouped
        .into_iter()
        .map(|((class, from_layer, to_layer, plated), hits)| {
            let (via_count, component_pad_count) = drill_hit_counts(&hits);
            let tools = build_excellon_tool_views_for_drill_hits(&hits);
            NativeProjectDrillHoleClassBucketView {
                plated,
                class,
                from_layer,
                to_layer,
                via_count,
                component_pad_count,
                hit_count: hits.len(),
                tool_count: tools.len(),
                tools,
            }
        })
        .collect::<Vec<_>>();

    Ok(NativeProjectDrillHoleClassReportView {
        action: "report_drill_hole_classes".to_string(),
        project_root: project.root.display().to_string(),
        board_path: project.board_path.display().to_string(),
        copper_layer_count: copper_layers.len(),
        via_count: drill_hits
            .iter()
            .filter(|hit| matches!(hit.kind, NativeDrillHitKind::Via))
            .count(),
        component_pad_count: drill_hits
            .iter()
            .filter(|hit| matches!(hit.kind, NativeDrillHitKind::ComponentPad))
            .count(),
        hit_count: drill_hits.len(),
        class_count: classes.len(),
        classes,
    })
}

#[derive(Debug, Clone)]
enum NativeDrillHitKind {
    Via,
    ComponentPad,
    MountingHole,
}

#[derive(Debug, Clone)]
pub(super) struct NativeDrillHit {
    kind: NativeDrillHitKind,
    uuid: Uuid,
    plated: Option<bool>,
    position: Point,
    slot_end: Option<Point>,
    drill_nm: i64,
    from_layer: i32,
    to_layer: i32,
}

pub(super) fn query_native_project_drill_hits(
    project: &LoadedNativeProject,
    model: &eda_engine::substrate::DesignModel,
) -> Result<Vec<NativeDrillHit>> {
    let mut hits = sorted_native_project_board_vias(project)?
        .into_iter()
        .map(|via| NativeDrillHit {
            kind: NativeDrillHitKind::Via,
            uuid: via.uuid,
            plated: Some(true),
            position: via.position,
            slot_end: None,
            drill_nm: via.drill,
            from_layer: via.from_layer,
            to_layer: via.to_layer,
        })
        .collect::<Vec<_>>();
    hits.extend(query_native_project_component_drill_hits(project, model)?);
    hits.extend(component_hits::mounting_hole_hits(project)?);
    hits.sort_by(|a, b| {
        a.drill_nm
            .cmp(&b.drill_nm)
            .then_with(|| a.position.x.cmp(&b.position.x))
            .then_with(|| a.position.y.cmp(&b.position.y))
            .then_with(|| a.from_layer.cmp(&b.from_layer))
            .then_with(|| a.to_layer.cmp(&b.to_layer))
            .then_with(|| a.uuid.cmp(&b.uuid))
    });
    Ok(hits)
}

fn native_project_copper_layers(project: &LoadedNativeProject) -> Result<Vec<i32>> {
    Ok(project
        .board
        .stackup
        .layers
        .iter()
        .cloned()
        .map(|value| {
            serde_json::from_value::<StackupLayer>(value)
                .context("failed to parse board stackup layer")
        })
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .filter(|layer| matches!(layer.layer_type, StackupLayerType::Copper))
        .map(|layer| layer.id)
        .collect())
}

pub(crate) fn render_expected_native_project_drill_csv(root: &Path) -> Result<String> {
    let project = crate::commands::gerber::artwork::load_output_board(root)?;
    let vias = sorted_native_project_board_vias(&project)?;
    Ok(render_native_project_drill_csv(&vias))
}

pub(super) fn sorted_native_project_board_vias(project: &LoadedNativeProject) -> Result<Vec<Via>> {
    let mut vias = project
        .board
        .vias
        .values()
        .cloned()
        .map(|value| serde_json::from_value(value).context("failed to parse board via"))
        .collect::<Result<Vec<Via>>>()?;
    vias.sort_by(|a, b| {
        a.position
            .x
            .cmp(&b.position.x)
            .then_with(|| a.position.y.cmp(&b.position.y))
            .then_with(|| a.uuid.cmp(&b.uuid))
    });
    Ok(vias)
}

pub(super) fn panel_instances_for_project_board_base<'a>(
    project: &LoadedNativeProject,
    panel_projection: &'a eda_engine::substrate::PanelProjection,
) -> Result<Vec<&'a eda_engine::substrate::PanelBoardInstance>> {
    let instances = panel_projection
        .board_instances
        .iter()
        .filter(|instance| instance.board == project.board.uuid)
        .collect::<Vec<_>>();
    if instances.is_empty() {
        bail!(
            "panel projection {} does not reference board {}",
            panel_projection.id,
            project.board.uuid
        );
    }
    Ok(instances)
}

pub(super) fn render_native_project_drill_csv(vias: &[Via]) -> String {
    let mut csv =
        String::from("via_uuid,net_uuid,x_nm,y_nm,drill_nm,diameter_nm,from_layer,to_layer\n");
    for via in vias {
        let row = [
            csv_escape(&via.uuid.to_string()),
            csv_escape(&via.net.to_string()),
            via.position.x.to_string(),
            via.position.y.to_string(),
            via.drill.to_string(),
            via.diameter.to_string(),
            via.from_layer.to_string(),
            via.to_layer.to_string(),
        ]
        .join(",");
        csv.push_str(&row);
        csv.push('\n');
    }
    csv
}

pub(super) fn write_native_project_drill_csv(output_path: &Path, vias: &[Via]) -> Result<()> {
    let csv = render_native_project_drill_csv(vias);
    std::fs::write(output_path, csv)
        .with_context(|| format!("failed to write {}", output_path.display()))
}

pub(super) fn write_native_project_excellon_drill(
    output_path: &Path,
    excellon: &str,
) -> Result<()> {
    std::fs::write(output_path, excellon)
        .with_context(|| format!("failed to write {}", output_path.display()))
}

fn drill_hit_counts(hits: &[NativeDrillHit]) -> (usize, usize) {
    let via_count = hits
        .iter()
        .filter(|hit| matches!(hit.kind, NativeDrillHitKind::Via))
        .count();
    let component_pad_count = hits
        .iter()
        .filter(|hit| matches!(hit.kind, NativeDrillHitKind::ComponentPad))
        .count();
    (via_count, component_pad_count)
}

fn build_excellon_tool_views_for_drill_hits(
    hits: &[NativeDrillHit],
) -> Vec<NativeProjectExcellonDrillToolView> {
    let mut grouped = BTreeMap::<i64, usize>::new();
    for hit in hits {
        *grouped.entry(hit.drill_nm).or_default() += 1;
    }
    grouped
        .into_iter()
        .enumerate()
        .map(
            |(idx, (drill_nm, hits))| NativeProjectExcellonDrillToolView {
                tool: format!("T{:02}", idx + 1),
                diameter_mm: render_mm_6(drill_nm),
                hits,
            },
        )
        .collect()
}

fn render_excellon_for_drill_hits(
    hits: &[NativeDrillHit],
) -> Result<String, eda_engine::export::ExportError> {
    render_excellon_hits(hits.iter().map(|hit| DrillHit {
        id: hit.uuid,
        position: hit.position,
        slot_end: hit.slot_end,
        diameter: hit.drill_nm,
    }))
}

impl ExportDrillArgs {
    pub(crate) fn run(self, format: &OutputFormat) -> Result<(String, i32)> {
        let Self { path, out } = self;
        let report = export_native_project_drill(&path, &out)?;
        let output = render_report(format, &report, render_native_project_drill_export_text);
        Ok((output, 0))
    }
}

impl ValidateDrillArgs {
    pub(crate) fn run(self, format: &OutputFormat) -> Result<(String, i32)> {
        let Self { path, drill } = self;
        let report = validate_native_project_drill(&path, &drill)?;
        let output = render_report(format, &report, render_native_project_drill_validation_text);
        let exit_code = if report.matches_expected { 0 } else { 1 };
        Ok((output, exit_code))
    }
}

impl CompareDrillArgs {
    pub(crate) fn run(self, format: &OutputFormat) -> Result<(String, i32)> {
        let Self { path, drill } = self;
        let report = compare_native_project_drill(&path, &drill)?;
        let output = render_report(format, &report, render_native_project_drill_comparison_text);
        Ok((output, 0))
    }
}

impl ExportExcellonDrillArgs {
    pub(crate) fn run(self, format: &OutputFormat) -> Result<(String, i32)> {
        let Self { path, out } = self;
        let report = export_native_project_excellon_drill(&path, &out)?;
        let output = render_report(
            format,
            &report,
            render_native_project_excellon_drill_export_text,
        );
        Ok((output, 0))
    }
}

impl InspectDrillArgs {
    pub(crate) fn run(self, format: &OutputFormat) -> Result<(String, i32)> {
        let Self { path } = self;
        let report = inspect_native_project_drill(&path)?;
        let output = render_report(format, &report, render_native_project_drill_inspection_text);
        Ok((output, 0))
    }
}

impl CompareExcellonDrillArgs {
    pub(crate) fn run(self, format: &OutputFormat) -> Result<(String, i32)> {
        let Self { path, drill } = self;
        let report = compare_native_project_excellon_drill(&path, &drill)?;
        let output = render_report(
            format,
            &report,
            render_native_project_excellon_drill_comparison_text,
        );
        Ok((output, 0))
    }
}

impl ValidateExcellonDrillArgs {
    pub(crate) fn run(self, format: &OutputFormat) -> Result<(String, i32)> {
        let Self { path, drill } = self;
        let report = validate_native_project_excellon_drill(&path, &drill)?;
        let output = render_report(
            format,
            &report,
            render_native_project_excellon_drill_validation_text,
        );
        let exit_code = if report.matches_expected { 0 } else { 1 };
        Ok((output, exit_code))
    }
}

impl ReportDrillHoleClassesArgs {
    pub(crate) fn run(self, format: &OutputFormat) -> Result<(String, i32)> {
        let Self { path } = self;
        let report = report_native_project_drill_hole_classes(&path)?;
        let output = render_report(
            format,
            &report,
            render_native_project_drill_hole_class_report_text,
        );
        Ok((output, 0))
    }
}

impl ProjectInspectExcellonDrillArgs {
    pub(crate) fn run(self, format: &OutputFormat) -> Result<(String, i32)> {
        let Self { path } = self;
        let report = inspect_excellon_drill(&path)?;
        let output = render_report(
            format,
            &report,
            render_native_project_excellon_drill_inspection_text,
        );
        Ok((output, 0))
    }
}
