//! Native process capability consumes frozen engine geometry, never numeric side guesses.
use crate::*;
use eda_engine::substrate::{
    ProjectResolver, SourceShardKind, process_operations::capability_from_board,
};

pub(super) type StencilWindows = Vec<eda_engine::export::StencilFlash>;
pub(super) fn resolve(
    project: &LoadedNativeProject,
    layer: i32,
    paste: bool,
) -> Result<Option<(StackupLayer, i32, Vec<PlacedPad>, StencilWindows)>> {
    let model = ProjectResolver::new(&project.root).resolve()?;
    let board = model.materialized_source_shard_value(SourceShardKind::BoardRoot)?;
    let Some(capability) = capability_from_board(&board)? else {
        if project.board.component_pads.values().flatten().any(|pad| {
            pad.source_binding.as_ref().is_some_and(|b| {
                b.frozen_geometry.layer_span.requires_exterior_faces()
                    || b.frozen_geometry.process_faces.is_some()
                    || b.frozen_geometry.mask_geometry.is_some()
            })
        }) {
            bail!(
                "surface-relative footprint lands require declared board process faces for mask and paste output"
            );
        }
        if !paste
            && project
                .board
                .component_footprint_sources
                .values()
                .any(|source| {
                    source["mounting_holes"]
                        .as_array()
                        .is_some_and(|holes| holes.iter().any(|h| h["mask_both_faces"] == true))
                })
        {
            bail!("non-plated hole mask openings need declared board process faces");
        }
        return Ok(None);
    };
    let stackup: Stackup = serde_json::from_value(board["stackup"].clone())?;
    capability.validate(&stackup)?;
    let kind = if paste {
        StackupLayerType::Paste
    } else {
        StackupLayerType::SolderMask
    };
    let entry = stackup
        .layers
        .iter()
        .find(|l| l.id == layer && l.layer_type == kind)
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("missing or incorrectly typed process layer {layer}"))?;
    let source_copper = [&capability.front, &capability.back]
        .into_iter()
        .find(|face| {
            if paste {
                face.paste_layer == Some(layer)
            } else {
                face.mask_layer == Some(layer)
            }
        })
        .map(|face| face.copper_layer)
        .ok_or_else(|| {
            anyhow::anyhow!("process layer {layer} has no explicit physical face association")
        })?;
    let projection =
        eda_engine::substrate::component_pad_source::component_pad_projection(&model, &board)?;
    if !projection.unavailable.is_empty() || !projection.unadopted_packages.is_empty() {
        bail!(
            "native process output has unresolved placed sources: {:?}; legacy placements {:?}",
            projection.unavailable,
            projection.unadopted_packages
        );
    }
    let mut windows = Vec::new();
    {
        for (key, pads) in board["component_pads"].as_object().into_iter().flatten() {
            // The canonical projection above authenticates the frozen source hashes
            // and materialization journal for every pad. All pads of one placement
            // share one footprint. Emit its local stencil features exactly once.
            let mut source = None;
            for pad in pads.as_array().into_iter().flatten() {
                let binding = &pad["source_binding"];
                let snapshot = &binding["process_snapshot"];
                let hash = &binding["land_pattern"]["owner_value_hash"];
                if let Some((old, old_snapshot)) = source {
                    if hash != old
                        || snapshot.get("capability")
                            != serde_json::Value::get(old_snapshot, "capability")
                    {
                        bail!("placement {key} contains mixed footprint revisions");
                    }
                } else {
                    source = Some((hash, snapshot));
                }
            }
            let Some((_, snapshot)) = source else {
                continue;
            };
            let Some(raw) = snapshot["raw_footprint"].get(if paste {
                "stencil_windows"
            } else {
                "mask_openings"
            }) else {
                continue;
            };
            let features: Vec<eda_engine::pool::StencilWindow> =
                serde_json::from_value(raw.clone())?;
            let frozen_capability = serde_json::from_value(snapshot["capability"].clone())?;
            let placement = serde_json::from_value(board["packages"][key].clone())?;
            let mut identities = std::collections::BTreeSet::new();
            for feature in features {
                if !identities.insert(feature.uuid) {
                    bail!(
                        "placement {key} has duplicate stencil window {}",
                        feature.uuid
                    );
                }
                if let Some(flash) = eda_engine::export::process_opening_for_layer(
                    &feature,
                    &placement,
                    &frozen_capability,
                    layer,
                    paste,
                )? {
                    windows.push(flash);
                }
            }
        }
    }
    if !paste {
        for (key, source) in &project.board.component_footprint_sources {
            let Some(raw) = source.get("mounting_holes") else {
                continue;
            };
            let holes: Vec<eda_engine::pool::MountingHole> = serde_json::from_value(raw.clone())?;
            let placement: eda_engine::board::PlacedPackage =
                serde_json::from_value(board["packages"][key].clone())?;
            let snapshot = &board["component_pads"][key][0]["source_binding"]["process_snapshot"];
            let snapshot: eda_engine::substrate::component_pad_source::process::FrozenProcessSnapshot = serde_json::from_value(snapshot.clone())?;
            if &snapshot.raw_footprint != source {
                bail!("mounting hole footprint differs from frozen process source");
            }
            for hole in holes {
                if let Some(diameter) = snapshot.mounting_mask_diameter(&hole)? {
                    windows.push(eda_engine::export::StencilFlash {
                        kind: eda_engine::export::ProcessFlashKind::MountingHoleMask,
                        source: hole.uuid,
                        placement: placement.uuid,
                        position: hole.placed_center(&placement, &stackup)?,
                        aperture: match hole.aperture(diameter)? {
                            eda_engine::pool::PadstackAperture::Circle { diameter_nm } => {
                                eda_engine::export::ProcessFlashAperture::Circle(diameter_nm)
                            }
                            eda_engine::pool::PadstackAperture::RoundRect {
                                width_nm,
                                height_nm,
                                rratio_ppm: 500_000,
                                ..
                            } => {
                                let (w, h) = if placement.rotation.rem_euclid(180) == 90 {
                                    (height_nm, width_nm)
                                } else {
                                    (width_nm, height_nm)
                                };
                                eda_engine::export::ProcessFlashAperture::Obround(w, h)
                            }
                            _ => bail!("unsupported non-plated bore aperture"),
                        },
                    });
                }
            }
        }
    }
    let mut pads = Vec::new();
    for (id, physical) in &projection.query_pads {
        let process = projection.process_pads.get(id).ok_or_else(|| {
            anyhow::anyhow!("placed Pad {id} has legacy geometry but no frozen process authority")
        })?;
        if !paste
            && let Some(flash) = eda_engine::export::offset_mask_flash_for_layer(
                process,
                physical.terminal(),
                layer,
            )?
        {
            windows.push(flash);
        } else if let Some(pad) =
            eda_engine::export::process_pad_for_layer(process, physical.terminal(), layer, paste)?
        {
            pads.push(pad);
        }
    }
    if let Some(authored) = board.get("pads").and_then(serde_json::Value::as_object) {
        for raw in authored.values() {
            let process =
                eda_engine::substrate::component_pad_source::process::preserved_placed_process(
                    raw,
                )?;
            let copper: PlacedPad = serde_json::from_value(raw.clone())?;
            if !paste
                && let Some(flash) =
                    eda_engine::export::offset_mask_flash_for_layer(&process, &copper, layer)?
            {
                windows.push(flash);
            } else if let Some(pad) =
                eda_engine::export::process_pad_for_layer(&process, &copper, layer, paste)?
            {
                pads.push(pad);
            }
        }
    }
    pads.sort_by_key(|p| p.uuid);
    Ok(Some((entry, source_copper, pads, windows)))
}

pub(super) fn render(
    project: &LoadedNativeProject,
    layer: i32,
    pads: &[PlacedPad],
    paste: bool,
    windows: Option<&StencilWindows>,
) -> Result<String> {
    let base = if let Some(windows) = windows {
        if paste {
            eda_engine::export::render_paste_with_windows(layer, pads, windows)?
        } else {
            eda_engine::export::render_mask_with_openings(layer, pads, windows)?
        }
    } else {
        eda_engine::export::render_legacy_process_layer(layer, pads, paste)?
    };
    let graphics = super::super::artwork::fabrication_graphics(project, layer)?;
    Ok(eda_engine::export::append_rs274x_board_graphics(
        &base, layer, &graphics,
    )?)
}

pub(super) fn flash_count(
    flashes: Option<&StencilWindows>,
    kind: eda_engine::export::ProcessFlashKind,
) -> usize {
    flashes
        .into_iter()
        .flatten()
        .filter(|flash| flash.kind == kind)
        .count()
}

pub(super) fn expected(
    pads: &[PlacedPad],
    windows: Option<&StencilWindows>,
) -> Result<std::collections::BTreeMap<(String, String), usize>> {
    let mut entries = gerber_soldermask_expected_entries(pads)?;
    for window in windows.into_iter().flatten() {
        let signature =
            super::super::semantics::process_signature(window.aperture, &window.position);
        use eda_engine::export::ProcessFlashKind::*;
        let feature_kind = match window.kind {
            Pad => "pad",
            StencilWindow => "stencil_window",
            MaskOpening => "mask_opening",
            MountingHoleMask => "mounting_hole_mask",
        };
        *entries
            .entry((feature_kind.to_owned(), signature))
            .or_default() += 1;
    }
    Ok(entries)
}

pub(super) fn resolve_native_project_paste_context(
    project: &LoadedNativeProject,
    layer: i32,
) -> Result<(StackupLayer, i32, Vec<PlacedPad>, Option<StencilWindows>)> {
    if let Some((entry, copper, pads, windows)) = resolve(project, layer, true)? {
        return Ok((entry, copper, pads, Some(windows)));
    }
    let stackup = project
        .board
        .stackup
        .layers
        .iter()
        .cloned()
        .map(|value| serde_json::from_value(value).context("failed to parse board stackup layer"))
        .collect::<Result<Vec<StackupLayer>>>()?;
    let paste_layer = stackup
        .iter()
        .find(|entry| entry.id == layer)
        .cloned()
        .ok_or_else(|| {
            anyhow::anyhow!("board stackup layer not found in native project: {layer}")
        })?;
    if !matches!(paste_layer.layer_type, StackupLayerType::Paste) {
        bail!("board stackup layer is not a paste layer: {layer}");
    }
    let associated_copper_layer = stackup
        .iter()
        .filter(|entry| matches!(entry.layer_type, StackupLayerType::Copper))
        .min_by(|a, b| {
            (i64::from((a.id - layer).abs()), a.id).cmp(&(i64::from((b.id - layer).abs()), b.id))
        })
        .map(|entry| entry.id)
        .ok_or_else(|| anyhow::anyhow!("no copper layer available to derive paste openings"))?;

    let pads =
        super::resolve_native_project_copper_layer_context(project, None, associated_copper_layer)?
            .pads;
    Ok((paste_layer, associated_copper_layer, pads, None))
}
pub(super) fn resolve_native_project_mask_context(
    project: &LoadedNativeProject,
    layer: i32,
) -> Result<(StackupLayer, i32, Vec<PlacedPad>, Option<StencilWindows>)> {
    if let Some((entry, copper, pads, windows)) = resolve(project, layer, false)? {
        return Ok((entry, copper, pads, Some(windows)));
    }
    let (mask, copper) = resolve_native_project_soldermask_context(project, layer)?;
    let pads = super::resolve_native_project_copper_layer_context(project, None, copper)?.pads;
    Ok((mask, copper, pads, None))
}
