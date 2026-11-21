//! Shared Library viewport scrolling and preview scroll ownership.
use super::*;
impl Runtime {
    pub(crate) fn handle_library_scroll(
        &mut self,
        wheel: crate::app_native_events::scroll_input::VerticalWheel,
    ) -> Option<bool> {
        self.handle_library_scroll_at(
            wheel,
            self.last_cursor_pos,
            &self.presented_hits.regions().to_vec(),
        )
    }
    pub(crate) fn handle_library_scroll_at(
        &mut self,
        wheel: crate::app_native_events::scroll_input::VerticalWheel,
        point: Option<(f32, f32)>,
        hits: &[datum_gui_render::HitRegion],
    ) -> Option<bool> {
        if let Some(changed) = self.component_preview_wheel(wheel, point, hits) {
            return Some(changed);
        }
        let (x, y) = point?;
        let (content, height, offset, preview) = hits.iter().rev().find_map(|r| {
            if r.rect.contains(x, y) {
                if let HitTarget::Library(C::Scroll {
                    content,
                    height,
                    offset,
                }) = r.target
                {
                    Some((content, height, offset, false))
                } else if let HitTarget::Library(C::AcquirePreviewScroll {
                    content,
                    height,
                    offset,
                }) = r.target
                {
                    Some((content, height, offset, true))
                } else {
                    None
                }
            } else {
                None
            }
        })?;
        let mut scroll = datum_gui_viewport::scroll::ScrollViewport::default();
        scroll.layout(
            datum_gui_viewport::ScreenRectPx {
                x: 0.,
                y: 0.,
                width: 1.,
                height: height as f32,
            },
            content as f32,
        );
        scroll.set_offset(offset as f32);
        let changed = scroll.wheel(wheel.pixels(24.));
        let b = &mut self.session.workspace_mut().library;
        if preview {
            b.acquisition.as_mut()?.preview_scroll_offset = scroll.offset() as usize;
        } else {
            b.scroll_offset = scroll.offset() as usize;
        }
        b.reveal_focus = false;
        if changed {
            self.invalidate_frame();
        }
        Some(changed)
    }
}
