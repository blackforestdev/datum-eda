//! Shared native host selected by semantic form class; lifecycle is common.

use super::*;
use crate::global_preferences_window::OwnedDialogSurface;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FormClass {
    NewProject,
    OpenProject,
    Component,
}
impl FormClass {
    pub(super) fn current(runtime: &Runtime) -> Option<Self> {
        let ui = &runtime.workspace().ui;
        if ui.project_close.is_some() {
            return None;
        }
        if ui.project_open.open {
            (!ui.project_open.opening_created()).then_some(Self::OpenProject)
        } else if ui.new_project.open {
            Some(Self::NewProject)
        } else if runtime.component_form_open() {
            Some(Self::Component)
        } else {
            None
        }
    }
    pub(super) fn title(self) -> &'static str {
        match self {
            Self::NewProject => "New Project — Datum",
            Self::OpenProject => "Open Project — Datum",
            Self::Component => "Place Component — Datum",
        }
    }
    fn size(self) -> LogicalSize<f64> {
        match self {
            Self::Component => LogicalSize::new(900., 700.),
            _ => DEFAULT_NEW_PROJECT_SIZE,
        }
    }
    fn minimum(self) -> LogicalSize<f64> {
        match self {
            Self::Component => LogicalSize::new(520., 540.),
            _ => MIN_NEW_PROJECT_SIZE,
        }
    }
}

const DEFAULT_NEW_PROJECT_SIZE: LogicalSize<f64> = LogicalSize::new(760.0, 720.0);
const MIN_NEW_PROJECT_SIZE: LogicalSize<f64> = LogicalSize::new(620.0, 620.0);

impl App {
    pub(super) fn sync_owned_product_windows(
        &mut self,
        event_loop: &ActiveEventLoop,
    ) -> Result<()> {
        self.sync_global_preferences_window(event_loop)?;
        self.sync_project_preferences_window(event_loop)?;
        self.sync_owned_form_window(event_loop)
    }

    pub(super) fn dispatch_owned_product_window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) -> Option<WindowEvent> {
        if self
            .owned_form_window
            .as_ref()
            .is_some_and(|window| window.id() == window_id)
        {
            self.owned_form_window_event(event_loop, event);
            return None;
        }
        if self
            .global_preferences_window
            .as_ref()
            .is_some_and(|window| window.id() == window_id)
        {
            self.global_preferences_window_event(event_loop, event);
            return None;
        }
        if self
            .project_preferences_window
            .as_ref()
            .is_some_and(|window| window.id() == window_id)
        {
            self.project_preferences_window_event(event_loop, event);
            return None;
        }
        Some(event)
    }

    pub(super) fn sync_owned_form_window(&mut self, event_loop: &ActiveEventLoop) -> Result<()> {
        let class = self.runtime.as_ref().and_then(FormClass::current);
        let open = class.is_some();
        if !open {
            let had_window = self.owned_form_window.is_some();
            if let Some(window) = self.owned_form_window.take() {
                window.set_visible(false);
            }
            if let Some(surface) = &self.owned_form_surface {
                self.frames.close(surface.window_id());
            }
            self.owned_form_surface = None;
            if let Some(runtime) = &mut self.runtime {
                runtime.component_presented_hits.clear();
                runtime.component_pointer_press = None;
            }
            if had_window && let Some(window) = self.window.as_deref() {
                window.focus_window();
            }
            return Ok(());
        }
        let class = class.unwrap();
        if let Some(window) = &self.owned_form_window {
            window.set_title(class.title());
        }
        if self.owned_form_window.is_none() && !self.native_device_available() {
            // Keep the requested logical window state until replacement finishes.
            // The close path above remains available on a failed device.
            return Ok(());
        }
        if self.owned_form_window.is_none() {
            let window = std::sync::Arc::new(
                event_loop.create_window(
                    WindowAttributes::default()
                        .with_title(class.title())
                        .with_inner_size(class.size())
                        .with_min_inner_size(class.minimum())
                        .with_resizable(true)
                        .with_visible(false),
                )?,
            );
            owned_window_policy::establish_native_owner(
                self.window
                    .as_deref()
                    .context("main window must exist before New Project")?,
                &window,
            )
            .context("establish native New Project owner")?;
            window.set_ime_allowed(false);
            let surface = OwnedDialogSurface::new(
                self.runtime
                    .as_ref()
                    .context("runtime must exist before New Project window")?,
                window.clone(),
                self.args.visual_scale_factor,
            )?;
            self.frames.register(
                window.id(),
                surface.measurements.epoch(),
                window.inner_size(),
                surface.surface_transaction.recovery.clone(),
            );
            self.owned_form_surface = Some(surface);
            self.owned_form_window = Some(window.clone());
            owned_window_policy::show_owned_window(&window, &mut self.frames);
        }
        Ok(())
    }

    pub(super) fn owned_form_window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        event: WindowEvent,
    ) {
        if self
            .runtime
            .as_ref()
            .is_some_and(Runtime::component_form_open)
            && self.handle_component_form_event(&event)
        {
            return;
        }
        if self.handle_owned_dialog_pointer(native_frame_adapters::OwnedHost::Form, &event) {
            return;
        }
        match event {
            WindowEvent::CloseRequested | WindowEvent::Destroyed => {
                if let Some(runtime) = &mut self.runtime {
                    if runtime.component_form_open() {
                        runtime.cancel_component_form();
                    } else if runtime.workspace().ui.project_open.open {
                        runtime.close_project_open();
                    } else {
                        runtime.close_new_project();
                    }
                }
                if let Err(error) = self.sync_owned_form_window(event_loop) {
                    fatal_gui_error(event_loop, "close New Project window", error);
                }
                self.request_redraw_if_needed();
            }
            WindowEvent::Resized(size) => {
                if let (Some(runtime), Some(surface)) =
                    (&self.runtime, &mut self.owned_form_surface)
                {
                    surface.resize(runtime, size.width, size.height);
                }
                // The shared extent transition owns the redraw request.
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                let scale_factor = self
                    .args
                    .visual_scale_factor
                    .map(f64::from)
                    .unwrap_or(scale_factor);
                if let Some(surface) = &mut self.owned_form_surface {
                    surface.set_scale_factor(scale_factor);
                }
                if let Some(window) = &self.owned_form_window {
                    self.frames.invalidate(window);
                }
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                if let Some(runtime) = &mut self.runtime {
                    runtime.modifiers = modifiers.state();
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if self
                    .runtime
                    .as_ref()
                    .is_some_and(Runtime::component_form_open)
                {
                    if let Some(runtime) = &mut self.runtime {
                        if runtime.menu_keys.consume_escape_release(
                            &event.logical_key,
                            event.state,
                            true,
                        ) {
                            return;
                        }
                        if !runtime.handle_component_configuration_key(&event) {
                            runtime.handle_library_key(&event);
                        }
                    }
                    self.request_redraw_if_needed();
                    return;
                }
                let preview_focused = self.runtime.as_ref().is_some_and(|r| {
                    r.folder_navigation_focus()
                        == Some(datum_gui_protocol::FolderBrowserFocus::Preview)
                });
                let alt = self.runtime.as_ref().is_some_and(|r| r.modifiers.alt_key());
                if preview_focused
                    && !alt
                    && self
                        .owned_form_surface
                        .as_mut()
                        .is_some_and(|s| s.scroll_browser_preview_key(&event))
                {
                    self.request_dialog_key_redraw(
                        crate::global_preferences_window::DialogInputOutcome::Dialog,
                        native_frame_adapters::OwnedHost::Form,
                    );
                    return;
                }
                let inner = self
                    .runtime
                    .as_ref()
                    .and_then(|r| r.folder_navigation_focus());
                if !matches!(
                    inner,
                    Some(
                        datum_gui_protocol::FolderBrowserFocus::Folders
                            | datum_gui_protocol::FolderBrowserFocus::Preview
                    )
                ) && !alt
                    && self
                        .owned_form_surface
                        .as_mut()
                        .is_some_and(|s| s.scroll_project_body_key(&event))
                {
                    self.request_dialog_key_redraw(
                        crate::global_preferences_window::DialogInputOutcome::Dialog,
                        native_frame_adapters::OwnedHost::Form,
                    );
                    return;
                }
                if let Some(runtime) = &mut self.runtime {
                    let outcome = if runtime.workspace().ui.project_open.open {
                        runtime.handle_project_open_key(&event);
                        crate::global_preferences_window::DialogInputOutcome::Dependents
                    } else {
                        runtime.handle_new_project_key(&event)
                    };
                    self.request_dialog_key_redraw(outcome, native_frame_adapters::OwnedHost::Form);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_window_minimum_fits_the_complete_genesis_form() {
        assert_eq!(DEFAULT_NEW_PROJECT_SIZE, LogicalSize::new(760.0, 720.0));
        assert_eq!(MIN_NEW_PROJECT_SIZE, LogicalSize::new(620.0, 620.0));
    }
}
