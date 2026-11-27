//! Display contour of an oriented native pad. Fabrication uses exact macro geometry.
use super::PointNm;
use eda_engine::pool::{PadChamfer, PadCorner};
pub(crate) fn outline(
    chamfer: &PadChamfer,
    size: [i64; 2],
    round_ratio: u32,
    center: PointNm,
    rotation: i32,
) -> Vec<PointNm> {
    let radius = size[0].min(size[1]) as f64 * f64::from(round_ratio) / 1_000_000.;
    outline_with_radius(chamfer, size, radius, center, rotation)
}

pub(crate) fn outline_with_radius(
    chamfer: &PadChamfer,
    size: [i64; 2],
    r: f64,
    center: PointNm,
    rotation: i32,
) -> Vec<PointNm> {
    let [w, h] = size.map(|v| v as f64);
    let c = w.min(h) * f64::from(chamfer.chamfer_ratio.unwrap_or_default()) / 1_000_000.;
    let (sin, cos) = f64::from(rotation).to_radians().sin_cos();
    let mut result = Vec::new();
    for (i, corner) in PadCorner::ALL.into_iter().enumerate() {
        let (sx, sy) = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)][i];
        let cut = c > 0.
            && chamfer
                .chamfered_corners
                .as_ref()
                .is_some_and(|set| set.contains(&corner));
        let radius = if cut { c } else { r };
        let steps = if cut || radius == 0. { 1 } else { 12 };
        for step in 0..=steps {
            let angle =
                (2. + i as f64 + f64::from(step) / f64::from(steps)) * std::f64::consts::FRAC_PI_2;
            let x = sx * (w / 2. - radius) + radius * angle.cos();
            let y = sy * (h / 2. - radius) + radius * angle.sin();
            result.push(PointNm {
                x: center.x.saturating_add((x * cos - y * sin).round() as i64),
                y: center.y.saturating_add((x * sin + y * cos).round() as i64),
            });
        }
    }
    result.dedup();
    result
}
