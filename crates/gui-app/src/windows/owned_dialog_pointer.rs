//! Shared pointer routing for native Preferences and New Project surfaces.
use super::*;
use crate::native_frame_adapters::OwnedHost;

impl App {
    /// Component semantics consume window-local input through the common native host.
    pub(crate) fn handle_component_form_event(&mut self, event: &WindowEvent) -> bool {
        let (Some(surface), Some(runtime)) = (&mut self.owned_form_surface, &mut self.runtime)
        else {
            return false;
        };
        match event {
            WindowEvent::CursorMoved { position, .. } => {
                let previous = surface.cursor_position;
                surface.set_cursor_position(
                    Some((position.x as f32, position.y as f32)),
                    &mut self.frames,
                );
                if runtime.drag_component_preview(
                    previous,
                    surface.cursor_position,
                    surface.presented_hits.regions(),
                ) || runtime.drag_dialog_editor_pointer(position.x as f32)
                {
                    self.request_redraw_if_needed();
                }
            }
            WindowEvent::CursorLeft { .. } => {
                surface.set_cursor_position(None, &mut self.frames);
            }
            WindowEvent::Focused(false) => {
                runtime.component_pointer_press = None;
                runtime.finish_dialog_editor_pointer();
                return false;
            }
            WindowEvent::MouseWheel { delta, .. } => {
                if let Some(wheel) =
                    crate::app_native_events::scroll_input::VerticalWheel::from_native(
                        *delta,
                        surface.scale_factor,
                    )
                {
                    runtime.handle_library_scroll_at(
                        wheel,
                        surface.cursor_position,
                        surface.presented_hits.regions(),
                    );
                    self.request_redraw_if_needed();
                }
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                let target = surface.hit_target();
                let pressed = *state == ElementState::Pressed;
                if !pressed && runtime.finish_dialog_editor_pointer() {
                    runtime.component_pointer_press = None;
                    self.request_redraw_if_needed();
                    return true;
                }
                if pressed
                    && let Some((region, point, scale)) = surface.pointer_region()
                    && let HitTarget::Library(control) = &region.target
                    && (matches!(
                        control,
                        datum_gui_protocol::library_browser::LibraryControl::AcquireSearch
                            | datum_gui_protocol::library_browser::LibraryControl::AcquirePath
                            | datum_gui_protocol::library_browser::LibraryControl::Field(_)
                    ) || matches!(control, datum_gui_protocol::library_browser::LibraryControl::Revision(r) if r.is_text_field()))
                {
                    runtime.activate_library(control.clone());
                    runtime.start_dialog_editor_pointer(region, point.0, scale);
                    runtime.component_pointer_press = None;
                    self.request_redraw_if_needed();
                    return true;
                }
                runtime.component_form_pointer(target, pressed);
                if !pressed {
                    self.request_redraw_if_needed();
                }
            }
            WindowEvent::MouseInput { .. } => {}
            _ => return false,
        }
        true
    }

    /// Route scroll capture before hits; dialog-specific actions retain their
    /// existing mutation and damage policy. Non-pointer events stay with hosts.
    pub(crate) fn handle_owned_dialog_pointer(
        &mut self,
        host: OwnedHost,
        event: &WindowEvent,
    ) -> bool {
        if matches!(host, OwnedHost::Form)
            && let WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } = event
        {
            if *state == ElementState::Released {
                // An existing gesture owns its release even if the old pixels
                // no longer describe the current browser state or target.
                let popup = self
                    .runtime
                    .as_mut()
                    .is_some_and(Runtime::finish_folder_popup_dismissal);
                let editor = self
                    .runtime
                    .as_mut()
                    .is_some_and(Runtime::finish_dialog_editor_pointer);
                let scrollbar = self
                    .owned_form_surface
                    .as_mut()
                    .is_some_and(|s| s.scrollbar_input(*state, &mut self.frames));
                if popup || editor || scrollbar {
                    if let Some(surface) = &mut self.owned_form_surface {
                        surface.browser_pointer_press = None;
                    }
                    self.request_dialog_key_redraw(DialogInputOutcome::Dialog, OwnedHost::Form);
                    return true;
                }
            } else {
                let target = self
                    .owned_form_surface
                    .as_ref()
                    .and_then(OwnedDialogSurface::hit_target);
                if self.runtime.as_ref().is_some_and(|r| {
                    r.folder_browser
                        .state
                        .as_ref()
                        .is_some_and(|s| s.menu.is_some())
                }) && !matches!(target, Some(HitTarget::FolderBrowserMenuItem(_)))
                {
                    self.runtime
                        .as_mut()
                        .unwrap()
                        .folder_popup_pointer(target.as_ref(), true);
                    if let Some(surface) = &mut self.owned_form_surface {
                        surface.browser_pointer_press = None;
                    }
                    self.request_dialog_key_redraw(DialogInputOutcome::Dialog, OwnedHost::Form);
                    return true;
                }
            }
        }
        let surface = match host {
            OwnedHost::Global => &mut self.global_preferences_surface,
            OwnedHost::Project => &mut self.project_preferences_surface,
            OwnedHost::Form => &mut self.owned_form_surface,
        };
        if matches!(host, OwnedHost::Form)
            && let WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } = event
            && let (Some(surface), Some(runtime)) = (surface.as_mut(), self.runtime.as_ref())
        {
            if *state == ElementState::Pressed {
                surface.browser_pointer_press = None;
            }
            if let Some(target) = surface.hit_target()
                && matches!(
                    target,
                    HitTarget::FolderBrowser(_)
                        | HitTarget::FolderBrowserRow(_)
                        | HitTarget::FolderBrowserMenuItem(_)
                )
                && !surface.admit_browser_pointer(runtime, &target, *state == ElementState::Pressed)
            {
                self.request_dialog_key_redraw(DialogInputOutcome::Dialog, OwnedHost::Form);
                return true;
            }
        }
        let target = match event {
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(surface) = surface {
                    surface.set_cursor_position(
                        Some((position.x as f32, position.y as f32)),
                        &mut self.frames,
                    );
                    if matches!(host, OwnedHost::Form)
                        && let Some(runtime) = &mut self.runtime
                    {
                        let hover = surface.hit_target();
                        if runtime.drag_dialog_editor_pointer(position.x as f32)
                            || runtime.hover_folder_popup(hover.as_ref())
                        {
                            self.request_dialog_key_redraw(
                                DialogInputOutcome::Dialog,
                                OwnedHost::Form,
                            );
                        }
                    }
                }
                return true;
            }
            WindowEvent::CursorLeft { .. } => {
                if let Some(surface) = surface {
                    surface.set_cursor_position(None, &mut self.frames);
                }
                return true;
            }
            WindowEvent::MouseWheel { delta, .. } => {
                if matches!(host, OwnedHost::Form)
                    && self.runtime.as_ref().is_some_and(|r| {
                        r.folder_browser
                            .state
                            .as_ref()
                            .is_some_and(|s| s.menu.is_some())
                    })
                {
                    return true;
                }
                if let Some(surface) = surface {
                    surface.scroll_wheel(*delta, &mut self.frames);
                }
                return true;
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                if matches!(host, OwnedHost::Form) {
                    let hit = surface.as_ref().and_then(OwnedDialogSurface::hit_target);
                    if let Some(runtime) = &mut self.runtime
                        && runtime
                            .folder_popup_pointer(hit.as_ref(), *state == ElementState::Pressed)
                    {
                        self.request_dialog_key_redraw(DialogInputOutcome::Dialog, OwnedHost::Form);
                        return true;
                    }
                }
                if surface
                    .as_mut()
                    .is_some_and(|surface| surface.scrollbar_input(*state, &mut self.frames))
                {
                    return true;
                }
                if *state == ElementState::Pressed {
                    if matches!(host, OwnedHost::Form)
                        && let Some((region, point, scale)) = surface
                            .as_ref()
                            .and_then(OwnedDialogSurface::pointer_region)
                        && let Some(runtime) = &mut self.runtime
                        && runtime.start_dialog_editor_pointer(region, point.0, scale)
                    {
                        self.request_dialog_key_redraw(DialogInputOutcome::Dialog, OwnedHost::Form);
                    }
                    return true;
                }
                surface.as_ref().and_then(OwnedDialogSurface::hit_target)
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Right,
                ..
            } if matches!(host, OwnedHost::Form) => {
                if *state == ElementState::Pressed
                    && let (Some(surface), Some(runtime)) =
                        (surface.as_ref(), self.runtime.as_ref())
                    && !surface.browser_hits_current(runtime)
                {
                    self.request_dialog_key_redraw(DialogInputOutcome::Dialog, OwnedHost::Form);
                    return true;
                }
                if *state == ElementState::Pressed
                    && let Some((region, point, scale)) = surface
                        .as_ref()
                        .and_then(OwnedDialogSurface::pointer_region)
                    && let Some(runtime) = &mut self.runtime
                {
                    let index = match region.target {
                        HitTarget::FolderBrowserRow(index) => Some(index),
                        HitTarget::FolderBrowser(
                            datum_gui_protocol::FolderBrowserFocus::Folders,
                        ) => None,
                        _ => return true,
                    };
                    runtime.open_folder_actions_menu(index, (point.0 / scale, point.1 / scale));
                    self.request_dialog_key_redraw(DialogInputOutcome::Dialog, OwnedHost::Form);
                }
                return true;
            }
            _ => return false,
        };
        match host {
            OwnedHost::Global => self.activate_preferences_target(target.as_ref(), false),
            OwnedHost::Project => self.activate_preferences_target(target.as_ref(), true),
            OwnedHost::Form => {
                if let (Some(runtime), Some(target)) = (&mut self.runtime, target.as_ref()) {
                    if runtime.activate_folder_browser_hit(target) {
                        self.request_dialog_key_redraw(DialogInputOutcome::Dialog, OwnedHost::Form);
                        return true;
                    }
                    if runtime.workspace().ui.project_open.open {
                        let handled = runtime.activate_project_open_hit(target);
                        self.request_dialog_key_redraw(
                            DialogInputOutcome::from_handled(
                                handled,
                                DialogInputOutcome::Dependents,
                            ),
                            OwnedHost::Form,
                        );
                        return true;
                    }
                    let changed = match target {
                        HitTarget::NewProjectCancel | HitTarget::NewProjectCreate => {
                            DialogInputOutcome::Dependents
                        }
                        HitTarget::NewProjectModal => DialogInputOutcome::Consumed,
                        _ => DialogInputOutcome::Dialog,
                    };
                    let outcome = DialogInputOutcome::from_handled(
                        runtime.activate_new_project_hit(target),
                        changed,
                    );
                    self.request_dialog_key_redraw(outcome, OwnedHost::Form);
                }
            }
        }
        true
    }
}

#[cfg(test)]
#[path = "owned_dialog_pointer_tests.rs"]
mod tests;
