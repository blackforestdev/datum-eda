use std::path::Path;

use anyhow::{Result, bail};
use eda_engine::board::Via;
use eda_engine::substrate::{PanelBoardInstance, PanelProjection};

use super::{
    LoadedNativeProject, NativeDrillHit, NativeProjectDrillExportView,
    panel_instances_for_project_board_base, query_native_project_drill_hits,
    render_native_project_drill_csv, render_native_project_excellon_drill_projection_from_hits,
    sorted_native_project_board_vias, write_native_project_drill_csv,
};

pub(crate) fn export_native_project_panel_drill(
    root: &Path,
    output_path: &Path,
    panel_projection: &PanelProjection,
) -> Result<NativeProjectDrillExportView> {
    let project = crate::commands::gerber::artwork::load_output_board(root)?;
    let vias = panel_native_project_board_vias(&project, panel_projection)?;
    write_native_project_drill_csv(output_path, &vias)?;
    Ok(NativeProjectDrillExportView {
        action: "export_drill".to_string(),
        production_classification: "panel_projection_export".to_string(),
        project_root: project.root.display().to_string(),
        drill_path: output_path.display().to_string(),
        rows: vias.len(),
    })
}

pub(crate) fn render_expected_native_project_panel_drill_csv(
    root: &Path,
    panel_projection: &PanelProjection,
) -> Result<String> {
    let project = crate::commands::gerber::artwork::load_output_board(root)?;
    let vias = panel_native_project_board_vias(&project, panel_projection)?;
    Ok(render_native_project_drill_csv(&vias))
}

pub(crate) fn render_expected_native_project_panel_excellon_drill(
    root: &Path,
    panel_projection: &PanelProjection,
) -> Result<String> {
    let (project, model) = crate::commands::gerber::artwork::load_output_board_and_model(root)?;
    let drill_hits = panel_native_project_drill_hits(&project, &model, panel_projection)?;
    Ok(render_native_project_excellon_drill_projection_from_hits(
        &project,
        &model,
        &drill_hits,
        "panel_excellon_drill",
        "datum.production_projection.panel_excellon_drill.v1",
    )?
    .excellon)
}

pub(super) fn panel_native_project_drill_hits(
    project: &LoadedNativeProject,
    model: &eda_engine::substrate::DesignModel,
    panel_projection: &PanelProjection,
) -> Result<Vec<NativeDrillHit>> {
    if model.panel_projections.get(&panel_projection.id) != Some(panel_projection) {
        bail!("panel drilling projection changed before export");
    }
    let base_hits = query_native_project_drill_hits(project, model)?;
    let mut hits = Vec::new();
    for instance in panel_instances_for_project_board(project, panel_projection)? {
        for hit in &base_hits {
            let mut hit = hit.clone();
            for point in std::iter::once(&mut hit.position).chain(hit.slot_end.as_mut()) {
                point.x = point
                    .x
                    .checked_add(instance.x_nm)
                    .ok_or_else(|| anyhow::anyhow!("panel drill X overflow"))?;
                point.y = point
                    .y
                    .checked_add(instance.y_nm)
                    .ok_or_else(|| anyhow::anyhow!("panel drill Y overflow"))?;
            }
            hits.push(hit);
        }
    }
    Ok(hits)
}

fn panel_native_project_board_vias(
    project: &LoadedNativeProject,
    panel_projection: &PanelProjection,
) -> Result<Vec<Via>> {
    let base_vias = sorted_native_project_board_vias(project)?;
    let mut vias = Vec::new();
    for instance in panel_instances_for_project_board(project, panel_projection)? {
        for via in &base_vias {
            let mut via = via.clone();
            via.position.x += instance.x_nm;
            via.position.y += instance.y_nm;
            vias.push(via);
        }
    }
    Ok(vias)
}

fn panel_instances_for_project_board<'a>(
    project: &LoadedNativeProject,
    panel_projection: &'a PanelProjection,
) -> Result<Vec<&'a PanelBoardInstance>> {
    let instances = panel_instances_for_project_board_base(project, panel_projection)?;
    for instance in &instances {
        if instance.rotation_deg != 0 {
            bail!(
                "panel projection {} has board instance rotation {}; panel drill export currently supports translation-only instances",
                panel_projection.id,
                instance.rotation_deg
            );
        }
    }
    Ok(instances)
}
