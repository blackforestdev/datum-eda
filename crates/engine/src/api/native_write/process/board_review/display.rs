use crate::board::{nominal_geometry::Rational, quadratic3::Quadratic3};
use crate::pool::process::EffectiveProcessAperture;
fn rational(n: Rational) -> String {
    if n.denominator == 1 {
        n.numerator.to_string()
    } else {
        format!("{}/{}", n.numerator, n.denominator)
    }
}
fn length(n: &Quadratic3) -> String {
    if n.b.numerator == 0 {
        rational(n.a)
    } else {
        format!("{} + {}√3", rational(n.a), rational(n.b))
    }
}
pub(super) fn opening(a: &EffectiveProcessAperture, layers: &[i32]) -> String {
    if layers.is_empty() && !matches!(a, EffectiveProcessAperture::Suppressed) {
        return "No opening on this face".into();
    }
    match a {
        EffectiveProcessAperture::Suppressed => "Suppressed".into(),
        EffectiveProcessAperture::Polygon { boundary } => {
            format!("Polygon, {} vertices", boundary.vertices.len())
        }
        EffectiveProcessAperture::Circle { diameter_nm } => format!("Ø {} nm", length(diameter_nm)),
        EffectiveProcessAperture::Rect {
            width_nm,
            height_nm,
        }
        | EffectiveProcessAperture::RoundRect {
            width_nm,
            height_nm,
            ..
        } => format!("{} × {} nm", length(width_nm), length(height_nm)),
    }
}
