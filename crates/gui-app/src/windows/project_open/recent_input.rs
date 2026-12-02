//! Recovery actions and input ownership while the prior workspace is retained.
use super::*;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::keyboard::{Key, NamedKey};

impl Runtime {
    pub(crate) fn activate_recent_open_hit(&mut self, target: &HitTarget) -> bool {
        let Some(RecentOpenState::Failed { name, missing, .. }) = &self.workspace().ui.recent_open
        else {
            return false;
        };
        match target {
            HitTarget::RecentOpenLocate if *missing => {
                let name = name.clone();
                if self.open_project() {
                    self.project_open.locating_recent = Some(name);
                }
                true
            }
            HitTarget::RecentOpenBack => self.close_project_open(),
            _ => false,
        }
    }

    pub(crate) fn handle_recent_open_event(&mut self, event: &WindowEvent) -> bool {
        if matches!(event, WindowEvent::Focused(false)) {
            self.project_open.recent_pointer_down = false;
            self.project_open.recent_pressed_control = None;
        }
        // Opening may have finished while this button was held. Its release
        // belongs to the opening surface, never to the newly published editor.
        if matches!(
            event,
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state: ElementState::Released,
                ..
            }
        ) && std::mem::take(&mut self.project_open.recent_pointer_down)
        {
            if let Some(target) = self.project_open.recent_pressed_control.take()
                && self
                    .last_cursor_pos
                    .and_then(|(x, y)| self.presented_hits.hit_test(x, y))
                    == Some(&target)
            {
                self.activate_recent_open_hit(&target);
            }
            return true;
        }
        if self.workspace().ui.recent_open.is_none() {
            return false;
        }
        match event {
            WindowEvent::CursorMoved { position, .. } => {
                self.last_cursor_pos = Some((position.x as f32, position.y as f32));
            }
            WindowEvent::CursorLeft { .. } => self.last_cursor_pos = None,
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                self.project_open.recent_pointer_down = true;
                self.project_open.recent_pressed_control = self
                    .last_cursor_pos
                    .and_then(|(x, y)| self.presented_hits.hit_test(x, y))
                    .filter(|target| {
                        matches!(
                            target,
                            HitTarget::RecentOpenLocate | HitTarget::RecentOpenBack
                        )
                    })
                    .cloned();
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed && !event.repeat =>
            {
                if let Some(RecentOpenState::Failed {
                    back_focused,
                    missing,
                    ..
                }) = &mut self.session.workspace_mut().ui.recent_open
                {
                    match &event.logical_key {
                        Key::Named(NamedKey::Tab) if *missing => {
                            *back_focused = !*back_focused;
                            self.invalidate_frame();
                        }
                        Key::Named(NamedKey::Enter | NamedKey::Space) => {
                            let target = if *back_focused || !*missing {
                                HitTarget::RecentOpenBack
                            } else {
                                HitTarget::RecentOpenLocate
                            };
                            self.activate_recent_open_hit(&target);
                        }
                        Key::Named(NamedKey::Escape) => {
                            self.menu_keys.consume_escape_release(
                                &event.logical_key,
                                event.state,
                                true,
                            );
                            self.close_project_open();
                        }
                        _ => {}
                    }
                }
            }
            WindowEvent::KeyboardInput { .. }
            | WindowEvent::Ime(_)
            | WindowEvent::MouseWheel { .. }
            | WindowEvent::MouseInput { .. }
            | WindowEvent::Touch(_) => {}
            _ => return false,
        }
        true
    }
}
