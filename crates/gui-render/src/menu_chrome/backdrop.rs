use crate::global_preferences_primitives::{ControlMeshCache, ControlPainter};
use crate::{PANEL_CARD_BORDER, Quad, RectPx, design_tokens};

pub(crate) const MENU_BACKDROP_OPACITY: f32 = 0.92;
const BLUR_RADIUS_LOGICAL_PX: f32 = 5.0;

/// Actual card bounds before framebuffer clipping, in physical pixels.
/// The compositor samples the scene underneath and tints it before crisp chrome.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MenuBackdrop {
    pub(crate) rect: RectPx,
    pub(crate) corner_radius_px: f32,
    pub(crate) blur_radius_px: f32,
}

impl MenuBackdrop {
    pub(super) fn physical(rect: RectPx, scale: f32) -> Self {
        Self {
            rect: RectPx {
                x: rect.x * scale,
                y: rect.y * scale,
                width: rect.width * scale,
                height: rect.height * scale,
            },
            corner_radius_px: design_tokens::radius::MD * scale,
            blur_radius_px: BLUR_RADIUS_LOGICAL_PX * scale,
        }
    }
}

pub(super) fn paint_border(quads: &mut Vec<Quad>, rect: RectPx) {
    let weight = 1.0;
    let inner = RectPx {
        x: rect.x + weight,
        y: rect.y + weight,
        width: rect.width - 2.0 * weight,
        height: rect.height - 2.0 * weight,
    };
    let mut cache = ControlMeshCache::default();
    ControlPainter::new(quads, &mut cache, 1.0).ring(
        inner,
        PANEL_CARD_BORDER,
        design_tokens::radius::MD - weight,
        0.0,
        weight,
    );
}
