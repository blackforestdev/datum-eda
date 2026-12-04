//! Native input/event dispatch; input state is applied before redraw effects.
use super::*;
use crate::app_shell::input_observation::mark;

#[path = "main_window_chrome.rs"]
pub(crate) mod main_window_chrome;

#[path = "../viewport/native_scroll_input.rs"]
pub(crate) mod scroll_input;

impl App {
    pub(super) fn resume_native(&mut self, event_loop: &ActiveEventLoop) {
        self.frames.set_suspended(false);
        self.measurement_suspend(false);
        append_gui_diagnostic_line("resumed event");
        if self.window.is_some() {
            append_gui_diagnostic_line("resumed ignored; window already exists");
            return;
        }
        // Sleep until input or an explicitly requested redraw needs service.
        event_loop.set_control_flow(ControlFlow::Wait);
        self.args
            .validate_visual_args()
            .unwrap_or_else(|err| fatal_gui_error(event_loop, "visual launch args invalid", err));
        append_gui_diagnostic_line("launch state load begin");
        let launch_state = self
            .args
            .load_launch_state(Some(self.terminal_event_proxy.clone()))
            .unwrap_or_else(|err| fatal_gui_error(event_loop, "launch state load failed", err));
        append_gui_diagnostic_line("launch state load end");
        let (window_width, window_height) = self
            .args
            .visual_window_size()
            .unwrap_or_else(|err| fatal_gui_error(event_loop, "window size invalid", err));
        let window = event_loop
            .create_window(
                WindowAttributes::default()
                    .with_title("Datum EDA")
                    .with_decorations(false)
                    .with_min_inner_size(LogicalSize::new(
                        datum_gui_render::MIN_TITLE_BAR_WIDTH,
                        1.0,
                    ))
                    .with_inner_size(LogicalSize::new(window_width as f64, window_height as f64))
                    .with_visible(false),
            )
            .unwrap_or_else(|err| fatal_gui_error(event_loop, "window creation failed", err));
        append_gui_diagnostic_line("window created");
        // Hold chords require raw press/release events; focused rich-text fields
        // may opt into IME explicitly when that ownership model lands.
        window.set_ime_allowed(false);
        let window_ref = std::sync::Arc::new(window);
        append_gui_diagnostic_line("runtime creation begin");
        let runtime = pollster::block_on(Runtime::new(
            window_ref.clone(),
            launch_state,
            self.args.visual_scale_factor,
            self.terminal_event_proxy.clone(),
        ))
        .unwrap_or_else(|err| fatal_gui_error(event_loop, "runtime creation failed", err));
        append_gui_diagnostic_line("runtime creation end");
        self.frames.register(
            window_ref.id(),
            runtime.measurements.epoch(),
            window_ref.inner_size(),
            runtime.surface_transaction.recovery.clone(),
        );
        self.runtime = Some(runtime);
        self.window = Some(window_ref.clone());
        window_ref.set_visible(true);
        append_gui_diagnostic_line("window visible");
        self.request_redraw_if_needed();
        if let Err(err) = self.sync_owned_product_windows(event_loop) {
            fatal_gui_error(event_loop, "open owned product window", err);
        }
    }

    pub(super) fn dispatch_native_window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let _cpu_probe = gui_runtime_support::phase_probe::Probe::start(match &event {
            WindowEvent::CursorMoved { .. } => "window_pointer",
            WindowEvent::MouseWheel { .. } => "window_wheel",
            _ => "window_other",
        });
        if self.frames.consume_cancelled_release(window_id, &event) {
            if self
                .window
                .as_ref()
                .is_some_and(|main| main.id() == window_id)
            {
                self.window_chrome = Default::default();
            }
            return;
        }
        if matches!(
            event,
            WindowEvent::ScaleFactorChanged { .. } | WindowEvent::Focused(false)
        ) {
            self.cancel_native_host_gestures(window_id);
        }
        if std::env::var_os("DATUM_GUI_VERBOSE_LOG").is_some()
            && let Some(label) = window_event_diagnostic_label(&event)
        {
            append_gui_verbose_diagnostic_line(|| format!("window event {window_id:?} {label}"));
        }
        // On X11, focus gain can replay presses for already-held keys. Those
        // synchronize key state; they are not fresh text/command activation.
        // Keep releases and ModifiersChanged flowing through their existing
        // cancellation/state paths, including across owned dialog focus.
        if matches!(&event, WindowEvent::KeyboardInput { event, is_synthetic: true, .. }
            if event.state == ElementState::Pressed)
        {
            return;
        }
        // A dismissing press can retire its owned host before key-up arrives.
        // Acknowledge that release before renderer/host filtering, without
        // routing a retired host's input into Main or activating any command.
        if let WindowEvent::KeyboardInput { event, .. } = &event
            && event.state == ElementState::Released
            && event.logical_key == Key::Named(NamedKey::Escape)
            && self.runtime.as_mut().is_some_and(|runtime| {
                runtime
                    .menu_keys
                    .consume_escape_release(&event.logical_key, event.state, false)
            })
        {
            return;
        }
        if matches!(
            event,
            WindowEvent::Focused(_)
                | WindowEvent::Occluded(_)
                | WindowEvent::Resized(_)
                | WindowEvent::RedrawRequested
        ) {
            self.observe_native_minimization(window_id);
        }
        self.frames.window_event(window_id, &event);
        if self
            .runtime
            .as_ref()
            .is_some_and(|runtime| runtime.device_health.failed())
        {
            self.frames.fail_device();
        }
        self.sync_surface_drawability();
        self.measurement_window_event(window_id, &event);
        if matches!(&event, WindowEvent::KeyboardInput { event, .. }
            if event.state == ElementState::Pressed && event.logical_key == Key::Named(NamedKey::F5))
            && (self.retry_failed_device()
                || self.retry_failed_queue()
                || self.frames.manual_retry(window_id))
        {
            for window in [
                self.window.as_deref(),
                self.global_preferences_window.as_deref(),
                self.project_preferences_window.as_deref(),
                self.owned_form_window.as_deref(),
            ]
            .into_iter()
            .flatten()
            .filter(|window| window.id() == window_id)
            {
                self.frames.invalidate(window);
            }
            return;
        }

        // Main owns its title row even when the editor cannot accept input.
        if self
            .window
            .as_ref()
            .is_some_and(|window| window.id() == window_id)
            && self.handle_main_window_chrome(event_loop, &event)
        {
            return;
        }

        // A failed renderer cannot show the outcome of editing input. Keep
        // lifecycle/close and modifier-state delivery alive while Retry owns
        // recovery. Dropping a Ctrl/Alt/Shift release would leave stale input
        // state after a successful retry. These updates do not apply edits.
        if self.frames.rendering_failed(window_id)
            && !matches!(
                &event,
                WindowEvent::CloseRequested
                    | WindowEvent::Destroyed
                    | WindowEvent::Resized(_)
                    | WindowEvent::ScaleFactorChanged { .. }
                    | WindowEvent::Focused(_)
                    | WindowEvent::Occluded(_)
                    | WindowEvent::ModifiersChanged(_)
                    | WindowEvent::RedrawRequested
            )
        {
            return;
        }
        if matches!(event, WindowEvent::RedrawRequested) {
            self.frames.redraw_received(window_id);
            return;
        }
        // The close decision belongs to the whole Project, including its owned
        // edit dialogs. Keep lifecycle events flowing while it owns input.
        if self
            .window
            .as_ref()
            .is_some_and(|main| main.id() != window_id)
            && self.runtime.as_ref().is_some_and(|runtime| {
                runtime.workspace().ui.project_close.is_some()
                    || runtime.application_shutdown_started.is_some()
            })
            && matches!(
                &event,
                WindowEvent::KeyboardInput { .. }
                    | WindowEvent::MouseInput { .. }
                    | WindowEvent::MouseWheel { .. }
                    | WindowEvent::Ime(_)
                    | WindowEvent::Touch(_)
            )
        {
            return;
        }
        let Some(event) = self.dispatch_owned_product_window_event(event_loop, window_id, event)
        else {
            return;
        };
        if let Some(window) = self.window.as_deref()
            && window.id() != window_id
        {
            return;
        }
        if self.runtime.as_mut().is_some_and(|runtime| {
            runtime.handle_working_close_event(&event) || runtime.handle_recent_open_event(&event)
        }) {
            if matches!(
                event,
                WindowEvent::KeyboardInput { .. } | WindowEvent::MouseInput { .. }
            ) {
                self.request_redraw_if_needed();
            }
            return;
        }
        if self.runtime.as_ref().is_some_and(|runtime| {
            runtime.component_form_open()
                || runtime.workspace().ui.global_preferences.open
                || runtime.workspace().ui.project_preferences.open
                || runtime.workspace().ui.new_project.open
                || runtime.workspace().ui.project_open.open
        }) && !matches!(
            &event,
            WindowEvent::CloseRequested
                | WindowEvent::Resized(_)
                | WindowEvent::ScaleFactorChanged { .. }
                | WindowEvent::Focused(_)
                | WindowEvent::RedrawRequested
        ) {
            return;
        }
        if matches!(event, WindowEvent::CloseRequested) {
            self.request_controlled_close(event_loop);
            return;
        }
        match event {
            WindowEvent::Ime(ime)
                if self
                    .runtime
                    .as_ref()
                    .is_some_and(Runtime::terminal_owns_input) =>
            {
                if let Some(runtime) = &mut self.runtime
                    && runtime.handle_terminal_ime(&ime)
                {
                    if let Some(window) = self.window.as_deref() {
                        let (x, y, width, height) = runtime.terminal_ime_cursor_rect();
                        window.set_ime_cursor_area(
                            winit::dpi::PhysicalPosition::new(x, y),
                            winit::dpi::PhysicalSize::new(width, height),
                        );
                    }
                    self.request_workspace_redraw();
                }
            }
            WindowEvent::Resized(size) => {
                if self.args.resize_torture_smoke {
                    self.resize_smoke.note_native_event();
                }
                if let Some(runtime) = &mut self.runtime {
                    runtime.resize(size.width, size.height);
                    // The shared extent transition owns the redraw request.
                }
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                if let Some(runtime) = &mut self.runtime {
                    let scale_factor = self
                        .args
                        .visual_scale_factor
                        .map(f64::from)
                        .unwrap_or(scale_factor);
                    runtime.set_scale_factor(scale_factor);
                    self.request_workspace_redraw();
                }
            }
            WindowEvent::Focused(focused) => {
                if owned_window_policy::redirect_owner_activation(
                    focused,
                    &mut self.frames,
                    self.project_preferences_window
                        .as_ref()
                        .or(self.global_preferences_window.as_ref())
                        .or(self.owned_form_window.as_ref()),
                ) {
                    return;
                }
                if let Some(runtime) = &mut self.runtime {
                    runtime.window_focused = focused;
                    if !focused {
                        let cancelled = runtime.cancel_native_selection_gesture();
                        let cleared = runtime.clear_interaction_overlay();
                        if cancelled || cleared {
                            self.request_workspace_redraw();
                        }
                    }
                }
            }
            WindowEvent::CursorLeft { .. } => {
                if let Some(runtime) = &mut self.runtime {
                    runtime.last_cursor_pos = None;
                    runtime.pan_gesture.cancel();
                    runtime.cancel_terminal_tab_drag();
                    runtime.cancel_terminal_text_selection_drag();
                    runtime.cancel_native_selection_gesture();
                    let terminal_split_finished = runtime.finish_terminal_split_drag().is_some();
                    let terminal_hover_cleared = runtime.clear_terminal_tab_hover();
                    if runtime.clear_interaction_overlay()
                        || terminal_hover_cleared
                        || terminal_split_finished
                    {
                        self.request_workspace_redraw();
                    }
                    self.apply_cursor(None);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(runtime) = &mut self.runtime {
                    let next_pos = (position.x as f32, position.y as f32);
                    let previous_pos = runtime.last_cursor_pos;
                    runtime.last_cursor_pos = Some(next_pos);
                    let terminal_hover_changed = runtime.update_terminal_tab_hover(next_pos);
                    if runtime.terminal_tab_drag.is_some() {
                        mark(&mut self.input_observation, "terminal_tab_drag");
                        if runtime.advance_terminal_tab_drag(next_pos) || terminal_hover_changed {
                            self.request_workspace_redraw();
                        }
                        self.apply_cursor_icon(winit::window::CursorIcon::Grabbing);
                        return;
                    }
                    if runtime.terminal_split_drag.is_some() {
                        mark(&mut self.input_observation, "terminal_split_drag");
                        let changed = runtime.advance_terminal_split_drag(next_pos);
                        let icon = runtime
                            .terminal_split_cursor_icon(next_pos)
                            .unwrap_or(winit::window::CursorIcon::Default);
                        if changed {
                            self.request_workspace_redraw();
                        }
                        self.apply_cursor_icon(icon);
                        return;
                    }
                    if runtime.terminal_clipboard_menu_active() {
                        mark(&mut self.input_observation, "terminal_clipboard_menu");
                        return;
                    }
                    if runtime.advance_terminal_text_selection(next_pos) {
                        mark(&mut self.input_observation, "terminal_selection");
                        self.apply_cursor_icon(winit::window::CursorIcon::Text);
                        self.request_workspace_redraw();
                        return;
                    }
                    if runtime.report_terminal_mouse_motion() {
                        mark(&mut self.input_observation, "terminal_mouse");
                        runtime.clear_interaction_overlay();
                        self.request_workspace_redraw();
                        return;
                    }
                    let mut changed = runtime.update_menu_hover(next_pos) || terminal_hover_changed;
                    if runtime.dock_drag_active {
                        mark(&mut self.input_observation, "dock_drag");
                        changed = runtime.handle_dock_resize_drag(next_pos);
                    } else if runtime.divider_drag.is_some() {
                        mark(&mut self.input_observation, "divider_drag");
                        changed = runtime.handle_divider_drag(next_pos);
                    } else if runtime.marking_menu_active() {
                        mark(&mut self.input_observation, "marking_menu");
                        changed = runtime.update_marking_menu_preview(next_pos);
                    } else if runtime.selection_gesture.is_some() {
                        changed = runtime.advance_native_selection(next_pos) || changed;
                    } else if runtime.pan_gesture.is_active() {
                        mark(&mut self.input_observation, "pan");
                        changed = previous_pos.is_some_and(|previous| {
                            runtime.advance_primary_pan(previous, next_pos)
                        });
                    }
                    if !runtime.dock_drag_active
                        && runtime.divider_drag.is_none()
                        && !runtime.pan_gesture.is_active()
                        && !runtime.marking_menu_active()
                    {
                        mark(&mut self.input_observation, "authoring_hover");
                        changed = runtime.handle_authoring_pointer_move(next_pos) || changed;
                        changed = runtime.update_hover(next_pos) || changed;
                    } else {
                        changed = runtime.clear_interaction_overlay() || changed;
                    }
                    let pointer_cursor = self
                        .window_chrome
                        .resize_cursor(runtime, next_pos)
                        .unwrap_or_else(|| runtime.pointer_cursor_icon(next_pos));
                    if changed {
                        self.request_workspace_redraw();
                    }
                    self.apply_cursor_icon(pointer_cursor);
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                if let Some(runtime) = &mut self.runtime {
                    runtime.native_content_wheel(delta);
                }
                if let Some(runtime) = &mut self.runtime
                    && runtime.handle_native_wheel(delta)
                {
                    self.request_workspace_redraw();
                }
            }
            WindowEvent::MouseInput {
                state,
                button: button @ (MouseButton::Middle | MouseButton::Right),
                ..
            } => {
                if let Some(runtime) = &mut self.runtime {
                    mark(&mut self.input_observation, "auxiliary_button");
                    if button == MouseButton::Right
                        && state == ElementState::Pressed
                        && runtime.cursor_in_dock()
                        && runtime.open_terminal_clipboard_menu_at_cursor()
                    {
                        self.request_workspace_redraw();
                        return;
                    }
                    if button == MouseButton::Right && runtime.terminal_clipboard_menu_active() {
                        return;
                    }
                    if runtime.report_terminal_mouse_button(button, state) {
                        return;
                    }
                    if button == MouseButton::Right && runtime.handle_context_menu_button(state) {
                        self.request_workspace_redraw();
                    }
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                mark(&mut self.input_observation, "primary_press");
                if let Some(runtime) = &mut self.runtime {
                    runtime.native_content_primary(true);
                }
                self.handle_primary_button_press();
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => {
                if let Some(runtime) = &mut self.runtime {
                    mark(&mut self.input_observation, "primary_release");
                    runtime.native_content_primary(false);
                    if runtime.finish_component_configuration_press() {
                        self.request_redraw_if_needed();
                        return;
                    }
                    if let Some(icon) = runtime.finish_dock_resize_drag() {
                        self.apply_cursor_icon(icon);
                        self.request_workspace_redraw();
                        return;
                    }
                    if let Some(icon) = runtime.finish_terminal_split_drag() {
                        self.apply_cursor_icon(icon);
                        self.request_workspace_redraw();
                        return;
                    }
                    if runtime.finish_terminal_tab_drag() {
                        let icon = runtime
                            .last_cursor_pos
                            .and_then(|pointer| runtime.terminal_tab_cursor_icon(pointer))
                            .unwrap_or(winit::window::CursorIcon::Default);
                        self.apply_cursor_icon(icon);
                        self.request_workspace_redraw();
                        return;
                    }
                    // A completed divider-drag resize ends here; the release must NOT
                    // fall through to click-to-focus / selection.
                    let was_divider_drag = runtime.divider_drag.take().is_some();
                    if runtime.finish_terminal_text_selection() {
                        self.request_workspace_redraw();
                        return;
                    }
                    if !runtime.terminal_clipboard_menu_active()
                        && runtime
                            .report_terminal_mouse_button(MouseButton::Left, ElementState::Released)
                    {
                        return;
                    }
                    if runtime.finish_primary_pan() {
                        self.request_workspace_redraw();
                        return;
                    }
                    if was_divider_drag {
                        self.request_workspace_redraw();
                        return;
                    }
                    if runtime.finish_native_selection_press().is_some() {
                        self.refresh_editor_cursor();
                        self.request_workspace_redraw();
                        return;
                    }
                    if runtime.component_configuration_hit().is_some() {
                        return;
                    }
                    let handled = runtime.handle_primary_click();
                    if handled {
                        self.request_redraw_if_needed();
                    }
                }
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                if let Some(runtime) = &mut self.runtime {
                    runtime.modifiers = modifiers.state();
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state == ElementState::Pressed
                    && matches!(event.logical_key, Key::Named(NamedKey::Escape))
                    && self
                        .runtime
                        .as_mut()
                        .is_some_and(Runtime::dismiss_terminal_clipboard_menu)
                {
                    self.request_workspace_redraw();
                    return;
                }
                if event.state == ElementState::Pressed
                    && matches!(event.logical_key, Key::Named(NamedKey::Escape))
                    && self
                        .runtime
                        .as_mut()
                        .is_some_and(Runtime::cancel_terminal_tab_drag)
                {
                    self.apply_cursor_icon(winit::window::CursorIcon::Default);
                    self.request_workspace_redraw();
                    return;
                }
                keyboard_focus::handle_keyboard_input(self, &event);
                self.refresh_editor_cursor();
            }
            _ => {}
        }
    }

    // A key can change editor mode without pointer motion. Redraw itself must
    // not replace cursor ownership during terminal selection or dock gestures.
    fn refresh_editor_cursor(&mut self) {
        let cursor = self.runtime.as_mut().and_then(|runtime| {
            if !matches!(runtime.application_focus(), ApplicationFocus::Editor(_)) {
                return None;
            }
            runtime
                .last_cursor_pos
                .map(|point| runtime.pointer_cursor_icon(point))
        });
        if let Some(cursor) = cursor {
            self.apply_cursor_icon(cursor);
        }
    }
}

#[cfg(test)]
#[path = "native_content_phase_tests.rs"]
mod native_content_phase_tests;

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.resume_native(event_loop);
    }
    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        self.handle_native_window_event(event_loop, window_id, event);
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        self.frames.set_suspended(true);
        self.measurement_suspend(true);
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.begin_native_round_observation(event_loop);
        let _cpu_probe = gui_runtime_support::phase_probe::Probe::start("event_round");
        // Reconcile close/open input before selecting surviving host tokens.
        if let Err(err) = self.sync_owned_product_windows(event_loop) {
            fatal_gui_error(event_loop, "synchronize owned product window", err);
        }
        // Native tokens, rather than this callback's frequency, drive rendering.
        self.service_resize_allocation();
        self.dispatch_native_frame_round(event_loop);
        // Include retries created by this round in the single wait decision.
        // Terminal wakes only make this round runnable. Acknowledge and drain
        // here, after ready hosts, so a drain cannot requeue itself inside
        // winit's user-event loop and postpone redraw/input dispatch.
        self.poll_background_work(event_loop);
        for (window, title) in [
            (self.window.as_deref(), "Datum EDA"),
            (
                self.global_preferences_window.as_deref(),
                "Global Preferences — Datum",
            ),
            (
                self.project_preferences_window.as_deref(),
                "Project Preferences — Datum",
            ),
            (
                self.owned_form_window.as_deref(),
                self.runtime
                    .as_ref()
                    .and_then(crate::owned_form_window::FormClass::current)
                    .map_or("Datum", crate::owned_form_window::FormClass::title),
            ),
        ] {
            if let Some(window) = window
                && let Some(failed) = self.frames.take_failure_title_change(window.id())
            {
                // A stalled main surface cannot draw its own recovery message.
                // Expose the native title until the surface can paint again.
                if self
                    .window
                    .as_ref()
                    .is_some_and(|main| main.id() == window.id())
                {
                    window.set_decorations(failed);
                }
                if failed {
                    window.set_title(&format!(
                        "{title} — Rendering paused; F5 to Retry or close window"
                    ));
                } else {
                    window.set_title(title);
                }
            }
        }
        self.poll_resize_smoke_start();
        self.request_restored_native_frames();
        if let Err(err) = app_shell::resource_measurements::poll(self) {
            fatal_gui_error(event_loop, "resource observation incomplete", err);
        }
        if let Err(err) = app_shell::gpu_allocation_measurements::poll() {
            fatal_gui_error(event_loop, "GPU allocation observation incomplete", err);
        }
        if let Err(err) = app_shell::private_text_measurements::poll() {
            fatal_gui_error(event_loop, "private text observation incomplete", err);
        }
        self.end_native_round_observation(event_loop);
        event_loop.set_control_flow(self.frames.take_control_flow());
    }
}

#[cfg(test)]
#[path = "native_owned_escape_tests.rs"]
mod native_owned_escape_tests;
