//! Host-local input cancellation shared by focus, DPI and recovery transitions.
use crate::app_shell::App;
impl App {
    pub(crate) fn cancel_native_host_gestures(&mut self, window: winit::window::WindowId) {
        self.frames.cancel_capture(window);
        if self
            .owned_form_window
            .as_ref()
            .is_some_and(|form| form.id() == window)
            && let Some(runtime) = &mut self.runtime
        {
            runtime.component_pointer_press = None;
            runtime.finish_dialog_editor_pointer();
            runtime.component_presented_hits.clear();
        }
        if self.window.as_ref().is_some_and(|main| main.id() == window)
            && let Some(runtime) = &mut self.runtime
        {
            // Preserve the last layout preview and reconcile its terminal size
            // before cancelling capture on focus/DPI or any recovery path.
            // Both finalizers must run; neither may short-circuit the other.
            let split_finished = runtime.finish_terminal_split_drag().is_some();
            let dock_finished = runtime.finish_dock_resize_drag().is_some();
            runtime.pan_gesture.cancel();
            runtime.cancel_native_selection_gesture();
            runtime.cancel_terminal_tab_drag();
            // The host coordinator now consumes the cancelled gesture release.
            runtime.terminal_tab_drag_release_suppressed = false;
            runtime.cancel_terminal_text_selection_drag();
            runtime.divider_drag = None;
            runtime.terminal_mouse_button = None;
            self.apply_cursor_icon(winit::window::CursorIcon::Default);
            if split_finished || dock_finished {
                self.request_workspace_redraw();
            }
        }
        for (surface, native) in [
            (
                &mut self.global_preferences_surface,
                &self.global_preferences_window,
            ),
            (
                &mut self.project_preferences_surface,
                &self.project_preferences_window,
            ),
            (&mut self.owned_form_surface, &self.owned_form_window),
        ] {
            if native.as_ref().is_some_and(|native| native.id() == window)
                && let Some(surface) = surface
            {
                surface.cancel_capture();
            }
        }
    }
}
