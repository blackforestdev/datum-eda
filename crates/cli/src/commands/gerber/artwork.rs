use super::*;
use eda_engine::board::graphics::BoardGraphic;

pub(super) fn board_artwork(
    project: &LoadedNativeProject,
    require_fabrication: bool,
    selected_layer: Option<i32>,
) -> Result<Vec<eda_engine::board::graphics::BoardGraphic>> {
    let mut graphics = project.board.graphics.clone();
    let mut unavailable = Vec::new();
    if !project.board.component_footprint_sources.is_empty() {
        let stackup: eda_engine::board::Stackup =
            serde_json::from_value(serde_json::to_value(&project.board.stackup)?)?;
        for (id, raw) in &project.board.component_footprint_sources {
            let mut footprint: eda_engine::pool::Footprint = serde_json::from_value(raw.clone())?;
            footprint.drawings.retain(|d| {
                eda_engine::pool::footprint_annotation::emits(
                    d.render_intent,
                    d.emit_to_fabrication,
                )
            });
            let drawings = &footprint.drawings;
            let source = project
                .board
                .packages
                .get(id)
                .context("footprint artwork has no placement")?;
            let package = serde_json::from_value(source.clone())?;
            let projection =
                eda_engine::pool::placed_footprint_drawings(drawings, &package, &stackup)?;
            for finding in projection.unavailable {
                if selected_layer.is_some_and(|id| {
                    !stackup
                        .layers
                        .iter()
                        .any(|l| l.id == id && l.artwork_function() == Some(finding.role))
                }) {
                    continue;
                }
                unavailable.push(format!("placement {id}: {}", finding.message()));
            }
            if require_fabrication && !projection.unassigned_mechanical.is_empty() {
                unavailable.push(format!(
                    "placement {id} has mechanical drawings without their named layers: {:?}",
                    projection.unassigned_mechanical
                ));
            }
            for graphic in projection.graphics {
                if graphics.insert(graphic.uuid, graphic).is_some() {
                    bail!("duplicate placed footprint drawing identity");
                }
            }
        }
    }
    if !unavailable.is_empty() && require_fabrication {
        bail!("{}", unavailable.join("\n"));
    }
    Ok(graphics.into_values().collect())
}

pub(super) fn silkscreen_artwork(
    project: &LoadedNativeProject,
    layer: i32,
) -> Result<(Vec<BoardGraphic>, usize, usize)> {
    let artwork = board_artwork(project, false, Some(layer))?;
    let placed = artwork
        .iter()
        .filter(|g| g.layer == layer && !project.board.graphics.contains_key(&g.uuid));
    let component_arc_count = count_native_component_silkscreen_arcs(&project.board, layer)
        + placed
            .clone()
            .filter(|g| {
                matches!(
                    g.geometry,
                    eda_engine::board::graphics::GraphicGeometry::Arc { .. }
                )
            })
            .count();
    let component_circle_count = count_native_component_silkscreen_circles(&project.board, layer)
        + placed
            .filter(|g| {
                matches!(
                    g.geometry,
                    eda_engine::board::graphics::GraphicGeometry::Circle { .. }
                )
            })
            .count();
    Ok((artwork, component_arc_count, component_circle_count))
}

pub(crate) fn load_output_board(root: &Path) -> Result<LoadedNativeProject> {
    Ok(load_output_board_and_model(root)?.0)
}

pub(crate) fn load_output_board_and_model(
    root: &Path,
) -> Result<(LoadedNativeProject, eda_engine::substrate::DesignModel)> {
    let (project, model) = crate::load_native_project_with_resolved_board_and_model(root)?;
    if !project.board.component_footprint_sources.is_empty() {
        let stackup = serde_json::from_value(serde_json::to_value(&project.board.stackup)?)?;
        for (id, raw) in &project.board.component_footprint_sources {
            let footprint: eda_engine::pool::Footprint = serde_json::from_value(raw.clone())?;
            if !footprint
                .drawings
                .iter()
                .any(|d| d.range_finding(false).is_some())
            {
                continue;
            }
            let placed = project
                .board
                .packages
                .get(id)
                .context("retained artwork has no placement")?;
            let package = serde_json::from_value(placed.clone())?;
            let projection = eda_engine::pool::placed_footprint_drawings(
                &footprint.drawings,
                &package,
                &stackup,
            )?;
            for finding in projection.unavailable {
                eprintln!("Placement {id}: {}", finding.message());
            }
        }
    }
    Ok((project, model))
}
