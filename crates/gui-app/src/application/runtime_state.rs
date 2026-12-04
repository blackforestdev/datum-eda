//! Live runtime state; GPU replacement never reconstructs the session or terminal registry.
use super::*;

pub(super) struct Runtime {
    pub(super) native_content: native_content_probe::Probe,
    pub(super) instance: wgpu::Instance,
    pub(super) adapter: wgpu::Adapter,
    pub(super) surface: wgpu::Surface<'static>,
    pub(super) device: wgpu::Device,
    pub(super) device_health: native_device_recovery::DeviceHealth,
    pub(super) queue: wgpu::Queue,
    pub(super) config: wgpu::SurfaceConfiguration,
    // Drop renderer references before recording host attachment retirement.
    pub(super) renderer: Renderer,
    pub(super) surface_transaction: SurfaceTransaction,
    pub(super) scale_factor: f32,
    pub(super) measurements: native_gpu_measurements::Host,
    pub(super) session: LiveDesignSession,
    pub(super) selection_read_cache: runtime_selection::SelectionReadCache,
    pub(super) selection_run: runtime_selection_run::RunWork,
    pub(super) schematic_navigation: runtime_schematic_navigation::NavigationWork,
    pub(super) library_acquisition_work: runtime_library::acquisition::AcquisitionWork,
    pub(super) native_edit: runtime_native_edit::EditWork,
    pub(super) check_work: runtime_check_runs::CheckWork,
    pub(super) folder_browser: folder_browser::FolderBrowser,
    pub(super) project_open: project_open::OpenWork,
    pub(super) native_selection: Option<runtime_selection::NativeSelectionSession>,
    pub(super) selection_gesture: Option<datum_gui_viewport::selection_gesture::SelectionGesture>,
    pub(super) selection_move: Option<runtime_selection_region::SelectionMoveDrag>,
    pub(super) selection_evaluation: Option<selection_region_evaluation::RegionEvaluation>,
    pub(super) selection_release_suppressed: bool,
    pub(super) component_presented_hits:
        gui_runtime_support::presented_hit_regions::PresentedHitRegions,
    pub(super) component_pointer_press: Option<(eda_engine::substrate::ObjectId, HitTarget)>,
    pub(super) selection_tick: Option<std::time::Instant>,
    pub(super) render_sources: datum_gui_render::render_input::SourceEpoch,
    /// Camera for the renderer's live board leaf. Pointer and focused commands
    /// reach it only when their typed pane route names that leaf; schematic and
    /// additional-pane cameras remain independently warm in `pane_cameras`.
    pub(super) camera: CameraState,
    /// Warm per-leaf view cameras keyed by `PaneId` (decision 021, P2.1b).
    pub(super) pane_cameras: PaneCameras,
    pub(super) last_cursor_pos: Option<(f32, f32)>,
    pub(super) pan_gesture: PanGestureState,
    pub(super) dock_drag_active: bool,
    pub(super) terminal_tab_drag: Option<terminal_tab_drag::TerminalTabDrag>,
    pub(super) terminal_tab_drag_release_suppressed: bool,
    pub(super) terminal_split_drag: Option<TerminalSplitDividerDrag>,
    pub(super) terminal_text_selection_drag:
        Option<runtime_terminal_pointer::TerminalSelectionPoint>,
    /// In-progress split divider-drag resize (decision 021), or `None`. Consumer
    /// view state; never journaled.
    pub(super) divider_drag: Option<DividerDrag>,
    pub(super) terminal_mouse_button: Option<MouseButton>,
    pub(super) modifiers: ModifiersState,
    pub(super) menu_keys: runtime_menu_actions::MenuKeyOwnership,
    pub(super) presented_hits: gui_runtime_support::presented_hit_regions::PresentedHitRegions,
    /// Console input/lifetime queries must not prepare a dirty workspace frame.
    pub(super) presented_console_layout: Option<datum_gui_render::ConsoleOverlayLayout>,
    pub(super) terminal_accessibility:
        terminal_accessibility_bridge::LinuxTerminalAccessibilityBridge,
    pub(super) terminal_sessions: TerminalSessionRegistry,
    pub(super) terminal_launch_context: Option<TerminalLaunchContext>,
    pub(super) terminal_profiles: terminal_profile::TerminalProfileCatalog,
    pub(super) workspace_include_review: bool,
    pub(super) terminal_production_refresh_pending: bool,
    pub(super) terminal_workspace_refresh_pending: bool,
    pub(super) terminal_production_refresh_due: Option<std::time::Instant>,
    pub(super) terminal_production_refresh_attempts: u8,
    pub(super) clipboard: Option<Clipboard>,
    pub(super) pending_terminal_clipboard_write:
        Option<runtime_terminal_clipboard::PendingTerminalClipboardWrite>,
    pub(super) terminal_notification_bridge:
        runtime_terminal_notifications::TerminalNotificationBridge,
    pub(super) window_focused: bool,
    pub(super) application_shutdown_started: Option<std::time::Instant>,
    pub(super) application_shutdown_blocked: bool,
    pub(super) recovery_work: working_recovery::RecoveryWork,
    pub(super) global_preferences_raise_requested: bool,
    pub(super) global_preferences: global_preferences_runtime::GlobalPreferencesCoordinator,
    pub(super) project_preferences_raise_requested: bool,
    pub(super) project_preferences: project_preferences_runtime::ProjectPreferencesCoordinator,
    // Rust drops fields in declaration order. Keep the native display alive
    // until every GPU handle (including unused backend instances) is destroyed.
    pub(super) window: std::sync::Arc<Window>,
}
