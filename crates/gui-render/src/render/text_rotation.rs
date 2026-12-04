//! Clockwise screen-space cardinal rotation of shaped text about its run origin.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum TextRotation {
    #[default]
    Upright,
    Right,
    Inverted,
    Left,
}

impl TextRotation {
    pub(crate) fn push_component_run(
        self,
        out: &mut Vec<super::TextRun>,
        text: &super::ComponentTextPrimitive,
        projection: &super::Projection,
        clip: super::RectPx,
        color: [f32; 3],
    ) {
        let (x, y) = projection.project_point(text.position);
        let size = super::footprint_text_size_px(text.height_nm, projection);
        let (dx, dy) = self.offset(-size * 1.2, -size * 0.45);
        out.push(super::TextRun {
            rotation: self,
            origin: Default::default(),
            layer: Default::default(),
            text: super::truncate_text(&text.text.to_uppercase(), 10),
            rich_spans: Vec::new(),
            x: x + dx,
            y: y + dy,
            size,
            color,
            face: super::TextFace::Mono,
            clip_bounds: Some(clip),
            layout_size: None,
        });
    }

    pub(super) fn about_ink_center(self, run: &mut super::TextRun, scale: f32) {
        if self == Self::Upright {
            return;
        }
        let Some(ink) =
            super::text_metrics::component_run_ink_bounds(run, run.surface_font_size(scale))
        else {
            return;
        };
        let center = (ink.x + ink.width * 0.5, ink.y + ink.height * 0.5);
        let (dx, dy) = self.offset(run.x - center.0, run.y - center.1);
        // Translate in whole pixels so glyph hinting and sampling keep their phase.
        run.x += (center.0 + dx - run.x).round();
        run.y += (center.1 + dy - run.y).round();
        run.rotation = match (run.rotation as u8 + self as u8) % 4 {
            0 => Self::Upright,
            1 => Self::Right,
            2 => Self::Inverted,
            _ => Self::Left,
        };
    }

    pub(super) fn rotate_strokes(self, strokes: &mut [super::Quad]) {
        if self == Self::Upright || strokes.is_empty() {
            return;
        }
        let mut min = (f32::INFINITY, f32::INFINITY);
        let mut max = (f32::NEG_INFINITY, f32::NEG_INFINITY);
        for &(x, y) in strokes.iter().flat_map(|q| &q.points) {
            min = (min.0.min(x), min.1.min(y));
            max = (max.0.max(x), max.1.max(y));
        }
        let center = ((min.0 + max.0) * 0.5, (min.1 + max.1) * 0.5);
        for point in strokes.iter_mut().flat_map(|q| &mut q.points) {
            let (dx, dy) = self.offset(point.0 - center.0, point.1 - center.1);
            *point = (center.0 + dx, center.1 + dy);
        }
    }

    pub(crate) fn from_board_bearing(degrees: f32) -> Option<Self> {
        match degrees.rem_euclid(360.0) {
            0.0 => Some(Self::Upright),
            90.0 => Some(Self::Left),
            180.0 => Some(Self::Inverted),
            270.0 => Some(Self::Right),
            _ => None,
        }
    }

    pub(crate) fn inverse(self) -> Self {
        match self {
            Self::Right => Self::Left,
            Self::Left => Self::Right,
            rotation => rotation,
        }
    }

    pub(crate) fn offset<T: std::ops::Neg<Output = T>>(self, x: T, y: T) -> (T, T) {
        match self {
            Self::Upright => (x, y),
            Self::Right => (-y, x),
            Self::Inverted => (-x, -y),
            Self::Left => (y, -x),
        }
    }

    pub(crate) fn pixel_rect(self, rect: [i32; 4], pivot: [i32; 2]) -> [i32; 4] {
        if rect[2] <= rect[0] || rect[3] <= rect[1] {
            return [0; 4];
        }
        if self == Self::Upright {
            return rect;
        }
        let [px, py] = pivot.map(i64::from);
        let [x0, y0, x1, y1] = rect.map(i64::from);
        let (a, b) = self.offset(x0 - px, y0 - py);
        let (c, d) = self.offset(x1 - px, y1 - py);
        [px + a.min(c), py + b.min(d), px + a.max(c), py + b.max(d)]
            .map(|v| v.clamp(i32::MIN.into(), i32::MAX.into()) as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quarter_turn_glyph_bounds_clip_in_screen_space() {
        let pivot = [60, 30];
        let glyph = [65, 33, 78, 42];
        let clip = [50, 36, 55, 54];
        // Right-turned glyph covers [48,35,57,48]; clip crosses three edges.
        let rotation = TextRotation::Right;
        assert_eq!(rotation.pixel_rect(glyph, pivot), [48, 35, 57, 48]);
        let bounds = rotation.inverse().pixel_rect(clip, pivot);
        let clipped = [
            glyph[0].max(bounds[0]),
            glyph[1].max(bounds[1]),
            glyph[2].min(bounds[2]),
            glyph[3].min(bounds[3]),
        ];
        assert_eq!(rotation.pixel_rect(clipped, pivot), [50, 36, 55, 48]);
        for turn in [rotation, TextRotation::Left, TextRotation::Inverted] {
            assert_eq!(
                turn.inverse()
                    .pixel_rect(turn.pixel_rect(glyph, pivot), pivot),
                glyph
            );
            assert_eq!(turn.pixel_rect([100, 30, 50, 40], pivot), [0; 4]);
        }
    }
}
