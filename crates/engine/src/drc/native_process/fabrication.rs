//! Fabrication warnings use each occupied aperture on its resolved physical layer.
use super::{DrcLocation, DrcSeverity, DrcViolation, PlacedProcessGeometry, finding, location};
use crate::board::{
    nominal_geometry::{GeometryError, Rational},
    quadratic3::Quadratic3 as Q,
};
use crate::ir::geometry::LayerId;
use crate::pool::process::EffectiveProcessAperture as Aperture;
use serde_json::Value;
use uuid::Uuid;

mod mask_web;
mod paste_release;
use mask_web::MaskOpening;

type Check<T> = Result<T, GeometryError>;
fn number(n: i64) -> Q {
    Q::rational(Rational::integer(n.into()))
}

// Diagnostic display only; all threshold comparisons use checked arithmetic.
fn approximate(value: Q) -> f64 {
    let ratio = |r: Rational| r.numerator as f64 / r.denominator as f64;
    ratio(value.a) + ratio(value.b) * 3.0_f64.sqrt()
}

#[derive(Clone, Copy)]
struct Shape {
    width: Q,
    height: Q,
    radius: Q,
}

impl Shape {
    fn from_aperture(aperture: &Aperture) -> Check<Self> {
        let (width, height, radius) = match *aperture {
            Aperture::Rect {
                width_nm,
                height_nm,
            } => (width_nm, height_nm, number(0)),
            Aperture::RoundRect {
                width_nm,
                height_nm,
                radius_nm,
            } => (width_nm, height_nm, radius_nm),
            Aperture::Circle { diameter_nm } => {
                (diameter_nm, diameter_nm, diameter_nm.div(number(2))?)
            }
            _ => return Err(GeometryError::UnsupportedPadGeometry),
        };
        let diameter = radius.mul(number(2))?;
        if width.sign()? <= 0
            || height.sign()? <= 0
            || radius.sign()? < 0
            || width.sub(diameter)?.sign()? < 0
            || height.sub(diameter)?.sign()? < 0
        {
            return Err(GeometryError::InvalidWidth);
        }
        Ok(Self {
            width,
            height,
            radius,
        })
    }
}

pub(super) struct FabricationChecks {
    mask_web: Option<i64>,
    thickness: Option<i64>,
    mask: Vec<MaskOpening>,
    needs_mask: bool,
    needs_paste: bool,
}

impl FabricationChecks {
    pub(super) fn new(board: &Value) -> Self {
        Self {
            mask_web: board["pad_expansion_setup"]["solder_mask_min_width_nm"]
                .as_i64()
                .filter(|v| *v > 0),
            thickness: board["stencil_thickness_nm"].as_i64().filter(|v| *v > 0),
            mask: Vec::new(),
            needs_mask: false,
            needs_paste: false,
        }
    }

    pub(super) fn add(
        &mut self,
        process: &PlacedProcessGeometry,
        board: &Value,
        package: Uuid,
        pad: &str,
        out: &mut Vec<DrcViolation>,
    ) {
        let label = format!(
            "{}.{}",
            board["packages"][package.to_string()]["reference"]
                .as_str()
                .unwrap_or("?"),
            pad
        );
        if !process.membership.paste_layers.is_empty() {
            self.needs_paste = true;
            if let Some(foil) = self.thickness {
                match paste_release::check(&process.effective.paste, foil) {
                    Ok(Some(message)) => out.push(finding(
                        process.pad_id,
                        DrcSeverity::Warning,
                        "stencil_paste_release",
                        format!("{label}: {message}"),
                        location(process),
                    )),
                    Ok(None) => (),
                    Err(error) => out.push(finding(
                        process.pad_id,
                        DrcSeverity::Warning,
                        "stencil_paste_release_unchecked",
                        format!("{label}: paste release geometry unavailable ({error:?})"),
                        location(process),
                    )),
                }
            }
        }
        for layer in &process.membership.mask_layers {
            self.needs_mask = true;
            if self.mask_web.is_none() {
                continue;
            }
            match MaskOpening::new(process, *layer, &label) {
                Ok(opening) => self.mask.push(opening),
                Err(error) => out.push(finding(
                    process.pad_id,
                    DrcSeverity::Warning,
                    "solder_mask_web_unchecked",
                    format!("{label}: mask web geometry unavailable on L{layer} ({error:?})"),
                    location(process),
                )),
            }
        }
    }

    pub(super) fn finish(self, board_id: Uuid, out: &mut Vec<DrcViolation>) {
        if self.needs_paste && self.thickness.is_none() {
            out.push(finding(
                board_id,
                DrcSeverity::Warning,
                "stencil_thickness_unspecified",
                "Paste release needs the actual stencil thickness in Project Preferences".into(),
                None,
            ));
        }
        if let Some(web) = self.mask_web {
            mask_web::compare(self.mask, web, out);
        } else if self.needs_mask {
            out.push(finding(
                board_id,
                DrcSeverity::Warning,
                "solder_mask_web_unspecified",
                "Mask web check needs a positive minimum from the selected fabrication process"
                    .into(),
                None,
            ));
        }
    }
}
