//! Opening area divided by wall area (perimeter × foil thickness), and minimum
//! width divided by foil thickness. Shapes with unknown boundaries stay unqualified.
use super::*;

pub(super) fn check(aperture: &Aperture, foil_nm: i64) -> Check<Option<String>> {
    let shape = Shape::from_aperture(aperture)?;
    let foil = number(foil_nm);
    let width = if shape.width.compare(shape.height)?.is_le() {
        shape.width
    } else {
        shape.height
    };
    let aspect = width.div(foil)?;
    let aspect_fails = aspect.mul(number(2))?.compare(number(3))?.is_lt();
    // A = wh + (π−4)r² and P = 2(w+h) + 2(π−4)r.
    // A−0.66·P·t is linear in π. Bound π with decimal rationals; equality
    // passes. Circles cancel π exactly and therefore use their simpler ratio.
    let (area_fails, estimate) = if matches!(aperture, Aperture::Circle { .. }) {
        let ratio = width.div(foil.mul(number(4))?)?;
        (
            ratio.mul(number(100))?.compare(number(66))?.is_lt(),
            approximate(ratio),
        )
    } else {
        let limits = |pi: Q| -> Check<(bool, f64)> {
            let corner = pi.sub(number(4))?.mul(shape.radius)?;
            let area = shape
                .width
                .mul(shape.height)?
                .add(corner.mul(shape.radius)?)?;
            let perimeter = shape.width.add(shape.height)?.add(corner)?.mul(number(2))?;
            let walls = perimeter.mul(foil)?;
            Ok((
                area.mul(number(100))?
                    .compare(walls.mul(number(66))?)?
                    .is_lt(),
                approximate(area) / approximate(walls),
            ))
        };
        let (low, estimate) = limits(Q::rational(Rational::new(3_141_592_653, 1_000_000_000)?))?;
        let (high, _) = limits(Q::rational(Rational::new(3_141_592_654, 1_000_000_000)?))?;
        if low != high {
            return Err(GeometryError::UnresolvedPredicate);
        }
        (low, estimate)
    };
    Ok((area_fails || aspect_fails).then(|| format!(
        "Stencil {foil_nm} nm: paste area ratio {estimate:.5} (minimum 0.66), aspect ratio {:.5} (minimum 1.5)", approximate(aspect))))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selected_foil_controls_release_and_equality_passes() {
        let rect = Aperture::Rect {
            width_nm: number(316_800),
            height_nm: number(316_800),
        };
        assert_eq!(check(&rect, 120_000).unwrap(), None);
        assert!(check(&rect, 127_000).unwrap().is_some());
        let circle = Aperture::Circle {
            diameter_nm: number(316_800),
        };
        assert_eq!(check(&circle, 120_000).unwrap(), None);
        assert!(check(&circle, 150_000).unwrap().is_some());
        let rounded = Aperture::RoundRect {
            width_nm: number(180_000),
            height_nm: number(1_000_000),
            radius_nm: number(90_000),
        };
        assert!(check(&rounded, 120_000).unwrap().is_some());
        assert!(check(&rounded, 100_000).unwrap().is_none());
        assert!(check(&Aperture::Suppressed, 100_000).is_err());
    }
}
