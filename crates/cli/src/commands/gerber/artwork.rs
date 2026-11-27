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
            let mut footprint = eda_engine::pool::Footprint::from_frozen_source(
                raw,
                project.board.component_courtyard_projections.get(id),
            )?;
            footprint.drawings.retain(|d| {
                eda_engine::pool::footprint_annotation::emits(
                    d.render_intent,
                    d.emit_to_fabrication,
                )
            });
            let source = project
                .board
                .packages
                .get(id)
                .context("footprint artwork has no placement")?;
            let projection = eda_engine::pool::instance_delta::placed_drawings(
                &footprint,
                source,
                &stackup,
                project.board.process_source_capability.as_ref(),
            )?;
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
            let footprint = eda_engine::pool::Footprint::from_frozen_source(
                raw,
                project.board.component_courtyard_projections.get(id),
            )?;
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
                &footprint.fabrication_drawings(),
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

pub(super) fn fabrication_graphics(
    project: &LoadedNativeProject,
    layer: i32,
) -> Result<Vec<BoardGraphic>> {
    Ok(board_artwork(project, false, Some(layer))?
        .into_iter()
        .filter(|g| {
            g.layer == layer
                && (g.artwork_origin.is_some() || !project.board.graphics.contains_key(&g.uuid))
        })
        .collect())
}

/// Remove each physically matched artwork primitive once, so ordinary conductors
/// and process openings retain their own counts even with coincident outlines.
pub(super) fn separate_graphics(
    actual: &mut super::semantics::ParsedGerber,
    layer: i32,
    graphics: &[BoardGraphic],
) -> Result<(GeometryEntries, GeometryEntries)> {
    if graphics.is_empty() {
        return Ok((Default::default(), Default::default()));
    }
    let base = render_rs274x_silkscreen_layer(layer, &[], &[])?;
    let only = eda_engine::export::append_rs274x_board_graphics(&base, layer, graphics)?;
    let expected =
        super::semantics::gerber_silkscreen_expected_entries(&parse_rs274x_subset(&only)?);
    let mut matched = GeometryEntries::new();
    actual.geometries.retain(|g| {
        let key = super::semantics::geometry_entry(g);
        if matched.get(&key).copied().unwrap_or(0) < expected.get(&key).copied().unwrap_or(0) {
            *matched.entry(key).or_default() += 1;
            false
        } else {
            true
        }
    });
    Ok((expected, matched))
}
pub(super) type GeometryEntries = std::collections::BTreeMap<(String, String), usize>;
pub(super) fn include_graphics(ordinary: &mut GeometryEntries, artwork: GeometryEntries) {
    for ((kind, signature), count) in artwork {
        ordinary.insert((format!("artwork_{kind}"), signature), count);
    }
}
