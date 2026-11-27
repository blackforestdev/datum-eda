use super::*;

pub(super) struct NativeCopperLayerContext {
    pub(super) graphics: Vec<eda_engine::board::graphics::BoardGraphic>,
    pub(super) source_bound: eda_engine::export::SourceCopperPads,
    pub(super) pads: Vec<PlacedPad>,
    pub(super) tracks: Vec<Track>,
    pub(super) zones: Vec<Zone>,
    pub(super) unfilled_zone_count: usize,
    pub(super) unfilled_zone_ids: Vec<String>,
    pub(super) vias: Vec<Via>,
}
pub(super) fn resolve_native_project_copper_layer_context(
    project: &LoadedNativeProject,
    model: Option<&DesignModel>,
    layer: i32,
) -> Result<NativeCopperLayerContext> {
    let mut pads = project
        .board
        .pads
        .values()
        .cloned()
        .map(|value| serde_json::from_value(value).context("failed to parse board pad"))
        .collect::<Result<Vec<PlacedPad>>>()?;
    for (component_key, component_pads) in &project.board.component_pads {
        // Placed components (those carrying a package placement) defer to the engine placement
        // authority via project_bound_component_pads below: bound Pads are transformed to board
        // coordinates there, and an unadopted placement is refused there. Only a component with no
        // placement falls through here, where its stored position is already a board coordinate
        // (identity passthrough). This keeps footprint-local coordinates out of copper CAM
        // (bead dat-component-pad-cam-transform-ab4v).
        if project.board.packages.contains_key(component_key) {
            continue;
        }
        let component_uuid = Uuid::parse_str(component_key).with_context(|| {
            format!(
                "failed to parse component UUID in {}",
                project.board_path.display()
            )
        })?;
        pads.extend(
            component_pads
                .iter()
                .filter(|pad| pad.source_binding.is_none())
                .filter_map(|pad| {
                    pad.shape.clone().map(|shape| PlacedPad {
                        layer_connection: Default::default(),
                        uuid: pad.uuid,
                        package: component_uuid,
                        name: pad.name.clone(),
                        net: None,
                        position: Point {
                            x: pad.position.x,
                            y: pad.position.y,
                        },
                        layer: pad.layer,
                        copper_layers: vec![pad.layer],
                        shape,
                        diameter: pad.diameter_nm,
                        width: pad.width_nm,
                        height: pad.height_nm,
                        drill: pad.drill_nm.unwrap_or(0),
                        rotation: pad.rotation.unwrap_or(0),
                        mask_layers: Vec::new(),
                        paste_layers: Vec::new(),
                        solder_mask_margin_nm: 0,
                        solder_paste_margin_nm: 0,
                        solder_paste_margin_ratio_ppm: 0,
                        roundrect_rratio_ppm: 250_000,
                    })
                }),
        );
    }
    let source_bound = crate::project_bound_copper(project, model)?;
    anyhow::ensure!(
        pads.iter()
            .all(|p| !source_bound.pads().contains_key(&p.uuid)),
        "ambiguous copper pad identity across board and library placements"
    );
    pads.extend(source_bound.pads().values().cloned());
    pads.retain(|pad| {
        pad.copper_layers.contains(&layer) || (pad.copper_layers.is_empty() && pad.layer == layer)
    });
    pads.sort_by(|a, b| {
        a.layer
            .cmp(&b.layer)
            .then_with(|| a.package.cmp(&b.package))
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.uuid.cmp(&b.uuid))
    });
    let mut tracks = project
        .board
        .tracks
        .values()
        .cloned()
        .map(|value| serde_json::from_value(value).context("failed to parse board track"))
        .collect::<Result<Vec<Track>>>()?;
    tracks.retain(|track| track.layer == layer);
    tracks.sort_by_key(|a| a.uuid);
    let mut authored_zones = project
        .board
        .zones
        .values()
        .cloned()
        .map(|value| serde_json::from_value(value).context("failed to parse board zone"))
        .collect::<Result<Vec<Zone>>>()?;
    authored_zones.retain(|zone| zone.layer == layer);
    authored_zones.sort_by_key(|a| a.uuid);
    let (zones, unfilled_zone_ids) = match model {
        Some(model) => zone_fill_copper_projection_zones(&authored_zones, &model.zone_fills),
        None => (
            Vec::new(),
            authored_zones
                .iter()
                .map(|zone| zone.uuid.to_string())
                .collect::<Vec<_>>(),
        ),
    };
    let unfilled_zone_count = unfilled_zone_ids.len();
    let mut vias = project
        .board
        .vias
        .values()
        .cloned()
        .map(|value| serde_json::from_value(value).context("failed to parse board via"))
        .collect::<Result<Vec<Via>>>()?;
    vias.retain(|via| {
        layer >= via.from_layer.min(via.to_layer) && layer <= via.from_layer.max(via.to_layer)
    });
    vias.sort_by_key(|a| a.uuid);
    Ok(NativeCopperLayerContext {
        graphics: super::super::artwork::fabrication_graphics(project, layer)?,
        source_bound,
        pads,
        tracks,
        zones,
        unfilled_zone_count,
        unfilled_zone_ids,
        vias,
    })
}
