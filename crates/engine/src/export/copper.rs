use crate::board::{PadShape, PlacedPad, Track, Via, Zone};
use crate::ir::geometry::LayerId;

use super::{ExportError, format_coord};

use super::mask::{ProcessFlashAperture as Flash, ROUNDRECT_MACRO};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

/// Integer copper pads verified against the current board and its placement journal.
#[derive(Debug, Default)]
pub struct SourceCopperPads(BTreeMap<Uuid, PlacedPad>);

impl SourceCopperPads {
    pub fn capture(
        model: &crate::substrate::DesignModel,
    ) -> Result<Self, crate::error::EngineError> {
        use crate::{
            board::query_pad::QueryPadGeometry, error::EngineError::Validation,
            substrate::SourceShardKind,
        };
        let board = model.materialized_source_shard_value(SourceShardKind::BoardRoot)?;
        let projection =
            crate::substrate::component_pad_source::component_pad_projection(model, &board)?;
        let unadopted: Vec<_> = projection
            .unadopted_packages
            .iter()
            .filter(|id| board["packages"].get(id.to_string()).is_some())
            .collect();
        if !unadopted.is_empty() {
            return Err(Validation(format!(
                "placed component Pad sources are unadopted (no journaled materialization); copper CAM refuses to emit them at footprint-local coordinates: {unadopted:?}"
            )));
        }
        if !projection.unavailable.is_empty() {
            return Err(Validation(format!(
                "placed Pad exact source geometry unavailable: {:?}",
                projection.unavailable
            )));
        }
        if !projection
            .query_pads
            .values()
            .all(|p| matches!(p, QueryPadGeometry::Integer(_)))
        {
            return Err(Validation("source-qualified exact rotated Pads are unsupported by this integer Board/output consumer; no rounded or omitted copper output".into()));
        }
        Ok(Self(projection.pads))
    }
    pub fn pads(&self) -> &BTreeMap<Uuid, PlacedPad> {
        &self.0
    }
    pub fn into_pads(self) -> impl Iterator<Item = PlacedPad> {
        self.0.into_values()
    }
    pub fn flash(&self, pad: &PlacedPad, layer: LayerId) -> Result<Flash, ExportError> {
        copper_pad_flash(pad, self.qualifies(pad, layer)?)
    }
    pub fn polygon_region(
        &self,
        pad: &PlacedPad,
        layer: LayerId,
    ) -> Result<Option<crate::ir::geometry::Polygon>, ExportError> {
        let PadShape::Polygon(land) = &pad.shape else {
            return Ok(None);
        };
        let error = |reason: String| ExportError::InvalidSourceCopper {
            source_id: pad.uuid,
            reason,
        };
        if !self.qualifies(pad, layer)? {
            return Err(error(
                "polygon land has no verified footprint placement".into(),
            ));
        }
        // Copper artwork describes the land before drilling. The drill file
        // carries the independent cutter location and shape.
        let region = land
            .oriented_boundary(pad.position, pad.rotation, false)
            .map_err(|reason| error(format!("invalid polygon copper: {reason:?}")))?;
        if !region_in_range(&region) {
            return Err(error(
                "polygon vertex outside Gerber FS46 coordinate range".into(),
            ));
        }
        Ok(Some(region))
    }
    fn qualifies(&self, pad: &PlacedPad, layer: LayerId) -> Result<bool, ExportError> {
        let verified = match self.0.get(&pad.uuid) {
            Some(current) if current != pad => {
                return Err(ExportError::InvalidSourceCopper {
                    source_id: pad.uuid,
                    reason: "pad geometry differs from its authenticated placement".into(),
                });
            }
            Some(_) => {
                let on_layer = if pad.copper_layers.is_empty() {
                    pad.layer == layer
                } else {
                    pad.copper_layers.contains(&layer)
                };
                if !on_layer {
                    return Err(ExportError::InvalidSourceCopper {
                        source_id: pad.uuid,
                        reason: format!("placed pad has no copper on requested layer {layer}"),
                    });
                }
                let limit = super::arc_witness::MAX_COORD_NM;
                let range = -limit..=limit;
                if !range.contains(&pad.position.x) || !range.contains(&pad.position.y) {
                    return Err(ExportError::InvalidSourceCopper {
                        source_id: pad.uuid,
                        reason: "placed pad centre is outside the Gerber FS46 coordinate range"
                            .into(),
                    });
                }
                true
            }
            None => false,
        };
        Ok(verified)
    }
    #[cfg(test)]
    pub(super) fn test_snapshot(pad: &PlacedPad) -> Self {
        Self(BTreeMap::from([(pad.uuid, pad.clone())]))
    }
}

fn copper_pad_flash(pad: &PlacedPad, source_bound: bool) -> Result<Flash, ExportError> {
    if matches!(pad.shape, PadShape::Polygon(_))
        || (matches!(
            pad.shape,
            PadShape::RoundRect
                | PadShape::ChamferedRoundRect(_)
                | PadShape::Oval
                | PadShape::SourceRoundRect(_)
        ) && !source_bound)
    {
        return Err(ExportError::UnsupportedPadShape {
            source_id: pad.uuid,
            shape: pad.shape.clone(),
        });
    }
    if pad.shape != PadShape::Circle && pad.rotation.rem_euclid(90) != 0 {
        return Err(ExportError::UnsupportedPadRotation {
            source_id: pad.uuid,
            rotation: pad.rotation,
        });
    }
    let flash = if pad.shape == PadShape::Rect {
        Flash::rectangular(pad.width, pad.height, 0, pad.rotation, pad.uuid)
    } else {
        Flash::from_pad(pad)
    };
    flash.map_err(|error| {
        if source_bound {
            ExportError::InvalidSourceCopper {
                source_id: pad.uuid,
                reason: error.to_string(),
            }
        } else {
            error
        }
    })
}

pub fn render_rs274x_copper_layer(
    layer_id: LayerId,
    pads: &[PlacedPad],
    tracks: &[Track],
    zones: &[Zone],
    vias: &[Via],
) -> Result<String, ExportError> {
    render_source_bound_copper_layer(
        layer_id,
        pads,
        tracks,
        zones,
        vias,
        &SourceCopperPads::default(),
    )
}

pub fn render_source_bound_copper_layer(
    layer_id: LayerId,
    pads: &[PlacedPad],
    tracks: &[Track],
    zones: &[Zone],
    vias: &[Via],
    source_bound: &SourceCopperPads,
) -> Result<String, ExportError> {
    let mut pad_flashes = Vec::new();
    let mut regions = BTreeMap::new();
    for pad in pads {
        if let Some(region) = source_bound.polygon_region(pad, layer_id)? {
            if let PadShape::Polygon(land) = &pad.shape
                && let Some(width) = land.stroke_width_nm.filter(|w| *w > 0)
            {
                pad_flashes.push(Flash::Circle(width));
            }
            regions.insert(pad.uuid, region);
        } else {
            pad_flashes.push(source_bound.flash(pad, layer_id)?);
        }
    }
    // Preflight every arc before publishing any layer bytes. Nonzero output
    // remains forbidden without M1 ratification, even when format-valid.
    for track in tracks.iter().filter(|t| t.midpoint.is_some()) {
        let witness = super::arc_output_witness(track).map_err(|reason| {
            ExportError::InvalidArcManufacturing {
                source_id: track.uuid,
                reason,
            }
        })?;
        if witness.disposition() != super::ArcOutputDisposition::Exact {
            return Err(ExportError::DeferredArcManufacturing {
                source_id: track.uuid,
                witness: Box::new(witness),
            });
        }
    }
    if tracks.iter().any(|track| track.width <= 0) {
        return Err(ExportError::InvalidTrackWidth);
    }
    if vias.iter().any(|via| via.diameter <= 0) {
        return Err(ExportError::InvalidViaDiameter);
    }
    let apertures: BTreeSet<_> = tracks
        .iter()
        .map(|t| Flash::Circle(t.width))
        .chain(vias.iter().map(|v| Flash::Circle(v.diameter)))
        .chain(pad_flashes)
        .collect();
    let mut lines = vec![
        format!("G04 datum-eda native copper layer {layer_id}*"),
        String::from("%FSLAX46Y46*%"),
        String::from("%MOMM*%"),
        String::from("%LPD*%"),
    ];
    if apertures.iter().any(|a| matches!(a, Flash::RoundRect(..))) {
        lines.push(ROUNDRECT_MACRO.to_owned());
    }
    let mut codes = BTreeMap::new();
    for (i, aperture) in apertures.into_iter().enumerate() {
        let code = 10 + i;
        codes.insert(aperture, code);
        aperture.append_definition(code, &mut lines);
    }
    let mut ordered_tracks = tracks.to_vec();
    ordered_tracks.sort_by(|a, b| {
        a.width
            .cmp(&b.width)
            .then_with(|| a.from.x.cmp(&b.from.x))
            .then_with(|| a.from.y.cmp(&b.from.y))
            .then_with(|| a.to.x.cmp(&b.to.x))
            .then_with(|| a.to.y.cmp(&b.to.y))
            .then_with(|| a.uuid.cmp(&b.uuid))
    });

    for track in ordered_tracks {
        let d_code = codes[&Flash::Circle(track.width)];
        lines.push(format!("D{d_code}*"));
        lines.push(format!(
            "X{}Y{}D02*",
            format_coord(track.from.x),
            format_coord(track.from.y)
        ));
        if track.midpoint.is_some() {
            let witness = super::arc_output_witness(&track).map_err(|reason| {
                ExportError::InvalidArcManufacturing {
                    source_id: track.uuid,
                    reason,
                }
            })?;
            lines.push(format!(
                "G04 Track {} certified zero-deviation arc; grid 1 nm; {} circular primitive(s)*",
                track.uuid,
                witness.output_primitives().len()
            ));
            lines.push(String::from("G75*"));
            for primitive in witness.output_primitives() {
                lines.push(String::from(if primitive.counterclockwise {
                    "G03*"
                } else {
                    "G02*"
                }));
                lines.push(format!(
                    "X{}Y{}I{}J{}D01*",
                    format_coord(primitive.to.x),
                    format_coord(primitive.to.y),
                    format_coord(primitive.center_offset.x),
                    format_coord(primitive.center_offset.y)
                ));
            }
            lines.push(String::from("G01*"));
        } else {
            lines.push(format!(
                "X{}Y{}D01*",
                format_coord(track.to.x),
                format_coord(track.to.y)
            ));
        }
    }

    let mut ordered_vias = vias.to_vec();
    ordered_vias.sort_by(|a, b| {
        a.diameter
            .cmp(&b.diameter)
            .then_with(|| a.position.x.cmp(&b.position.x))
            .then_with(|| a.position.y.cmp(&b.position.y))
            .then_with(|| a.from_layer.cmp(&b.from_layer))
            .then_with(|| a.to_layer.cmp(&b.to_layer))
            .then_with(|| a.uuid.cmp(&b.uuid))
    });

    for via in ordered_vias {
        let d_code = codes[&Flash::Circle(via.diameter)];
        lines.push(format!("D{d_code}*"));
        lines.push(format!(
            "X{}Y{}D03*",
            format_coord(via.position.x),
            format_coord(via.position.y)
        ));
    }

    let mut ordered_pads = pads.to_vec();
    ordered_pads.sort_by(|a, b| {
        a.shape
            .cmp(&b.shape)
            .then_with(|| a.diameter.cmp(&b.diameter))
            .then_with(|| a.width.cmp(&b.width))
            .then_with(|| a.height.cmp(&b.height))
            .then_with(|| a.position.x.cmp(&b.position.x))
            .then_with(|| a.position.y.cmp(&b.position.y))
            .then_with(|| a.layer.cmp(&b.layer))
            .then_with(|| a.package.cmp(&b.package))
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.uuid.cmp(&b.uuid))
    });

    for pad in ordered_pads {
        if let Some(region) = regions.get(&pad.uuid) {
            lines.push(format!("G04 Pad {}*", pad.uuid));
            append_region(&mut lines, region);
            if let PadShape::Polygon(land) = &pad.shape
                && let Some(width) = land.stroke_width_nm.filter(|w| *w > 0)
            {
                let code = codes[&Flash::Circle(width)];
                lines.push(format!("D{code}*"));
                append_polygon_path(&mut lines, region);
            }
            continue;
        }
        let d_code = codes[&source_bound.flash(&pad, layer_id)?];
        lines.push(format!("D{d_code}*"));
        lines.push(format!(
            "X{}Y{}D03*",
            format_coord(pad.position.x),
            format_coord(pad.position.y)
        ));
    }

    let mut ordered_zones = zones.to_vec();
    ordered_zones.sort_by(|a, b| {
        a.priority
            .cmp(&b.priority)
            .then_with(|| a.polygon.vertices.len().cmp(&b.polygon.vertices.len()))
            .then_with(|| a.uuid.cmp(&b.uuid))
    });

    for zone in ordered_zones {
        append_region(&mut lines, &zone.polygon);
    }

    lines.push(String::from("M02*"));
    Ok(lines.join("\n") + "\n")
}

pub(super) fn region_in_range(region: &crate::ir::geometry::Polygon) -> bool {
    let range = -super::arc_witness::MAX_COORD_NM..=super::arc_witness::MAX_COORD_NM;
    region
        .vertices
        .iter()
        .all(|v| range.contains(&v.x) && range.contains(&v.y))
}
pub(super) fn append_region(lines: &mut Vec<String>, polygon: &crate::ir::geometry::Polygon) {
    if polygon.vertices.len() < 2 {
        return;
    }
    lines.push(String::from("G36*"));
    append_polygon_path(lines, polygon);
    lines.push(String::from("G37*"));
}
fn append_polygon_path(lines: &mut Vec<String>, polygon: &crate::ir::geometry::Polygon) {
    let first = polygon.vertices[0];
    lines.push(format!(
        "X{}Y{}D02*",
        format_coord(first.x),
        format_coord(first.y)
    ));
    for vertex in polygon.vertices.iter().skip(1) {
        lines.push(format!(
            "X{}Y{}D01*",
            format_coord(vertex.x),
            format_coord(vertex.y)
        ));
    }
    if polygon.closed {
        lines.push(format!(
            "X{}Y{}D01*",
            format_coord(first.x),
            format_coord(first.y)
        ));
    }
}
