//! Physical cutter and centreline of a straight centred slot. Plating belongs to its owner.
use crate::{error::EngineError, ir::geometry::Point};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotBore {
    cutter_nm: i64,
    half_span_nm: Point,
}

impl SlotBore {
    pub fn new(cutter_nm: i64, half_span_nm: Point) -> Result<Self, EngineError> {
        let Point { x, y } = half_span_nm;
        if cutter_nm <= 0 || x < 0 || y < 0 || (x == 0) == (y == 0) {
            return Err(EngineError::Validation(
                "invalid straight slot dimensions".into(),
            ));
        }
        let bore = Self {
            cutter_nm,
            half_span_nm,
        };
        bore.dimensions_nm()?;
        Ok(bore)
    }

    pub fn dimensions_nm(self) -> Result<(i64, i64), EngineError> {
        let extent = |half: i64| {
            half.checked_mul(2)
                .and_then(|v| v.checked_add(self.cutter_nm))
                .ok_or_else(|| {
                    EngineError::Validation("slot extent exceeds coordinate range".into())
                })
        };
        Ok((extent(self.half_span_nm.x)?, extent(self.half_span_nm.y)?))
    }

    pub fn endpoints(self, center: Point, rotation: i32) -> Result<(Point, Point), EngineError> {
        let span = self.half_span_nm;
        let (x, y) = match rotation.rem_euclid(180) {
            0 => (span.x, span.y),
            90 => (span.y, span.x),
            _ => {
                return Err(EngineError::Validation(
                    "unsupported slot orientation".into(),
                ));
            }
        };
        let invalid = || EngineError::Validation("slot endpoint exceeds coordinate range".into());
        Ok((
            Point::new(
                center.x.checked_sub(x).ok_or_else(invalid)?,
                center.y.checked_sub(y).ok_or_else(invalid)?,
            ),
            Point::new(
                center.x.checked_add(x).ok_or_else(invalid)?,
                center.y.checked_add(y).ok_or_else(invalid)?,
            ),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn straight_slot_preserves_cutter_travel_and_rotated_endpoints() {
        let bore = SlotBore::new(900_000, Point::new(800_000, 0)).unwrap();
        assert_eq!(bore.dimensions_nm().unwrap(), (2_500_000, 900_000));
        assert_eq!(
            bore.endpoints(Point::new(10_000_000, 20_000_000), 90)
                .unwrap(),
            (
                Point::new(10_000_000, 19_200_000),
                Point::new(10_000_000, 20_800_000)
            )
        );
    }
}
