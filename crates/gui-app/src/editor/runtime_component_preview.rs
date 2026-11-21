//! Component inspection delegates navigation to the universal viewport camera.
use super::*;
use datum_gui_protocol::library_browser::component_resolution::configuration::{
    ConfigurationControl as F, PREVIEW_PANEL_CHROME_HEIGHT, PREVIEW_PANEL_MAX_HEIGHT,
    PreviewAction as A,
};
use datum_gui_viewport::{CameraConfig, CameraEngine, CameraState, CameraViewport};

fn surface(hit: &datum_gui_render::HitRegion) -> Option<(bool, [i64; 4])> {
    match &hit.target {
        HitTarget::Library(C::Configure(F::PreviewSurface(physical, bounds))) => {
            Some((*physical, *bounds))
        }
        _ => None,
    }
}
impl Runtime {
    pub(crate) fn component_preview_control(&mut self, control: &C) -> bool {
        let C::Configure(action) = control else {
            return false;
        };
        let (physical, action) = match action {
            F::Preview(physical, action) => (*physical, *action),
            F::PreviewSurface(..) => return true,
            _ => return false,
        };
        let found = self
            .component_presented_hits
            .regions()
            .iter()
            .chain(self.presented_hits.regions())
            .find_map(|hit| {
                let (kind, bounds) = surface(hit)?;
                (kind == physical).then_some((hit.rect, bounds))
            });
        if let Some((rect, bounds)) = found {
            let center = (rect.x + rect.width / 2., rect.y + rect.height / 2.);
            let (zoom, pan) = match action {
                A::ZoomIn => (Some(1.2), (0., 0.)),
                A::ZoomOut => (Some(1. / 1.2), (0., 0.)),
                A::Left => (None, (40., 0.)),
                A::Right => (None, (-40., 0.)),
                A::Up => (None, (0., 40.)),
                A::Down => (None, (0., -40.)),
                A::Fit => (None, (0., 0.)),
            };
            self.navigate_component_preview(
                physical,
                bounds,
                rect,
                center,
                zoom,
                pan,
                action == A::Fit,
            );
        }
        let library = &mut self.session.workspace_mut().library;
        if let Some(configuration) = library.configuration.as_mut() {
            configuration.focus = F::Preview(physical, action);
        }
        library.focus = Some(control.clone());
        self.invalidate_frame();
        true
    }

    pub(crate) fn component_preview_wheel(
        &mut self,
        wheel: crate::app_native_events::scroll_input::VerticalWheel,
        point: Option<(f32, f32)>,
        hits: &[datum_gui_render::HitRegion],
    ) -> Option<bool> {
        let point = point?;
        let (rect, physical, bounds) = hits.iter().rev().find_map(|hit| {
            let (physical, bounds) = surface(hit)?;
            hit.rect
                .contains(point.0, point.1)
                .then_some((hit.rect, physical, bounds))
        })?;
        self.navigate_component_preview(
            physical,
            bounds,
            rect,
            point,
            Some(1.2f32.powf(wheel.lines(24.))),
            (0., 0.),
            false,
        );
        Some(true)
    }

    pub(crate) fn drag_component_preview(
        &mut self,
        previous: Option<(f32, f32)>,
        current: Option<(f32, f32)>,
        hits: &[datum_gui_render::HitRegion],
    ) -> bool {
        let Some((owner, HitTarget::Library(C::Configure(F::PreviewSurface(physical, _))))) =
            self.component_pointer_press.as_ref()
        else {
            return false;
        };
        let physical = *physical;
        if self
            .component_pointer_owner()
            .is_none_or(|(current, _)| current != *owner)
        {
            return false;
        }
        let (Some(previous), Some(current)) = (previous, current) else {
            return false;
        };
        if let Some((rect, bounds)) = hits.iter().find_map(|hit| {
            let (kind, bounds) = surface(hit)?;
            (kind == physical).then_some((hit.rect, bounds))
        }) {
            self.navigate_component_preview(
                physical,
                bounds,
                rect,
                current,
                None,
                (current.0 - previous.0, current.1 - previous.1),
                false,
            );
            return true;
        }
        false
    }

    fn navigate_component_preview(
        &mut self,
        physical: bool,
        bounds: [i64; 4],
        rect: datum_gui_render::RectPx,
        point: (f32, f32),
        zoom: Option<f32>,
        pan: (f32, f32),
        fit: bool,
    ) {
        // Retain focus-revealed field position before a camera-only gesture
        // disables reveal. Otherwise the form jumps back to its stored offset.
        let properties = self
            .workspace()
            .library
            .configuration
            .as_ref()
            .is_some_and(|c| c.target.is_some());
        let presented_scroll = self
            .component_presented_hits
            .regions()
            .iter()
            .rev()
            .find_map(|hit| match hit.target {
                HitTarget::Library(C::AcquirePreviewScroll { offset, .. }) => Some((true, offset)),
                HitTarget::Library(C::Scroll { offset, .. }) if properties => Some((false, offset)),
                _ => None,
            });
        let library = &mut self.session.workspace_mut().library;
        if let Some((preview, offset)) = presented_scroll {
            if preview {
                if let Some(acquisition) = library.acquisition.as_mut() {
                    acquisition.preview_scroll_offset = offset;
                }
            } else {
                library.scroll_offset = offset;
            }
        }
        let Some(configuration) = library.configuration.as_mut() else {
            return;
        };
        if configuration.pending() {
            return;
        }
        let view = &mut configuration.preview_cameras[usize::from(physical)];
        if fit {
            *view = Default::default();
        } else {
            let bounds = datum_gui_protocol::SceneBounds {
                min_x: bounds[0],
                min_y: bounds[1],
                max_x: bounds[2],
                max_y: bounds[3],
            };
            let mut camera = CameraState::fit_to_bounds(&bounds);
            camera.zoom = view.zoom.unwrap_or(if physical { 0.75 } else { 0.7 });
            if let Some((x, y)) = view.center {
                camera.center_x_nm = x;
                camera.center_y_nm = y;
            }
            let viewport = CameraViewport {
                x: rect.x,
                y: rect.y,
                width: rect.width,
                height: rect.height,
            };
            let config = inspection_config(viewport, &bounds);
            if let Some(delta) = zoom {
                CameraEngine::zoom_about_screen_point(
                    &mut camera,
                    config,
                    viewport,
                    &bounds,
                    point.0,
                    point.1,
                    delta,
                );
            } else {
                CameraEngine::pan_pixels(&mut camera, config, viewport, &bounds, pan.0, pan.1);
            }
            view.center = Some((camera.center_x_nm, camera.center_y_nm));
            view.zoom = Some(camera.zoom);
        }
        // Inspection is view state only: never publish a design write or steal text focus.
        self.session.workspace_mut().library.reveal_focus = false;
        self.invalidate_frame();
    }
}

// Zoom is fit-relative. A fixed cap makes the same part less inspectable as its
// host shrinks. Configure the shared mechanism to preserve the maximum world
// scale of the existing full-height square preview budget; do not change the
// global camera limits or allocate a larger surface.
fn inspection_config(
    viewport: CameraViewport,
    bounds: &datum_gui_protocol::SceneBounds,
) -> CameraConfig {
    let defaults = CameraConfig::default();
    let width = (i128::from(bounds.max_x) - i128::from(bounds.min_x)).max(1) as f32;
    let height = (i128::from(bounds.max_y) - i128::from(bounds.min_y)).max(1) as f32;
    let reference_side = PREVIEW_PANEL_MAX_HEIGHT - PREVIEW_PANEL_CHROME_HEIGHT;
    let reference_fit = (reference_side / width.max(height)).max(defaults.min_scale);
    let actual_fit = (viewport.width / width)
        .min(viewport.height / height)
        .max(defaults.min_scale);
    let ratio = reference_fit / actual_fit;
    CameraConfig {
        max_zoom: if ratio.is_finite() && ratio > 1. {
            defaults.max_zoom * ratio
        } else {
            defaults.max_zoom
        },
        ..defaults
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inspection_normalization_respects_shared_projection_floor() {
        let bounds = datum_gui_protocol::SceneBounds {
            min_x: i64::MIN,
            min_y: i64::MIN,
            max_x: i64::MAX,
            max_y: i64::MAX,
        };
        let viewport = CameraViewport {
            x: 0.,
            y: 0.,
            width: 250.,
            height: 96.,
        };
        // Both reference and actual projection reach the shared numerical floor;
        // there is no detail loss from resizing to compensate for at that floor.
        assert_eq!(
            inspection_config(viewport, &bounds),
            CameraConfig::default()
        );
    }

    #[test]
    fn narrow_inspection_reaches_same_detail_and_keeps_zoom_anchor() {
        let bounds = datum_gui_protocol::SceneBounds {
            min_x: -5_000_000,
            min_y: -25_000_000,
            max_x: 5_000_000,
            max_y: 25_000_000,
        };
        let side = PREVIEW_PANEL_MAX_HEIGHT - PREVIEW_PANEL_CHROME_HEIGHT;
        let mut scales = Vec::new();
        for (width, height) in [(side, side), (250., 96.)] {
            let viewport = CameraViewport {
                x: 10.,
                y: 20.,
                width,
                height,
            };
            let config = inspection_config(viewport, &bounds);
            let mut camera = CameraState::fit_to_bounds(&bounds);
            let fit = (width / 10_000_000.).min(height / 50_000_000.);
            // The off-center pointer must retain its world position even when
            // zoom crosses the editor default cap on the narrow surface.
            let point = (viewport.x + width * 0.6, viewport.y + height * 0.6);
            let offset = (
                point.0 - (viewport.x + width * 0.5),
                point.1 - (viewport.y + height * 0.5),
            );
            let anchor = (offset.0 / fit, offset.1 / fit);
            CameraEngine::zoom_about_screen_point(
                &mut camera,
                config,
                viewport,
                &bounds,
                point.0,
                point.1,
                1000.,
            );
            let scale = fit * camera.zoom;
            assert!(
                (camera.center_x_nm + f64::from(offset.0 / scale) - f64::from(anchor.0)).abs() < 2.
            );
            assert!(
                (camera.center_y_nm + f64::from(offset.1 / scale) - f64::from(anchor.1)).abs() < 2.
            );
            scales.push(scale);
        }
        assert!((scales[0] - scales[1]).abs() < f32::EPSILON);
    }
}
