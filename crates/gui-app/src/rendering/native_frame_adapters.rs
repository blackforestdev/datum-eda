//! Actual auxiliary-host redraw dispatch through the application's frame owner.
use super::*;

pub(super) enum OwnedHost {
    Global,
    Project,
    Form,
}

impl App {
    /// X11 can report minimization without an Occluded event. Sample the
    /// window's own state at lifecycle/redraw delivery, before admitting work.
    /// Keep this separate from occlusion: unminimizing does not prove exposure.
    pub(super) fn observe_native_minimization(&mut self, id: WindowId) {
        for window in [
            self.window.as_deref(),
            self.global_preferences_window.as_deref(),
            self.project_preferences_window.as_deref(),
            self.owned_form_window.as_deref(),
        ]
        .into_iter()
        .flatten()
        .filter(|window| window.id() == id)
        {
            // Focused windows cannot be minimized. Avoid a synchronous X11
            // property query on ordinary foreground redraws and resizing.
            let minimized = if window.has_focus() {
                Some(false)
            } else {
                window.is_minimized()
            };
            if let Some(minimized) = minimized {
                self.frames.observe_minimized(id, minimized);
            }
        }
    }

    pub(super) fn dispatch_native_frame_round(&mut self, event_loop: &ActiveEventLoop) {
        let ready = self.frames.ready_round(std::time::Instant::now());
        if !ready.is_empty() {
            append_gui_verbose_diagnostic_line(|| format!("native frame round hosts={ready:?}"));
        }
        for id in ready {
            if event_loop.exiting() {
                break;
            }
            if self.window.as_ref().is_some_and(|window| window.id() == id) {
                self.redraw_main_window(event_loop);
            } else if self
                .global_preferences_window
                .as_ref()
                .is_some_and(|window| window.id() == id)
            {
                self.redraw_owned_window(event_loop, OwnedHost::Global);
            } else if self
                .project_preferences_window
                .as_ref()
                .is_some_and(|window| window.id() == id)
            {
                self.redraw_owned_window(event_loop, OwnedHost::Project);
            } else if self
                .owned_form_window
                .as_ref()
                .is_some_and(|window| window.id() == id)
            {
                self.redraw_owned_window(event_loop, OwnedHost::Form);
            }
        }
    }

    pub(super) fn request_restored_native_frames(&mut self) {
        for window in [
            self.window.as_deref(),
            self.global_preferences_window.as_deref(),
            self.project_preferences_window.as_deref(),
            self.owned_form_window.as_deref(),
        ]
        .into_iter()
        .flatten()
        {
            self.frames.request_restored(window);
        }
    }

    pub(super) fn redraw_owned_window(&mut self, _event_loop: &ActiveEventLoop, host: OwnedHost) {
        let (window, surface, project, new) = match host {
            OwnedHost::Global => (
                &self.global_preferences_window,
                &mut self.global_preferences_surface,
                false,
                false,
            ),
            OwnedHost::Project => (
                &self.project_preferences_window,
                &mut self.project_preferences_surface,
                true,
                false,
            ),
            OwnedHost::Form => (
                &self.owned_form_window,
                &mut self.owned_form_surface,
                false,
                true,
            ),
        };
        let (Some(window), Some(surface), Some(runtime)) = (window, surface, &mut self.runtime)
        else {
            return;
        };
        let Some(receipt) = self.frames.begin_frame(window.id()) else {
            return;
        };
        let presented = match surface.render(runtime, project, new) {
            Ok(presented) => presented,
            Err(_) if runtime.device_health.failed() => false,
            Err(error) => {
                self.frames.render_failed(window.id(), &error);
                false
            }
        };
        self.frames.frame_finished(window, receipt, presented);
        if presented && new && runtime.component_form_open() {
            runtime
                .component_presented_hits
                .replace(surface.presented_hits.regions().to_vec());
        }
        if presented
            && new
            && !runtime.component_form_open()
            && let Some(browser) = &mut runtime.folder_browser.state
        {
            browser.visible_rows = surface.presented_browser_rows();
            runtime.refresh_global_preferences_accessibility();
        }
    }
}
