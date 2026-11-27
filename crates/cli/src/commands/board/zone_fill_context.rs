use anyhow::{Context, Result};
use eda_engine::board::{Keepout, Net, NetClass, PadShape, PlacedPad, Track, Via};
use eda_engine::ir::geometry::Point;
use eda_engine::substrate::ZoneFillCopperContext;
use uuid::Uuid;

pub(crate) fn zone_fill_copper_context(
    project: &crate::LoadedNativeProject,
    model: &eda_engine::substrate::DesignModel,
) -> Result<ZoneFillCopperContext> {
    let board = &project.board;
    let nets = board
        .nets
        .values()
        .cloned()
        .map(|value| serde_json::from_value(value).context("failed to parse board net"))
        .collect::<Result<Vec<Net>>>()?;
    let net_classes = board
        .net_classes
        .values()
        .cloned()
        .map(|value| serde_json::from_value(value).context("failed to parse board net class"))
        .collect::<Result<Vec<NetClass>>>()?;
    let net_class_clearance = net_classes
        .into_iter()
        .map(|class| (class.uuid, class.clearance))
        .collect::<std::collections::BTreeMap<_, _>>();
    let net_clearance_nm = nets
        .into_iter()
        .filter_map(|net| {
            net_class_clearance
                .get(&net.class)
                .copied()
                .map(|clearance| (net.uuid, clearance))
        })
        .collect();
    let mut pads = board
        .pads
        .values()
        .cloned()
        .map(|value| serde_json::from_value(value).context("failed to parse board pad"))
        .collect::<Result<Vec<PlacedPad>>>()?;
    let qualified = crate::project_bound_component_pads(project, Some(model))?;
    let mut pad_zone_connections = std::collections::BTreeMap::new();
    for (component_key, component_pads) in &board.component_pads {
        if board.packages.contains_key(component_key) {
            for pad in component_pads {
                if let Some(connection) = pad
                    .source_binding
                    .as_ref()
                    .and_then(|b| b.frozen_geometry.zone_connection)
                {
                    pad_zone_connections.insert(pad.uuid, connection);
                }
            }
            continue;
        }
        let package = Uuid::parse_str(component_key).unwrap_or_else(|_| Uuid::nil());
        for pad in component_pads {
            pads.push(PlacedPad {
                layer_connection: Default::default(),
                uuid: pad.uuid,
                package,
                name: pad.name.clone(),
                net: None,
                position: Point::new(pad.position.x, pad.position.y),
                layer: pad.layer,
                copper_layers: vec![pad.layer],
                shape: pad.shape.clone().unwrap_or(PadShape::Circle),
                diameter: pad.diameter_nm,
                width: pad.width_nm,
                height: pad.height_nm,
                drill: pad.drill_nm.unwrap_or(0),
                rotation: pad.rotation.unwrap_or(0),
                roundrect_rratio_ppm: 250_000,
                mask_layers: Vec::new(),
                paste_layers: Vec::new(),
                solder_mask_margin_nm: 0,
                solder_paste_margin_nm: 0,
                solder_paste_margin_ratio_ppm: 0,
            });
        }
    }
    let mut context = ZoneFillCopperContext {
        pads,
        tracks: board
            .tracks
            .values()
            .cloned()
            .map(|value| serde_json::from_value(value).context("failed to parse board track"))
            .collect::<Result<Vec<Track>>>()?,
        vias: board
            .vias
            .values()
            .cloned()
            .map(|value| serde_json::from_value(value).context("failed to parse board via"))
            .collect::<Result<Vec<Via>>>()?,
        keepouts: board
            .keepouts
            .iter()
            .cloned()
            .map(|value| serde_json::from_value(value).context("failed to parse board keepout"))
            .collect::<Result<Vec<Keepout>>>()?,
        net_clearance_nm,
        footprint_polygon_keepouts: Vec::new(),
        mark_regions: Vec::new(),
        pad_zone_connections,
    };
    if board
        .component_footprint_sources
        .values()
        .any(|source| source.get("pour_keepouts").is_some())
    {
        let raw = model
            .materialized_source_shard_value(eda_engine::substrate::SourceShardKind::BoardRoot)?;
        context.add_footprint_pour_keepouts(
            eda_engine::substrate::component_pad_source::validated_pour_keepouts(&raw)?,
        );
    }
    if board
        .packages
        .values()
        .any(|p| p.get("footprint_overrides").is_some())
        || board
            .component_footprint_sources
            .values()
            .any(|s| s.get("copper_shapes").is_some())
    {
        let raw = model
            .materialized_source_shard_value(eda_engine::substrate::SourceShardKind::BoardRoot)?;
        eda_engine::pool::instance_delta::copper::add_fill_obstacles(&raw, &mut context)?;
    }
    for pad in qualified {
        context
            .push_qualified_pad(pad)
            .map_err(anyhow::Error::msg)?;
    }
    Ok(context)
}

pub(crate) fn preview_zone_fill(
    model: &eda_engine::substrate::DesignModel,
    zone: &eda_engine::board::Zone,
    context: &ZoneFillCopperContext,
) -> Result<eda_engine::substrate::ZoneFill> {
    use eda_engine::api::native_write::board_routing::zone::{
        FillRequest, capture_board_basis, preview_fills,
    };
    use eda_engine::substrate::{
        ObjectRevision, ZONE_FILL_SCHEMA_VERSION, ZoneFill, compute_bounded_zone_fill,
    };
    if context
        .footprint_polygon_keepouts
        .iter()
        .any(|a| a.layers.contains(&zone.layer))
    {
        let request = FillRequest {
            basis: capture_board_basis(model)?,
            zone: Some(zone.uuid),
            net: None,
        };
        return preview_fills(model, &request)?
            .pop()
            .context("selected zone fill unavailable");
    }
    let (state, islands, provenance) = compute_bounded_zone_fill(zone, context);
    Ok(ZoneFill {
        schema_version: ZONE_FILL_SCHEMA_VERSION,
        zone_id: zone.uuid,
        state,
        source_zone_revision: model
            .objects
            .get(&zone.uuid)
            .map(|object| object.object_revision)
            .unwrap_or(ObjectRevision(0)),
        model_revision: model.model_revision.clone(),
        islands,
        provenance: Some(provenance),
    })
}
