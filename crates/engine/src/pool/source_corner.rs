//! Source-authored rounded pad corners whose dimensionless ratio exceeds ppm precision.
use crate::board::nominal_geometry::{GeometryError, Rational};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SourceCornerRadius {
    pub ratio_decimal: String,
    pub copper_radius_nm: i64,
}

pub(super) fn decode_aperture<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<(i64, i64, SourceCornerRadius), D::Error> {
    #[derive(Deserialize)]
    struct Record {
        width_nm: i64,
        height_nm: i64,
        corner: SourceCornerRadius,
        // The source radius and the normalized ppm encoding are competing
        // authorities. An unrelated extension can coexist with the source radius.
        #[serde(default, deserialize_with = "reject_ppm")]
        rratio_ppm: (),
    }
    fn reject_ppm<'de, D: serde::Deserializer<'de>>(_: D) -> Result<(), D::Error> {
        Err(serde::de::Error::custom(
            "source radius conflicts with rratio_ppm",
        ))
    }
    let record = Record::deserialize(deserializer)?;
    let () = record.rratio_ppm;
    record
        .corner
        .validate(record.width_nm, record.height_nm)
        .map_err(|e| serde::de::Error::custom(format!("invalid source copper corner: {e:?}")))?;
    Ok((record.width_nm, record.height_nm, record.corner))
}

impl SourceCornerRadius {
    pub fn from_source(token: &str, width_nm: i64, height_nm: i64) -> Result<Self, GeometryError> {
        let copper_radius_nm = radius_nm(token, width_nm, height_nm)?;
        Ok(Self {
            ratio_decimal: token.to_owned(),
            copper_radius_nm,
        })
    }

    /// Verify the persisted physical land before using its ratio for any opening.
    pub fn validate(&self, width_nm: i64, height_nm: i64) -> Result<(), GeometryError> {
        if radius_nm(&self.ratio_decimal, width_nm, height_nm)? != self.copper_radius_nm {
            return Err(GeometryError::UnsupportedPadGeometry);
        }
        Ok(())
    }

    pub fn opening_radius_nm(
        &self,
        copper: [i64; 2],
        opening: [i64; 2],
    ) -> Result<i64, GeometryError> {
        self.validate(copper[0], copper[1])?;
        radius_nm(&self.ratio_decimal, opening[0], opening[1])
    }
}

fn radius_nm(token: &str, width_nm: i64, height_nm: i64) -> Result<i64, GeometryError> {
    let short_side_nm = width_nm.min(height_nm);
    if short_side_nm <= 0 {
        return Err(GeometryError::InvalidWidth);
    }
    // KiCad 9 clamps parsed nanometre coordinates at INT_MAX - 10.
    if width_nm.max(height_nm) > i64::from(i32::MAX) - 10 {
        return Err(GeometryError::ArithmeticRange);
    }
    let (n, d) = crate::ir::units::parse_decimal(token)
        .map_err(|_| GeometryError::UnsupportedPadGeometry)?;
    if n < 0 || n > d / 2 {
        return Err(GeometryError::UnsupportedPadGeometry);
    }
    let ratio = Rational::new(n, d)?;
    if 1_000_000 % ratio.denominator == 0 {
        return Err(GeometryError::UnsupportedPadGeometry);
    }
    let exact = ratio.checked_mul(Rational::integer(short_side_nm.into()))?;
    let (whole, remainder) = (
        exact.numerator / exact.denominator,
        exact.numerator % exact.denominator,
    );
    // Source parsing and multiplication each round once in binary64. For a
    // positive ratio <= 1/2 and an exactly representable short side, their
    // combined absolute error is below (short_side + 1) / 2^50 nm. Require
    // both products to fall on the same side of a half-nm boundary. This
    // rejects ambiguous corners rather than widening the manufacturing grid.
    let fraction = Rational::new(remainder, exact.denominator)?;
    let distance = fraction.checked_sub(Rational::new(1, 2)?)?;
    let distance = Rational::new(
        distance
            .numerator
            .unsigned_abs()
            .try_into()
            .map_err(|_| GeometryError::ArithmeticRange)?,
        distance.denominator,
    )?;
    let source_bound = Rational::new(i128::from(short_side_nm) + 1, 1_i128 << 50)?;
    if !distance.compare(source_bound)?.is_gt() {
        return Err(GeometryError::UnresolvedPredicate);
    }
    let result = whole + i128::from(remainder >= exact.denominator - remainder);
    // A grid-rounded corner that exceeds the geometric half-side cannot be flashed faithfully.
    if result * 2 > i128::from(short_side_nm) {
        return Err(GeometryError::UnsupportedPadGeometry);
    }
    i64::try_from(result).map_err(|_| GeometryError::ArithmeticRange)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn minimelf_retains_source_precision_for_mask_and_paste() {
        let corner = SourceCornerRadius::from_source("0.1923076923", 1_300_000, 1_300_000).unwrap();
        assert_eq!(corner.copper_radius_nm, 250_000);
        assert_eq!(
            corner.opening_radius_nm([1_300_000, 1_700_000], [1_400_000, 1_700_000]),
            Ok(269_231)
        );
        assert_eq!(
            corner.opening_radius_nm([1_300_000, 1_700_000], [1_170_000, 1_700_000]),
            Ok(225_000)
        );
        assert_eq!(
            SourceCornerRadius::from_source("0.0001245", 1_000_000, 1_000_000),
            Err(GeometryError::UnresolvedPredicate)
        );
        assert_eq!(
            SourceCornerRadius::from_source("0.0000175", 3_000_000, 3_000_000),
            Err(GeometryError::UnresolvedPredicate)
        );
        let mixed = serde_json::json!({"source_round_rect": {"width_nm": 1300000,
            "height_nm": 1700000, "corner": corner, "rratio_ppm": 192308}});
        assert!(serde_json::from_value::<crate::pool::PadstackAperture>(mixed).is_err());
        assert!(SourceCornerRadius::from_source("0.125", 13, 200).is_err());
        assert!(SourceCornerRadius::from_source("0.1923076923", 1_300_000, 2_147_483_638).is_err());
        let mut stale = corner.clone();
        stale.copper_radius_nm += 1;
        assert!(
            stale
                .opening_radius_nm([1_300_000, 1_700_000], [1_400_000, 1_700_000])
                .is_err()
        );
        assert!(SourceCornerRadius::from_source("0.5000001", 1_300_000, 1_300_000).is_err());
    }
}
