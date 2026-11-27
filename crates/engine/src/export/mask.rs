use super::{ExportError, format_coord, format_mm_6};
use crate::board::{PadShape, PlacedPad};
use crate::ir::geometry::{LayerId, Point};
use std::collections::{BTreeMap, BTreeSet};

// Parameters are width, height and corner radius in mm. The strictly rounded
// case has two positive central rectangles and four circular corner flashes.
#[path = "chamfer.rs"]
mod chamfer;
pub use chamfer::chamfer_macro;
pub const ROUNDRECT_MACRO: &str = "%AMDatumRoundRect*\n$4=$1/2-$3*\n$5=$2/2-$3*\n21,1,$1-2x$3,$2,0,0,0*\n21,1,$1,$2-2x$3,0,0,0*\n1,1,2x$3,$4,$5,0*\n1,1,2x$3,0-$4,$5,0*\n1,1,2x$3,$4,0-$5,0*\n1,1,2x$3,0-$4,0-$5,0*\n%";

/// A rounded flash radius is a nanometre dimension times a parts-per-million
/// ratio. Aperture parameters are decimals independent of the XY coordinate grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct FlashRadius(i128);

impl FlashRadius {
    pub(super) fn from_positive_nm(nm: i64) -> Option<Self> {
        (nm > 0).then(|| Self(i128::from(nm) * 1_000_000))
    }

    pub const ZERO: Self = Self(0);
    pub fn from_mm(text: &str) -> Option<Self> {
        let (whole, frac) = text.split_once('.').unwrap_or((text, ""));
        if whole.is_empty()
            || !whole
                .bytes()
                .chain(frac.bytes())
                .all(|c| c.is_ascii_digit())
            || frac.len() > 12
        {
            return None;
        }
        let units = whole.parse::<i128>().ok()?.checked_mul(1_000_000_000_000)?;
        let fractional = if frac.is_empty() {
            0
        } else {
            frac.parse::<i128>().ok()? * 10_i128.pow(12 - frac.len() as u32)
        };
        let r = units.checked_add(fractional)?;
        (r > 0 && r <= i128::from(i64::MAX) * 1_000_000).then_some(Self(r))
    }

    pub fn fits(self, short_side_nm: i64) -> bool {
        self.0 * 2 < i128::from(short_side_nm) * 1_000_000
    }

    pub fn integer_nm(self) -> Option<i64> {
        (self.0 % 1_000_000 == 0).then_some((self.0 / 1_000_000) as i64)
    }

    pub fn mm(self) -> String {
        if let Some(nm) = self.integer_nm() {
            return format_mm_6(nm);
        }
        format!(
            "{}.{:012}",
            self.0 / 1_000_000_000_000,
            self.0 % 1_000_000_000_000
        )
        .trim_end_matches('0')
        .to_owned()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ProcessFlashAperture {
    Circle(i64),
    Rect(i64, i64),
    Obround(i64, i64),
    RoundRect(i64, i64, FlashRadius),
    Chamfered(i64, i64, FlashRadius, FlashRadius, u8),
}
impl ProcessFlashAperture {
    pub fn from_pad(pad: &PlacedPad) -> Result<Self, ExportError> {
        if matches!(pad.shape, PadShape::Polygon(_)) {
            return Err(ExportError::RefusedProcessGeometry {
                source_id: pad.uuid,
                reason: "polygon needs a Gerber region".into(),
            });
        }
        let (w, h) = (pad.width, pad.height);
        if pad.shape == PadShape::Circle {
            return if pad.diameter > 0 {
                Ok(Self::Circle(pad.diameter))
            } else {
                Err(ExportError::InvalidPadDiameter)
            };
        }
        if let PadShape::SourceRoundRect(corner) = &pad.shape {
            return Self::source_rounded(w, h, corner, pad.rotation, pad.uuid);
        }
        if let PadShape::ChamferedRoundRect(chamfer) = &pad.shape {
            return Self::chamfered(
                w,
                h,
                pad.roundrect_rratio_ppm,
                chamfer,
                pad.rotation,
                pad.uuid,
            );
        }
        let (ratio, rotation) = match pad.shape {
            PadShape::RoundRect => (pad.roundrect_rratio_ppm, pad.rotation),
            PadShape::Oval => (500_000, pad.rotation),
            _ => (0, 0),
        };
        Self::rectangular(w, h, ratio, rotation, pad.uuid)
    }
    pub(super) fn chamfered(
        w: i64,
        h: i64,
        rounded_ratio: u32,
        chamfer: &crate::pool::PadChamfer,
        rotation: i32,
        id: uuid::Uuid,
    ) -> Result<Self, ExportError> {
        let rounded = Self::rectangular(w, h, rounded_ratio, rotation, id)?;
        if !chamfer.has_cut() {
            return Ok(rounded);
        }
        let ratio = chamfer.chamfer_ratio.unwrap_or_default();
        if ratio > 500_000 || rotation.rem_euclid(90) != 0 {
            return Err(ExportError::InvalidAperture);
        }
        let quarter = rotation.div_euclid(90);
        let mut mask = 0;
        for corner in chamfer.chamfered_corners.iter().flatten() {
            mask |= 1 << (corner.transformed(quarter, false) as u8);
        }
        let short = i128::from(w.min(h));
        let (w, h) = if quarter.rem_euclid(2) == 1 {
            (h, w)
        } else {
            (w, h)
        };
        Ok(Self::Chamfered(
            w,
            h,
            FlashRadius(short * i128::from(rounded_ratio)),
            FlashRadius(short * i128::from(ratio)),
            mask,
        ))
    }

    pub(super) fn source_rounded(
        w: i64,
        h: i64,
        corner: &crate::pool::SourceCornerRadius,
        rotation: i32,
        source_id: uuid::Uuid,
    ) -> Result<Self, ExportError> {
        corner
            .validate(w, h)
            .map_err(|_| ExportError::InvalidAperture)?;
        let radius = corner.copper_radius_nm;
        if radius == 0 || i128::from(radius) * 2 == i128::from(w.min(h)) {
            return Self::rectangular(
                w,
                h,
                if radius == 0 { 0 } else { 500_000 },
                rotation,
                source_id,
            );
        }
        let Self::Rect(w, h) = Self::rectangular(w, h, 0, rotation, source_id)? else {
            return Err(ExportError::InvalidAperture);
        };
        Ok(Self::RoundRect(
            w,
            h,
            FlashRadius::from_positive_nm(radius).ok_or(ExportError::InvalidAperture)?,
        ))
    }
    pub(super) fn rectangular(
        w: i64,
        h: i64,
        ratio: u32,
        rotation: i32,
        source_id: uuid::Uuid,
    ) -> Result<Self, ExportError> {
        if w <= 0 {
            return Err(ExportError::InvalidPadWidth);
        }
        if h <= 0 {
            return Err(ExportError::InvalidPadHeight);
        }
        let (w, h) = match rotation.rem_euclid(180) {
            0 => (w, h),
            90 => (h, w),
            _ if ratio == 500_000 && w == h => (w, h),
            _ => {
                return Err(ExportError::RefusedProcessGeometry {
                    source_id,
                    reason: "aperture rotation cannot be represented exactly".into(),
                });
            }
        };
        match ratio {
            0 => Ok(Self::Rect(w, h)),
            500_000 if w == h => Ok(Self::Circle(w)),
            500_000 => Ok(Self::Obround(w, h)),
            1..500_000 => {
                let scaled = i128::from(w.min(h)) * i128::from(ratio);
                Ok(Self::RoundRect(w, h, FlashRadius(scaled)))
            }
            _ => Err(ExportError::InvalidAperture),
        }
    }
    pub(super) fn append_definition(self, code: usize, lines: &mut Vec<String>) {
        let mm = format_mm_6;
        let definition = match self {
            Self::Circle(d) => format!("C,{}", mm(d)),
            Self::Rect(w, h) => format!("R,{}X{}", mm(w), mm(h)),
            Self::Obround(w, h) => format!("O,{}X{}", mm(w), mm(h)),
            Self::RoundRect(w, h, r) => format!("DatumRoundRect,{}X{}X{}", mm(w), mm(h), r.mm()),
            Self::Chamfered(w, h, r, c, mask) => {
                lines.push(chamfer_macro(code, mask, r.0 != 0));
                format!(
                    "DatumChamfer{code}M{mask}R{},{}X{}X{}X{}",
                    u8::from(r.0 != 0),
                    mm(w),
                    mm(h),
                    r.mm(),
                    c.mm()
                )
            }
        };
        lines.push(format!("%ADD{code}{definition}*%"));
    }
}

pub fn render_rs274x_soldermask_layer(
    layer_id: LayerId,
    pads: &[PlacedPad],
) -> Result<String, ExportError> {
    render_layer("soldermask", layer_id, pads, true, &[])
}
pub fn render_rs274x_paste_layer(
    layer_id: LayerId,
    pads: &[PlacedPad],
) -> Result<String, ExportError> {
    render_layer("paste", layer_id, pads, true, &[])
}
pub fn render_legacy_process_layer(
    layer_id: LayerId,
    pads: &[PlacedPad],
    paste: bool,
) -> Result<String, ExportError> {
    render_layer(
        if paste { "paste" } else { "soldermask" },
        layer_id,
        pads,
        false,
        &[],
    )
}
pub fn render_mask_with_openings(
    layer: LayerId,
    pads: &[PlacedPad],
    openings: &[StencilFlash],
) -> Result<String, ExportError> {
    render_layer("soldermask", layer, pads, true, openings)
}
pub fn render_paste_with_windows(
    layer: LayerId,
    pads: &[PlacedPad],
    windows: &[StencilFlash],
) -> Result<String, ExportError> {
    render_layer("paste", layer, pads, true, windows)
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProcessFlashKind {
    Pad,
    MaskOpening,
    MountingHoleMask,
    StencilWindow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StencilFlash {
    pub kind: ProcessFlashKind,
    pub source: uuid::Uuid,
    pub placement: uuid::Uuid,
    pub position: Point,
    pub aperture: ProcessFlashAperture,
}
fn render_layer(
    kind: &str,
    layer_id: LayerId,
    pads: &[PlacedPad],
    exact: bool,
    windows: &[StencilFlash],
) -> Result<String, ExportError> {
    let aperture = |pad: &PlacedPad| {
        let legacy_rectangle = matches!(
            pad.shape,
            PadShape::Oval | PadShape::RoundRect | PadShape::SourceRoundRect(_)
        ) || matches!(&pad.shape, PadShape::ChamferedRoundRect(c) if !c.has_cut());
        if !exact && legacy_rectangle {
            let mut outline = pad.clone();
            outline.shape = PadShape::Rect;
            ProcessFlashAperture::from_pad(&outline)
        } else {
            ProcessFlashAperture::from_pad(pad)
        }
    };
    let mut regions = BTreeMap::new();
    let mut apertures = BTreeSet::new();
    for pad in pads {
        if exact && matches!(pad.shape, PadShape::Polygon(_)) {
            let region = crate::board::occupied_copper::polygon_pad_boundary(pad)
                .map_err(|e| ExportError::RefusedProcessGeometry {
                    source_id: pad.uuid,
                    reason: format!("invalid polygon process contour: {e:?}"),
                })?
                .ok_or(ExportError::InvalidAperture)?;
            if !super::copper::region_in_range(&region) {
                return Err(ExportError::RefusedProcessGeometry {
                    source_id: pad.uuid,
                    reason: "polygon opening outside FS46 range".into(),
                });
            }
            regions.insert(pad.uuid, region);
        } else {
            apertures.insert(aperture(pad)?);
        }
    }
    apertures.extend(windows.iter().map(|w| w.aperture));
    let mut lines = vec![
        format!("G04 datum-eda native {kind} layer {layer_id}*"),
        "%FSLAX46Y46*%".into(),
        "%MOMM*%".into(),
        "%LPD*%".into(),
    ];
    if apertures
        .iter()
        .any(|a| matches!(a, ProcessFlashAperture::RoundRect(..)))
    {
        lines.push(ROUNDRECT_MACRO.into());
    }
    let mut codes = BTreeMap::new();
    for (code, aperture) in (10..).zip(apertures) {
        aperture.append_definition(code, &mut lines);
        codes.insert(aperture, code);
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
            super::copper::append_region(&mut lines, region);
            continue;
        }
        let code = codes[&aperture(&pad)?];
        lines.push(format!("D{code}*"));
        lines.push(format!(
            "X{}Y{}D03*",
            format_coord(pad.position.x),
            format_coord(pad.position.y)
        ));
    }
    let mut windows: Vec<_> = windows.iter().collect();
    windows.sort_by_key(|w| (w.placement, w.source));
    for window in windows {
        lines.push(format!("D{}*", codes[&window.aperture]));
        lines.push(format!(
            "X{}Y{}D03*",
            format_coord(window.position.x),
            format_coord(window.position.y)
        ));
    }
    lines.push("M02*".into());
    Ok(lines.join("\n") + "\n")
}
