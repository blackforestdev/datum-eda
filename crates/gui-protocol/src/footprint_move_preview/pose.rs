//! Rigid quarter-turn about the placed origin, followed by translation.
use super::*;
use eda_engine::board::nominal_geometry::Rational;

pub(super) struct FootprintPose {
    origin: PointNm,
    destination: PointNm,
    turns: u8,
}

impl FootprintPose {
    pub(super) fn new(origin: PointNm, destination: PointNm, turns: u8) -> Self {
        Self {
            origin,
            destination,
            turns,
        }
    }

    pub(super) fn degrees(&self) -> i32 {
        i32::from(self.turns) * 90
    }

    pub(super) fn point(&self, point: PointNm) -> Result<PointNm> {
        let x = i128::from(point.x) - i128::from(self.origin.x);
        let y = i128::from(point.y) - i128::from(self.origin.y);
        let (x, y) = match self.turns {
            1 => (-y, x),
            2 => (-x, -y),
            3 => (y, -x),
            _ => (x, y),
        };
        Ok(PointNm {
            x: (i128::from(self.destination.x) + x)
                .try_into()
                .context("Footprint X exceeds board coordinates")?,
            y: (i128::from(self.destination.y) + y)
                .try_into()
                .context("Footprint Y exceeds board coordinates")?,
        })
    }

    pub(super) fn exact(&self, [x, y]: [Quadratic3; 2]) -> Result<[Quadratic3; 2]> {
        let nm = |v: i128| Quadratic3::rational(Rational::integer(v));
        // Keep the axes symbolic. Non-integral pad and process centers retain
        // their rational and sqrt(3) coefficients through every preview.
        let (ox, oy) = (i128::from(self.origin.x), i128::from(self.origin.y));
        let (dx, dy) = (
            i128::from(self.destination.x),
            i128::from(self.destination.y),
        );
        let (x, y) = match self.turns {
            1 => (nm(dx + oy).sub(y), x.add(nm(dy - ox))),
            2 => (nm(dx + ox).sub(x), nm(dy + oy).sub(y)),
            3 => (y.add(nm(dx - oy)), nm(dy + ox).sub(x)),
            _ => (x.add(nm(dx - ox)), y.add(nm(dy - oy))),
        };
        Ok([
            x.map_err(|e| anyhow::anyhow!("{e:?}"))?,
            y.map_err(|e| anyhow::anyhow!("{e:?}"))?,
        ])
    }

    pub(super) fn bounds(&self, r: RectNm) -> Result<RectNm> {
        let a = self.point(PointNm {
            x: r.min_x,
            y: r.min_y,
        })?;
        let b = self.point(PointNm {
            x: r.max_x,
            y: r.max_y,
        })?;
        Ok(RectNm {
            min_x: a.x.min(b.x),
            min_y: a.y.min(b.y),
            max_x: a.x.max(b.x),
            max_y: a.y.max(b.y),
        })
    }

    pub(super) fn path(&self, path: &mut [PointNm]) -> Result<()> {
        for p in path {
            *p = self.point(*p)?;
        }
        Ok(())
    }

    pub(super) fn pad_dimension_bounds(&self, r: RectNm) -> Result<RectNm> {
        let center = PointNm {
            x: i64::midpoint(r.min_x, r.max_x),
            y: i64::midpoint(r.min_y, r.max_y),
        };
        Self::new(center, self.point(center)?, 0).bounds(r)
    }
}
