//! A cardinal rounded rectangular opening is a core rectangle dilated by a
//! disk; a rectangle or a circle is a limiting case. The minimum distance
//! between cores less both radii is the finished web, including across packages.
use super::*;
use std::cmp::Ordering;

pub(super) struct MaskOpening {
    id: Uuid,
    label: String,
    layer: LayerId,
    center: [Q; 2],
    half_core: [Q; 2],
    radius: Q,
    left: i64,
    right: i64,
    bottom: i64,
    top: i64,
}

impl MaskOpening {
    pub(super) fn new(process: &PlacedProcessGeometry, layer: LayerId, label: &str) -> Check<Self> {
        let aperture = &process.effective.mask;
        let shape = Shape::from_aperture(aperture)?;
        if !matches!(aperture, Aperture::Circle { .. }) && process.rotation.rem_euclid(90) != 0 {
            return Err(GeometryError::UnsupportedPadGeometry);
        }
        let mut half = [shape.width.div(number(2))?, shape.height.div(number(2))?];
        if process.rotation.rem_euclid(180) == 90 {
            half.swap(0, 1);
        }
        let center = process.center_nm;
        let bounds = |i: usize| -> Check<(i64, i64)> {
            Ok((
                center[i].sub(half[i])?.floor_ceil_nm()?.0,
                center[i].add(half[i])?.floor_ceil_nm()?.1,
            ))
        };
        let (left, right) = bounds(0)?;
        let (bottom, top) = bounds(1)?;
        Ok(Self {
            id: process.pad_id,
            label: label.to_owned(),
            layer,
            center,
            half_core: [half[0].sub(shape.radius)?, half[1].sub(shape.radius)?],
            radius: shape.radius,
            left,
            right,
            bottom,
            top,
        })
    }

    fn shortfall(&self, other: &Self, web: i64) -> Check<Option<f64>> {
        let axis_gap = |i: usize| -> Check<Q> {
            let mut offset = self.center[i].sub(other.center[i])?;
            if offset.sign()? < 0 {
                offset = offset.neg()?;
            }
            let gap = offset.sub(self.half_core[i])?.sub(other.half_core[i])?;
            Ok(if gap.sign()? > 0 { gap } else { number(0) })
        };
        let squared = axis_gap(0)?.square()?.add(axis_gap(1)?.square()?)?;
        let radii = self.radius.add(other.radius)?;
        if squared.compare(radii.add(number(web))?.square()?)? == Ordering::Less {
            return Ok(Some(
                (approximate(squared).sqrt() - approximate(radii)).max(0.0),
            ));
        }
        Ok(None)
    }
}

pub(super) fn compare(mut openings: Vec<MaskOpening>, web: i64, out: &mut Vec<DrcViolation>) {
    openings.sort_by_key(|opening| (opening.layer, opening.left, opening.id));
    for (i, a) in openings.iter().enumerate() {
        for b in &openings[i + 1..] {
            if a.layer != b.layer || i128::from(b.left) - i128::from(a.right) >= i128::from(web) {
                break;
            }
            if i128::from(a.bottom) - i128::from(b.top) >= i128::from(web)
                || i128::from(b.bottom) - i128::from(a.top) >= i128::from(web)
            {
                continue;
            }
            let (code, message) = match a.shortfall(b, web) {
                Ok(Some(measured)) => (
                    "solder_mask_web_below_minimum",
                    format!(
                        "{} and {}: mask web on L{} is {:.1} nm; minimum {} nm",
                        a.label, b.label, a.layer, measured, web
                    ),
                ),
                Ok(None) => continue,
                Err(error) => (
                    "solder_mask_web_unchecked",
                    format!(
                        "{} and {}: mask web on L{} could not be measured ({error:?})",
                        a.label, b.label, a.layer
                    ),
                ),
            };
            let mut issue = finding(
                a.id,
                DrcSeverity::Warning,
                code,
                message,
                Some(DrcLocation {
                    x_nm: a.left,
                    y_nm: a.bottom,
                    layer: Some(a.layer),
                }),
            );
            issue.objects.push(b.id);
            issue.objects.sort_unstable();
            issue.id = Uuid::new_v5(
                &issue.objects[0],
                format!("{code}:{}:{}", issue.objects[1], a.layer).as_bytes(),
            );
            out.push(issue);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(id: u128, label: &str, layer: LayerId, x: i64) -> MaskOpening {
        MaskOpening {
            id: Uuid::from_u128(id),
            label: label.into(),
            layer,
            center: [number(x), number(0)],
            half_core: [number(550_000), number(550_000)],
            radius: number(0),
            left: x - 550_000,
            right: x + 550_000,
            bottom: -550_000,
            top: 550_000,
        }
    }

    #[test]
    fn mask_web_uses_both_openings_same_layer_and_inclusive_minimum() {
        let a = rect(1, "R1.1", 3, 0);
        let b = rect(2, "C2.1", 3, 1_150_000);
        let c = rect(3, "Q1.1", 3, 2_325_000);
        let back = rect(4, "J1.1", 6, 1_150_000);
        let mut issues = Vec::new();
        compare(vec![a, b, c, back], 75_000, &mut issues);
        assert_eq!(issues.len(), 1);
        let issue = &issues[0];
        assert_eq!(issue.code, "solder_mask_web_below_minimum");
        assert_eq!(issue.severity, DrcSeverity::Warning);
        assert_eq!(issue.objects, [Uuid::from_u128(1), Uuid::from_u128(2)]);
        assert!(issue.message.contains("50000.0 nm"));
        assert!(issue.message.contains("75000 nm"));
    }
}
