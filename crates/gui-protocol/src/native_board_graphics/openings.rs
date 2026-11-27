//! Display sampling for independent openings. Source and CAM retain exact geometry.
use super::*;
use eda_engine::{
    board::PlacedPackage,
    pool::{PadstackAperture, ProcessOpening},
};

pub(crate) fn opening_path(
    opening: &ProcessOpening,
    placement: Option<(&PlacedPackage, bool)>,
) -> Vec<PointNm> {
    aperture_path(
        &opening.aperture,
        opening.center,
        opening.rotation,
        placement,
    )
}

pub(crate) fn aperture_path(
    aperture: &PadstackAperture,
    center: Point,
    rotation: i32,
    placement: Option<(&PlacedPackage, bool)>,
) -> Vec<PointNm> {
    use std::f64::consts::FRAC_PI_2;
    let (sin, cos) = f64::from(rotation.rem_euclid(360)).to_radians().sin_cos();
    let (world_sin, world_cos) = placement.map_or((0., 1.), |(p, _)| {
        f64::from(p.rotation.rem_euclid(360)).to_radians().sin_cos()
    });
    let transform = |x: f64, y: f64| {
        let src_x = center.x as f64 + cos * x - sin * y;
        let src_y = center.y as f64 + sin * x + cos * y;
        let (x, y) = if let Some((p, back)) = placement {
            let x = if back { -src_x } else { src_x };
            (
                p.position.x as f64 + world_cos * x - world_sin * src_y,
                p.position.y as f64 + world_sin * x + world_cos * src_y,
            )
        } else {
            (src_x, src_y)
        };
        PointNm {
            x: x.round() as i64,
            y: y.round() as i64,
        }
    };
    let (width, height, radius) = match *aperture {
        PadstackAperture::Polygon(ref land) => {
            let mut points: Vec<_> = land
                .boundary
                .vertices
                .iter()
                .map(|vertex| transform(vertex.x as f64, vertex.y as f64))
                .collect();
            if points.first() != points.last() {
                points.push(points[0]);
            }
            return points;
        }
        PadstackAperture::Circle { diameter_nm } => {
            (diameter_nm, diameter_nm, diameter_nm as f64 / 2.)
        }
        PadstackAperture::Rect {
            width_nm,
            height_nm,
        } => (width_nm, height_nm, 0.),
        PadstackAperture::SourceRoundRect {
            width_nm,
            height_nm,
            ref corner,
        } => (width_nm, height_nm, corner.copper_radius_nm as f64),
        PadstackAperture::RoundRect {
            width_nm,
            height_nm,
            rratio_ppm,
            ref chamfer,
        } if chamfer.has_cut() => {
            let mut points: Vec<_> = crate::placed_pad_projection::chamfer_outline(
                chamfer,
                [width_nm, height_nm],
                rratio_ppm,
                PointNm { x: 0, y: 0 },
                0,
            )
            .into_iter()
            .map(|p| transform(p.x as f64, p.y as f64))
            .collect();
            if let Some(first) = points.first().copied() {
                points.push(first);
            }
            return points;
        }
        PadstackAperture::RoundRect {
            width_nm,
            height_nm,
            rratio_ppm,
            ..
        } => (
            width_nm,
            height_nm,
            width_nm.min(height_nm) as f64 * f64::from(rratio_ppm) / 1_000_000.,
        ),
    };
    let (hw, hh) = (width as f64 / 2., height as f64 / 2.);
    let mut points = Vec::new();
    for (index, (dx, dy)) in [(1., -1.), (1., 1.), (-1., 1.), (-1., -1.)]
        .into_iter()
        .enumerate()
    {
        let steps = if radius == 0. { 0 } else { 12 };
        for step in 0..=steps {
            let angle = (index as f64 - 1. + f64::from(step) / 12.) * FRAC_PI_2;
            let x = dx * (hw - radius) + radius * angle.cos();
            let y = dy * (hh - radius) + radius * angle.sin();
            let point = transform(x, y);
            if points.last() != Some(&point) {
                points.push(point);
            }
        }
    }
    if points.len() > 1 && points.first() != points.last() {
        points.push(points[0]);
    }
    points
}

pub(super) fn project(
    board: &Value,
    result: &mut Vec<BoardGraphicPrimitive>,
) -> anyhow::Result<()> {
    for (id, pads) in board["component_pads"].as_object().into_iter().flatten() {
        let Some(pad) = pads.as_array().and_then(|p| p.first()) else {
            continue;
        };
        let snapshot = &pad["source_binding"]["process_snapshot"];
        let features = &snapshot["raw_footprint"];
        if !["mounting_holes", "mask_openings", "stencil_windows"]
            .iter()
            .any(|f| features[*f].as_array().is_some_and(|a| !a.is_empty()))
        {
            continue;
        }
        let frozen: eda_engine::substrate::component_pad_source::process::FrozenProcessSnapshot =
            serde_json::from_value(snapshot.clone())?;
        let package: PlacedPackage = serde_json::from_value(board["packages"][id].clone())?;
        let back = package.layer != frozen.capability.front.copper_layer;
        let mut show = |kind: &str, uuid: uuid::Uuid, layer: i32, path: Vec<PointNm>| {
            result.push(BoardGraphicPrimitive {
                object_id: format!("{kind}:{}:{uuid}:{layer}", package.uuid),
                source_object_uuid: id.clone(),
                object_kind: "footprint".into(),
                primitive_kind: "polygon".into(),
                layer_id: layer_id(layer),
                path,
                holes: Vec::new(),
                width_nm: None,
            });
        };
        for (field, paste) in [("mask_openings", false), ("stencil_windows", true)] {
            for raw in features[field].as_array().into_iter().flatten() {
                let opening: ProcessOpening = serde_json::from_value(raw.clone())?;
                let layer = opening
                    .face
                    .process_layer(package.layer, &frozen.capability, paste)?;
                show(
                    field,
                    opening.uuid,
                    layer,
                    opening_path(&opening, Some((&package, back))),
                );
            }
        }
        for raw in features["mounting_holes"].as_array().into_iter().flatten() {
            let hole: eda_engine::pool::MountingHole = serde_json::from_value(raw.clone())?;
            if let Some(diameter) = frozen.mounting_mask_diameter(&hole)? {
                let aperture = hole.aperture(diameter)?;
                let path = aperture_path(&aperture, hole.center, 0, Some((&package, back)));
                for face in [&frozen.capability.front, &frozen.capability.back] {
                    let layer = face
                        .mask_layer
                        .ok_or_else(|| anyhow::anyhow!("mounting hole mask face is unavailable"))?;
                    show("mounting_hole_mask", hole.uuid, layer, path.clone());
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use eda_engine::pool::FootprintFace;
    use uuid::Uuid;
    #[test]
    fn private_opening_moves_and_rotates_with_mirrored_placement() {
        let opening = ProcessOpening {
            uuid: Uuid::from_u128(2),
            face: FootprintFace::Front,
            center: Point::new(4_000_000, 2_000_000),
            rotation: 0,
            aperture: PadstackAperture::Rect {
                width_nm: 1_000_000,
                height_nm: 500_000,
            },
        };
        let package = PlacedPackage {
            uuid: Uuid::from_u128(3),
            part: Uuid::nil(),
            package: Uuid::nil(),
            reference: "U1".into(),
            value: String::new(),
            position: Point::new(20_000_000, 35_000_000),
            rotation: 90,
            layer: 31,
            locked: false,
        };
        let path = opening_path(&opening, Some((&package, true)));
        assert_eq!(path.len(), 5);
        assert_eq!(path.first(), path.last());
        assert_eq!(
            (
                path.iter().map(|p| p.x).min(),
                path.iter().map(|p| p.x).max()
            ),
            (Some(17_750_000), Some(18_250_000))
        );
        assert_eq!(
            (
                path.iter().map(|p| p.y).min(),
                path.iter().map(|p| p.y).max()
            ),
            (Some(30_500_000), Some(31_500_000))
        );
    }
}
