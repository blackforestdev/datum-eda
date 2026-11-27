//! Exact CAM admission over canonical frozen process geometry, before any output write.
use super::ExportError;
use crate::board::{PadShape, PlacedPad};
use crate::ir::geometry::{LayerId, Point};
use crate::pool::process::EffectiveProcessAperture;
use crate::substrate::component_pad_source::process::PlacedProcessGeometry;

pub fn process_pad_for_layer(
    process: &PlacedProcessGeometry,
    copper: &PlacedPad,
    layer: LayerId,
    paste: bool,
) -> Result<Option<PlacedPad>, ExportError> {
    let refusal = |reason: &str| ExportError::RefusedProcessGeometry {
        source_id: process.pad_id,
        reason: reason.into(),
    };
    if process.pad_id != copper.uuid {
        return Err(refusal("process/copper source identity mismatch"));
    }
    let (geometry, layers) = if paste {
        (&process.effective.paste, &process.membership.paste_layers)
    } else {
        (&process.effective.mask, &process.membership.mask_layers)
    };
    if !layers.contains(&layer) {
        return Ok(None);
    }
    let mut pad = copper.clone();
    pad.position = Point {
        x: process.center_nm[0].integer_nm().map_err(|_| {
            refusal("exact process centre is unsupported by integer-nanometre Gerber")
        })?,
        y: process.center_nm[1].integer_nm().map_err(|_| {
            refusal("exact process centre is unsupported by integer-nanometre Gerber")
        })?,
    };
    pad.rotation = 0;
    match geometry {
        EffectiveProcessAperture::Polygon { boundary } => {
            let PadShape::Polygon(placed) = &copper.shape else {
                return Err(refusal("polygon process requires its source copper pad"));
            };
            let local = crate::pool::PolygonLand {
                boundary: boundary.clone(),
                ..placed.clone()
            };
            let expected = local
                .oriented_boundary(Point::zero(), process.rotation, process.reflected)
                .map_err(|_| refusal("unrepresentable polygon process pose"))?;
            if expected != placed.boundary
                || copper.rotation != 0
                || pad.position != copper.position
            {
                return Err(refusal(
                    "polygon process disagrees with its placed copper contour",
                ));
            }
        }
        EffectiveProcessAperture::Suppressed => {
            return Err(refusal(
                "suppressed aperture has nonempty process membership",
            ));
        }
        EffectiveProcessAperture::Circle { diameter_nm } => {
            pad.shape = PadShape::Circle;
            pad.diameter = diameter_nm
                .integer_nm()
                .map_err(|_| refusal("exact process diameter is nonintegral or out of range"))?;
            if pad.diameter <= 0 {
                return Err(refusal("nonpositive process diameter"));
            }
        }
        EffectiveProcessAperture::Rect {
            width_nm,
            height_nm,
        }
        | EffectiveProcessAperture::RoundRect {
            width_nm,
            height_nm,
            ..
        } => {
            if process.rotation.rem_euclid(90) != 0 {
                return Err(refusal(
                    "rectangular process rotation has no exact supported aperture",
                ));
            }
            let width = width_nm
                .integer_nm()
                .map_err(|_| refusal("exact process width is nonintegral or out of range"))?;
            let height = height_nm
                .integer_nm()
                .map_err(|_| refusal("exact process height is nonintegral or out of range"))?;
            if width <= 0 || height <= 0 {
                return Err(refusal("nonpositive process rectangle"));
            }
            pad.shape = if let (
                PadShape::SourceRoundRect(corner),
                EffectiveProcessAperture::RoundRect { radius_nm, .. },
            ) = (&copper.shape, geometry)
            {
                corner
                    .validate(copper.width, copper.height)
                    .map_err(|_| refusal("invalid source copper radius"))?;
                let resized = crate::pool::SourceCornerRadius::from_source(
                    &corner.ratio_decimal,
                    width,
                    height,
                )
                .map_err(|_| refusal("invalid resized source corner"))?;
                if radius_nm.integer_nm().ok() != Some(resized.copper_radius_nm) {
                    return Err(refusal(
                        "source corner differs from frozen process aperture",
                    ));
                }
                PadShape::SourceRoundRect(resized)
            } else if let EffectiveProcessAperture::RoundRect { radius_nm, .. } = geometry {
                let expected = crate::board::nominal_geometry::Rational::new(
                    i128::from(width.min(height)) * i128::from(pad.roundrect_rratio_ppm),
                    1_000_000,
                )
                .map_err(|_| refusal("invalid rounded process corner ratio"))?;
                if *radius_nm != crate::board::quadratic3::Quadratic3::rational(expected) {
                    return Err(refusal(
                        "rounded process corner differs from frozen aperture",
                    ));
                }
                PadShape::RoundRect
            } else {
                PadShape::Rect
            };
            (pad.width, pad.height) = if process.rotation.rem_euclid(180) == 90 {
                (height, width)
            } else {
                (width, height)
            };
            if let PadShape::ChamferedRoundRect(chamfer) = &copper.shape {
                if chamfer.has_cut() && (width, height) != (copper.width, copper.height) {
                    return Err(refusal(
                        "resized chamfered process contour requires its own resolved setback",
                    ));
                }
                (pad.width, pad.height) = (width, height);
                pad.rotation = process.rotation;
                pad.shape = chamfer.shape();
            }
        }
    }
    // Offsets are already resolved; the legacy writer receives the exact aperture.
    pad.solder_mask_margin_nm = 0;
    pad.solder_paste_margin_nm = 0;
    pad.solder_paste_margin_ratio_ppm = 0;
    if !matches!(pad.shape, PadShape::Polygon(_)) {
        super::ProcessFlashAperture::from_pad(&pad)?;
    }
    Ok(Some(pad))
}

/// Project the source-offset mask whose absolute corner radius is independent of copper.
pub fn offset_mask_flash_for_layer(
    process: &PlacedProcessGeometry,
    copper: &PlacedPad,
    layer: LayerId,
) -> Result<Option<super::StencilFlash>, ExportError> {
    let EffectiveProcessAperture::RoundRect {
        width_nm,
        height_nm,
        radius_nm,
    } = &process.effective.mask
    else {
        return Ok(None);
    };
    if copper.shape != PadShape::Rect || !process.membership.mask_layers.contains(&layer) {
        return Ok(None);
    }
    let refuse = || ExportError::RefusedProcessGeometry {
        source_id: process.pad_id,
        reason: "unrepresentable source-offset rectangular mask".into(),
    };
    if process.pad_id != copper.uuid || process.rotation.rem_euclid(90) != 0 {
        return Err(refuse());
    }
    let width = width_nm.integer_nm().map_err(|_| refuse())?;
    let height = height_nm.integer_nm().map_err(|_| refuse())?;
    let radius =
        super::FlashRadius::from_positive_nm(radius_nm.integer_nm().map_err(|_| refuse())?)
            .filter(|r| r.fits(width.min(height)))
            .ok_or_else(refuse)?;
    let (width, height) = if process.rotation.rem_euclid(180) == 90 {
        (height, width)
    } else {
        (width, height)
    };
    Ok(Some(super::StencilFlash {
        kind: super::ProcessFlashKind::Pad,
        source: copper.uuid,
        placement: copper.package,
        position: Point {
            x: process.center_nm[0].integer_nm().map_err(|_| refuse())?,
            y: process.center_nm[1].integer_nm().map_err(|_| refuse())?,
        },
        aperture: super::ProcessFlashAperture::RoundRect(width, height, radius),
    }))
}

/// Project a frozen footprint-local stencil window onto its actual paste face.
pub fn stencil_window_for_layer(
    window: &crate::pool::StencilWindow,
    placement: &crate::board::PlacedPackage,
    capability: &crate::pool::process::ProcessSourceCapability,
    layer: LayerId,
) -> Result<Option<super::StencilFlash>, ExportError> {
    process_opening_for_layer(window, placement, capability, layer, true)
}

pub fn process_opening_for_layer(
    window: &crate::pool::ProcessOpening,
    placement: &crate::board::PlacedPackage,
    capability: &crate::pool::process::ProcessSourceCapability,
    layer: LayerId,
    paste: bool,
) -> Result<Option<super::StencilFlash>, ExportError> {
    use crate::pool::PadstackAperture as A;
    let back = placement.layer != capability.front.copper_layer;
    let refuse = |reason: &str| ExportError::RefusedProcessGeometry {
        source_id: window.uuid,
        reason: reason.into(),
    };
    if window
        .face
        .process_layer(placement.layer, capability, paste)
        .map_err(|e| refuse(&e.to_string()))?
        != layer
    {
        return Ok(None);
    }
    let position = crate::substrate::component_pad_source::place_cardinal_point(
        window.center,
        placement,
        back,
    )
    .map_err(|e| refuse(&e.to_string()))?;
    let angle = window.rotation.rem_euclid(360);
    let rotation = placement.rotation.rem_euclid(360) + if back { -angle } else { angle };
    let aperture = match window.aperture {
        A::SourceRoundRect {
            width_nm,
            height_nm,
            ref corner,
        } => super::ProcessFlashAperture::source_rounded(
            width_nm,
            height_nm,
            corner,
            rotation,
            window.uuid,
        )?,
        A::Polygon(_) => return Err(refuse("polygon process opening requires a region")),
        A::Circle { diameter_nm } if diameter_nm > 0 => {
            super::ProcessFlashAperture::Circle(diameter_nm)
        }
        A::Circle { .. } => return Err(refuse("nonpositive window diameter")),
        A::Rect {
            width_nm,
            height_nm,
        } => {
            super::ProcessFlashAperture::rectangular(width_nm, height_nm, 0, rotation, window.uuid)?
        }
        A::RoundRect {
            width_nm,
            height_nm,
            rratio_ppm,
            ref chamfer,
        } => {
            let mut oriented = chamfer.clone();
            if back {
                oriented.reflect_x();
            }
            super::ProcessFlashAperture::chamfered(
                width_nm,
                height_nm,
                rratio_ppm,
                &oriented,
                rotation,
                window.uuid,
            )?
        }
    };
    Ok(Some(super::StencilFlash {
        kind: if paste {
            super::ProcessFlashKind::StencilWindow
        } else {
            super::ProcessFlashKind::MaskOpening
        },
        source: window.uuid,
        placement: placement.uuid,
        position,
        aperture,
    }))
}
