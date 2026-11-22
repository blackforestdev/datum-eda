//! Paste margin and relative clearance may inherit independently.
use super::{ConcreteProcessBasis, EngineError, PadstackPastePolicy as Policy, Rational, error};
use crate::board::nominal_geometry::GeometryError;

#[derive(Clone, Copy)]
pub(super) enum DimensionRatio {
    Whole(i64),
    PerEdge(i64),
}

impl DimensionRatio {
    pub(super) fn dimension(self, size: i64, margin: i64) -> Result<Rational, GeometryError> {
        let size = i128::from(size);
        let margin = i128::from(margin);
        match self {
            Self::Whole(ppm) => Rational::new(i128::from(ppm) + 1_000_000, 1_000_000)?
                .checked_mul(Rational::integer(size))?
                .checked_add(Rational::integer(2 * margin)),
            Self::PerEdge(ppm) => {
                // The source format rounds each edge adjustment to an integer
                // nanometre before adding the absolute margin on each side.
                let scaled = size * i128::from(ppm);
                let adjustment = (scaled + scaled.signum() * 500_000) / 1_000_000;
                Ok(Rational::integer(size + 2 * (margin + adjustment)))
            }
        }
    }
}

pub(super) fn resolve(
    policy: &Policy,
    basis: Option<&ConcreteProcessBasis>,
) -> Result<(bool, i64, DimensionRatio), EngineError> {
    let inherited =
        || basis.ok_or_else(|| error("paste override requires a selected process basis"));
    let concrete = |policy: &Policy| match policy {
        Policy::None => Ok((false, 0)),
        Policy::Aperture => Ok((true, 0)),
        Policy::ExpansionNm(n) => Ok((true, *n)),
        _ => Err(error("recursive paste inheritance")),
    };
    match policy {
        Policy::PerEdgeOverrides {
            margin_nm,
            ratio_ppm,
        } => {
            if margin_nm.is_none() && ratio_ppm.is_none() {
                return Err(error("empty per-edge paste override"));
            }
            if policy.needs_basis() && !concrete(&inherited()?.paste)?.0 {
                return Err(error(
                    "paste override conflicts with suppression in selected basis",
                ));
            }
            let margin = match margin_nm {
                Some(n) => *n,
                None => concrete(&inherited()?.paste)?.1,
            };
            let ratio = match ratio_ppm {
                Some(n) => DimensionRatio::PerEdge(*n),
                None => DimensionRatio::Whole(inherited()?.paste_ratio_ppm),
            };
            Ok((true, margin, ratio))
        }
        Policy::Inherit => {
            let basis = inherited()?;
            let (enabled, margin) = concrete(&basis.paste)?;
            Ok((
                enabled,
                margin,
                DimensionRatio::Whole(basis.paste_ratio_ppm),
            ))
        }
        _ => {
            let (enabled, margin) = concrete(policy)?;
            Ok((enabled, margin, DimensionRatio::Whole(0)))
        }
    }
}
