//! Project library drills through their source-bound package placement.
use super::*;

pub(super) fn query_native_project_component_drill_hits(
    project: &LoadedNativeProject,
    model: &eda_engine::substrate::DesignModel,
) -> Result<Vec<NativeDrillHit>> {
    if !project
        .board
        .component_pads
        .values()
        .flatten()
        .any(|p| p.drill_nm.is_some_and(|d| d > 0))
    {
        return Ok(Vec::new());
    }
    let copper_layers = native_project_copper_layers(project)?;
    let Some((top_copper, bottom_copper)) = copper_layers
        .first()
        .copied()
        .zip(copper_layers.last().copied())
    else {
        bail!("component drills have no declared copper stackup");
    };
    let mut hits = Vec::new();
    let mut offsets = std::collections::HashMap::new();
    let mut placed_plating = std::collections::HashMap::new();
    for (owner, component_pads) in &project.board.component_pads {
        if project.board.packages.contains_key(owner) {
            for pad in component_pads
                .iter()
                .filter(|p| p.drill_nm.is_some_and(|d| d > 0))
            {
                if let Some(binding) = &pad.source_binding {
                    let geometry = &binding.frozen_geometry;
                    if geometry.bore != Default::default() {
                        let placement: eda_engine::board::PlacedPackage =
                            serde_json::from_value(project.board.packages[owner].clone())?;
                        let back = placement.layer != top_copper;
                        offsets.insert(
                            pad.uuid,
                            geometry.bore.placed_rotated(
                                geometry.position,
                                geometry.rotation,
                                &placement,
                                back,
                            )?,
                        );
                    }
                }
                placed_plating.insert(
                    pad.uuid,
                    pad.source_binding
                        .as_ref()
                        .and_then(|b| b.frozen_geometry.plated),
                );
            }
            continue;
        }
        for pad in component_pads {
            if pad.source_binding.is_some() && pad.drill_nm.is_some_and(|d| d > 0) {
                bail!(
                    "drilled pad {} has a source binding without its placement",
                    pad.uuid
                );
            }
            let Some(drill_nm) = pad.drill_nm else {
                continue;
            };
            if drill_nm > 0 {
                hits.push(NativeDrillHit {
                    kind: NativeDrillHitKind::ComponentPad,
                    uuid: pad.uuid,
                    plated: None,
                    position: Point {
                        x: pad.position.x,
                        y: pad.position.y,
                    },
                    slot_end: None,
                    drill_nm,
                    from_layer: top_copper,
                    to_layer: bottom_copper,
                });
            }
        }
    }
    if !placed_plating.is_empty() {
        for pad in crate::project_bound_component_pads(project, Some(model))? {
            if pad.drill <= 0 {
                continue;
            }
            let Some((&from_layer, &to_layer)) =
                pad.copper_layers.first().zip(pad.copper_layers.last())
            else {
                bail!("placed drill {} has no declared copper span", pad.uuid);
            };
            let (position, slot_end) = offsets
                .get(&pad.uuid)
                .copied()
                .unwrap_or((pad.position, None));
            hits.push(NativeDrillHit {
                kind: NativeDrillHitKind::ComponentPad,
                uuid: pad.uuid,
                plated: *placed_plating
                    .get(&pad.uuid)
                    .context("placed drill missing its source row")?,
                position,
                slot_end,
                drill_nm: pad.drill,
                from_layer,
                to_layer,
            });
        }
    }
    Ok(hits)
}

pub(super) fn mounting_hole_hits(project: &LoadedNativeProject) -> Result<Vec<NativeDrillHit>> {
    let mut hits = Vec::new();
    if project.board.component_footprint_sources.is_empty() {
        return Ok(hits);
    }
    let stackup = serde_json::from_value::<eda_engine::board::Stackup>(serde_json::to_value(
        &project.board.stackup,
    )?)?;
    let copper = native_project_copper_layers(project)?;
    for (key, raw) in &project.board.component_footprint_sources {
        let footprint = eda_engine::pool::Footprint::from_frozen_source(
            raw,
            project.board.component_courtyard_projections.get(key),
        )?;
        if footprint.mounting_holes.is_empty() {
            continue;
        }
        let placement = serde_json::from_value(
            project
                .board
                .packages
                .get(key)
                .context("mounting hole lacks package placement")?
                .clone(),
        )?;
        for hole in footprint.mounting_holes {
            let (position, slot_end) = hole.placed_bore(&placement, &stackup)?;
            hits.push(NativeDrillHit {
                kind: NativeDrillHitKind::MountingHole,
                uuid: Uuid::new_v5(&placement.uuid, hole.uuid.as_bytes()),
                position,
                slot_end,
                plated: Some(false),
                drill_nm: hole.diameter_nm,
                from_layer: *copper
                    .first()
                    .context("mounting hole lacks front copper face")?,
                to_layer: *copper
                    .last()
                    .context("mounting hole lacks back copper face")?,
            });
        }
    }
    Ok(hits)
}
