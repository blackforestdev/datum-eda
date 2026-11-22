use super::*;
use crate::NativeProjectProductionProjectionView;
use eda_engine::import::ids_sidecar::compute_source_hash_bytes;

pub(super) struct NativeExcellonDrillProjection {
    pub(super) project_root: String,
    pub(super) board_path: String,
    pub(super) excellon: String,
    pub(super) via_count: usize,
    pub(super) component_pad_count: usize,
    pub(super) hit_count: usize,
    pub(super) tool_count: usize,
    pub(super) tools: Vec<NativeProjectExcellonDrillToolView>,
    pub(super) production_projection: NativeProjectProductionProjectionView,
}

#[derive(Debug, Clone)]
pub(crate) struct DeclaredNcFile {
    pub(crate) kind: &'static str,
    pub(crate) filename: String,
    bytes: String,
    report: NativeProjectExcellonDrillExportView,
}

impl DeclaredNcFile {
    pub(crate) fn model_revision(&self) -> &str {
        &self.report.production_projection.model_revision
    }

    pub(crate) fn write(&self, output_dir: &Path) -> Result<NativeProjectExcellonDrillExportView> {
        let path = output_dir.join(&self.filename);
        write_native_project_excellon_drill(&path, &self.bytes)?;
        let mut report = self.report.clone();
        report.drill_path = path.display().to_string();
        Ok(report)
    }

    pub(crate) fn matches(&self, file: &Path) -> Result<bool> {
        Ok(std::fs::read(file)? == self.bytes.as_bytes())
    }
}

pub(crate) fn declared_nc_files(
    root: &Path,
    prefix: &str,
    panel: Option<&eda_engine::substrate::PanelProjection>,
) -> Result<Vec<DeclaredNcFile>> {
    let (project, model) = crate::commands::gerber::artwork::load_output_board_and_model(root)?;
    let hits = if let Some(panel) = panel {
        command_project_drill_panel::panel_native_project_drill_hits(&project, &model, panel)?
    } else {
        query_native_project_drill_hits(&project, &model)?
    };
    let classified = hits
        .iter()
        .any(|h| matches!(h.kind, NativeDrillHitKind::MountingHole))
        || project
            .board
            .component_pads
            .values()
            .flatten()
            .any(|p| p.source_binding.is_some() && p.drill_nm.is_some_and(|d| d > 0));
    let mut groups = Vec::new();
    if classified {
        if hits.iter().any(|h| h.plated.is_none()) {
            bail!("unknown source plating prevents classified manufacturing drill output");
        }
        let (plated, non_plated): (Vec<_>, Vec<_>) =
            hits.into_iter().partition(|h| h.plated == Some(true));
        if !plated.is_empty() {
            groups.push(("excellon_pth", "PTH", plated));
        }
        if !non_plated.is_empty() {
            groups.push(("excellon_npth", "NPTH", non_plated));
        }
    } else {
        groups.push(("excellon_drill", "drill", hits));
    }
    groups
        .into_iter()
        .map(|(kind, suffix, hits)| {
            let projection_kind = if panel.is_some() {
                format!("panel_{kind}")
            } else {
                kind.to_owned()
            };
            let contract = format!("datum.production_projection.{projection_kind}.v1");
            let p = render_native_project_excellon_drill_projection_from_hits(
                &project,
                &model,
                &hits,
                &projection_kind,
                &contract,
            )?;
            Ok(DeclaredNcFile {
                kind,
                filename: format!("{prefix}-{suffix}.drl"),
                bytes: p.excellon,
                report: NativeProjectExcellonDrillExportView {
                    action: "export_excellon_drill".to_owned(),
                    production_classification: if panel.is_some() {
                        "panel_projection_export"
                    } else {
                        "manual_debug_export"
                    }
                    .to_owned(),
                    project_root: p.project_root,
                    board_path: p.board_path,
                    drill_path: String::new(),
                    via_count: p.via_count,
                    component_pad_count: p.component_pad_count,
                    hit_count: p.hit_count,
                    tool_count: p.tool_count,
                    tools: p.tools,
                    production_projection: p.production_projection,
                },
            })
        })
        .collect()
}

fn production_projection_view(
    projection_kind: &str,
    projection_contract: &str,
    model_revision: String,
    bytes: &[u8],
) -> NativeProjectProductionProjectionView {
    NativeProjectProductionProjectionView {
        projection_kind: projection_kind.to_string(),
        projection_contract: projection_contract.to_string(),
        model_revision,
        byte_count: bytes.len(),
        sha256: compute_source_hash_bytes(bytes),
    }
}

pub(super) fn render_native_project_excellon_drill_projection(
    root: &Path,
) -> Result<NativeExcellonDrillProjection> {
    let (project, model) = crate::commands::gerber::artwork::load_output_board_and_model(root)?;
    let drill_hits = query_native_project_drill_hits(&project, &model)?;
    render_native_project_excellon_drill_projection_from_hits(
        &project,
        &model,
        &drill_hits,
        "excellon_drill",
        "datum.production_projection.excellon_drill.v1",
    )
}

pub(super) fn render_native_project_excellon_drill_projection_from_hits(
    project: &LoadedNativeProject,
    model: &eda_engine::substrate::DesignModel,
    drill_hits: &[NativeDrillHit],
    projection_kind: &str,
    projection_contract: &str,
) -> Result<NativeExcellonDrillProjection> {
    if drill_hits.iter().any(|hit| hit.plated == Some(false))
        && drill_hits.iter().any(|hit| hit.plated != Some(false))
    {
        bail!(
            "single-file NC output cannot combine non-plated holes with plated or unclassified holes"
        );
    }
    let (via_count, component_pad_count) = drill_hit_counts(drill_hits);
    let tools = build_excellon_tool_views_for_drill_hits(drill_hits);
    let tool_count = tools.len();
    let mut excellon = render_excellon_for_drill_hits(drill_hits)
        .context("failed to render native board drill hits as Excellon drill")?;
    let plating = if !drill_hits.is_empty() && drill_hits.iter().all(|h| h.plated == Some(false)) {
        Some("NON_PLATED")
    } else if projection_kind.ends_with("_pth")
        || (!drill_hits.is_empty()
            && drill_hits.iter().all(|h| h.plated == Some(true))
            && project
                .board
                .component_pads
                .values()
                .flatten()
                .any(|p| p.source_binding.is_some() && p.drill_nm.is_some_and(|d| d > 0)))
    {
        Some("PLATED")
    } else {
        None
    };
    if let Some(class) = plating {
        excellon.insert_str(4, &format!(";TYPE={class}\n"));
    }
    let production_projection = production_projection_view(
        projection_kind,
        projection_contract,
        model.model_revision.0.clone(),
        excellon.as_bytes(),
    );
    Ok(NativeExcellonDrillProjection {
        project_root: project.root.display().to_string(),
        board_path: project.board_path.display().to_string(),
        excellon,
        via_count,
        component_pad_count,
        hit_count: drill_hits.len(),
        tool_count,
        tools,
        production_projection,
    })
}
