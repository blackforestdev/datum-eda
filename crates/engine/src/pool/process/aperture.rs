//! Derive each declared process opening using its own aperture semantics.
use super::*;

pub(super) fn effective_aperture(
    copper: Option<&PadstackAperture>,
    enabled: bool,
    margin: i64,
    ratio: DimensionRatio,
    process: &str,
) -> Result<EffectiveProcessAperture, EngineError> {
    if !enabled {
        return Ok(EffectiveProcessAperture::Suppressed);
    }
    let dimension = |nm: i64| -> Result<Quadratic3, EngineError> {
        if nm <= 0 {
            return Err(error(&format!("{process}: nonpositive copper dimension")));
        }
        let result = ratio
            .dimension(nm, margin)
            .map_err(|_| error(&format!("{process}: dimension arithmetic overflow")))?;
        if result.numerator <= 0 {
            return Err(error(&format!("{process}: collapsed aperture")));
        }
        if result
            .compare(Rational::integer(i128::from(i64::MAX)))
            .map_err(|_| error(&format!("{process}: dimension arithmetic overflow")))?
            == std::cmp::Ordering::Greater
        {
            return Err(error(&format!(
                "{process}: dimension exceeds native nanometre domain"
            )));
        }
        Ok(Quadratic3::rational(result))
    };
    match copper.ok_or_else(|| error(&format!("{process}: missing copper aperture")))? {
        PadstackAperture::Polygon(land) => {
            land.validate()
                .map_err(|e| error(&format!("{process}: invalid polygon land: {e:?}")))?;
            if margin != 0
                || !matches!(ratio, DimensionRatio::Whole(0) | DimensionRatio::PerEdge(0))
            {
                return Err(error(&format!(
                    "{process}: polygon margin or relative scaling requires an exact offset contour"
                )));
            }
            Ok(EffectiveProcessAperture::Polygon {
                boundary: land.boundary.clone(),
            })
        }
        PadstackAperture::Circle { diameter_nm } => Ok(EffectiveProcessAperture::Circle {
            diameter_nm: dimension(*diameter_nm)?,
        }),
        PadstackAperture::Rect {
            width_nm,
            height_nm,
        } => Ok(EffectiveProcessAperture::Rect {
            width_nm: dimension(*width_nm)?,
            height_nm: dimension(*height_nm)?,
        }),
        PadstackAperture::SourceRoundRect {
            width_nm,
            height_nm,
            corner,
        } => {
            let width = dimension(*width_nm)?;
            let height = dimension(*height_nm)?;
            let opening = [width, height].map(|axis| {
                axis.integer_nm().map_err(|_| {
                    error(&format!(
                        "{process}: resized source dimensions must be integer nanometres"
                    ))
                })
            });
            let [w, h] = opening;
            let radius = corner
                .opening_radius_nm([*width_nm, *height_nm], [w?, h?])
                .map_err(|e| error(&format!("{process}: invalid source corner: {e:?}")))?;
            Ok(EffectiveProcessAperture::RoundRect {
                width_nm: width,
                height_nm: height,
                radius_nm: Quadratic3::rational(Rational::integer(radius.into())),
            })
        }
        PadstackAperture::RoundRect {
            width_nm,
            height_nm,
            rratio_ppm,
            ..
        } => {
            if *rratio_ppm > 500_000 {
                return Err(error(&format!(
                    "{process}: roundrect ratio exceeds half the shorter side"
                )));
            }
            let width = dimension(*width_nm)?;
            let height = dimension(*height_nm)?;
            let short = if width
                .a
                .compare(height.a)
                .map_err(|_| error("rounded dimension comparison overflow"))?
                .is_gt()
            {
                height.a
            } else {
                width.a
            };
            let radius = Rational::new(i128::from(*rratio_ppm), 1_000_000)
                .and_then(|ratio| short.checked_mul(ratio))
                .map_err(|_| error(&format!("{process}: corner-radius arithmetic overflow")))?;
            Ok(EffectiveProcessAperture::RoundRect {
                width_nm: width,
                height_nm: height,
                radius_nm: Quadratic3::rational(radius),
            })
        }
    }
}
