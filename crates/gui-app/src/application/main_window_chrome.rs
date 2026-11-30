//! Native gestures for the main window's shared menu and title row.
use super::*;
use datum_gui_render::{TITLE_BAR_RESIZE_RIM, TitleBarTarget, title_bar_target};
use std::time::{Duration, Instant};
use winit::window::{CursorIcon, ResizeDirection};

type Point = (f32, f32);

#[derive(Clone, Copy)]
enum Press {
    Title(Point),
    Button(TitleBarTarget),
    NativeGesture,
}

#[derive(Default)]
pub(crate) struct MainWindowChrome {
    pointer: Option<Point>,
    press: Option<Press>,
    last_title_click: Option<(Point, Instant)>,
    resizable_edges: Option<bool>,
}

fn resize_edge((x, y): Point, width: f32, height: f32, rim: f32) -> Option<ResizeDirection> {
    if x < 0.0 || y < 0.0 || x >= width || y >= height {
        return None;
    }
    use ResizeDirection::*;
    match (x < rim, x >= width - rim, y < rim, y >= height - rim) {
        (true, _, true, _) => Some(NorthWest),
        (true, _, _, true) => Some(SouthWest),
        (_, true, true, _) => Some(NorthEast),
        (_, true, _, true) => Some(SouthEast),
        (true, _, _, _) => Some(West),
        (_, true, _, _) => Some(East),
        (_, _, true, _) => Some(North),
        (_, _, _, true) => Some(South),
        _ => None,
    }
}

fn popup_owns_title_press(target: TitleBarTarget, marking: bool, clipboard: bool) -> bool {
    target == TitleBarTarget::Drag && (marking || clipboard)
}

fn same_click(origin: Point, point: Point, scale: f32) -> bool {
    (origin.0 - point.0).hypot(origin.1 - point.1) < 4.0 * scale
}

impl MainWindowChrome {
    fn edge(&mut self, runtime: &Runtime, pos: Point) -> Option<ResizeDirection> {
        let edge = resize_edge(
            pos,
            runtime.config.width as f32,
            runtime.config.height as f32,
            TITLE_BAR_RESIZE_RIM * runtime.scale_factor,
        )?;
        // is_maximized can round-trip to X11. Query once per changed extent,
        // only when the pointer actually reaches the rim.
        let enabled = self.resizable_edges.get_or_insert_with(|| {
            runtime.window.is_resizable()
                && !runtime.window.is_maximized()
                && runtime.window.fullscreen().is_none()
        });
        enabled.then_some(edge)
    }

    pub(super) fn resize_cursor(&mut self, runtime: &Runtime, pos: Point) -> Option<CursorIcon> {
        self.edge(runtime, pos).map(Into::into)
    }
}

impl App {
    pub(super) fn handle_main_window_chrome(
        &mut self,
        event_loop: &ActiveEventLoop,
        event: &WindowEvent,
    ) -> bool {
        let Some(runtime) = self.runtime.as_mut() else {
            return false;
        };
        let chrome = &mut self.window_chrome;
        match event {
            WindowEvent::Focused(false) | WindowEvent::ScaleFactorChanged { .. } => {
                *chrome = MainWindowChrome::default();
            }
            WindowEvent::Resized(_) => chrome.resizable_edges = None,
            WindowEvent::CursorLeft { .. } => chrome.pointer = None,
            WindowEvent::CursorMoved { position, .. } => {
                let point = (position.x as f32, position.y as f32);
                chrome.pointer = Some(point);
                if let Some(Press::Title(origin)) = chrome.press {
                    if !same_click(origin, point, runtime.scale_factor) {
                        chrome.press = Some(Press::NativeGesture);
                        chrome.last_title_click = None;
                        if let Err(err) = runtime.window.drag_window() {
                            append_gui_diagnostic_line(format!("title bar drag: {err}"));
                        }
                    }
                    return true;
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                chrome.press = None;
                let previous = chrome.last_title_click.take();
                let Some(pos) = chrome.pointer else {
                    return false;
                };
                let edge = chrome.edge(runtime, pos);
                let target =
                    title_bar_target(&runtime.current_layout(), pos.0, pos.1, edge.is_some());
                if let Some(direction) = edge.filter(|_| target.is_none()) {
                    chrome.press = Some(Press::NativeGesture);
                    if let Err(err) = runtime.window.drag_resize_window(direction) {
                        append_gui_diagnostic_line(format!("window edge resize: {err}"));
                    }
                    return true;
                }
                let Some(target) = target else {
                    return false;
                };
                // A popup owns its outside click, including any release over the
                // title. Let the ordinary menu dispatcher resolve that gesture.
                if popup_owns_title_press(
                    target,
                    runtime.marking_menu_active(),
                    runtime.terminal_clipboard_menu_active(),
                ) {
                    return false;
                }
                if let Some(menu) = runtime.workspace().ui.active_menu.clone() {
                    runtime.toggle_menu(&menu);
                    self.frames.invalidate(&runtime.window);
                    if target == TitleBarTarget::Drag {
                        chrome.press = Some(Press::NativeGesture);
                        return true;
                    }
                }
                if target == TitleBarTarget::Drag {
                    if previous.is_some_and(|(origin, at)| {
                        at.elapsed() < Duration::from_millis(500)
                            && same_click(origin, pos, runtime.scale_factor)
                    }) {
                        runtime.window.set_maximized(!runtime.window.is_maximized());
                        chrome.press = Some(Press::NativeGesture);
                    } else {
                        chrome.press = Some(Press::Title(pos));
                    }
                } else {
                    chrome.press = Some(Press::Button(target));
                }
                return true;
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => {
                let Some(press) = chrome.press.take() else {
                    return false;
                };
                let Some(point) = chrome.pointer else {
                    return true;
                };
                let resize_rim = chrome.edge(runtime, point).is_some();
                let target =
                    title_bar_target(&runtime.current_layout(), point.0, point.1, resize_rim);
                match press {
                    Press::Title(origin)
                        if target == Some(TitleBarTarget::Drag)
                            && same_click(origin, point, runtime.scale_factor) =>
                    {
                        chrome.last_title_click = Some((point, Instant::now()));
                    }
                    Press::Button(button) if target == Some(button) => match button {
                        TitleBarTarget::Minimize => runtime.window.set_minimized(true),
                        TitleBarTarget::MaximizeRestore => {
                            runtime.window.set_maximized(!runtime.window.is_maximized())
                        }
                        TitleBarTarget::Close => self.request_controlled_close(event_loop),
                        TitleBarTarget::Drag => {}
                    },
                    _ => {}
                }
                return true;
            }
            _ => {}
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn outside_title_click_stays_with_open_popup_while_window_buttons_remain_available() {
        use TitleBarTarget::*;
        for (marking, clipboard) in [(true, false), (false, true)] {
            assert!(popup_owns_title_press(Drag, marking, clipboard));
            for button in [Minimize, MaximizeRestore, Close] {
                assert!(!popup_owns_title_press(button, marking, clipboard));
            }
        }
        assert!(!popup_owns_title_press(Drag, false, false));
    }

    #[test]
    fn window_resize_rim_distinguishes_edges_corners_and_client_content() {
        use ResizeDirection::*;
        for (point, expected) in [
            ((0., 0.), Some(NorthWest)),
            ((998., 0.), Some(NorthEast)),
            ((0., 598.), Some(SouthWest)),
            ((998., 598.), Some(SouthEast)),
            ((300., 0.), Some(North)),
            ((400., 599.), Some(South)),
            ((0., 200.), Some(West)),
            ((999., 200.), Some(East)),
            ((300., 16.), None),
            ((1000., 0.), None),
            ((-1., 599.), None),
        ] {
            assert_eq!(resize_edge(point, 1000., 600., 4.), expected);
        }
        assert!(same_click((20., 20.), (24., 22.), 2.0));
        assert!(!same_click((20., 20.), (24., 22.), 1.0));
    }
}
