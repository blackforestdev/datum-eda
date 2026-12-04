//! Workspace character shortcuts as one typed production dispatch table.

use crate::Runtime;
use datum_gui_protocol::{SessionCommand, WorkspaceTool};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum WorkspaceCharacterAction {
    SetTool(WorkspaceTool),
    RotateFootprint,
    SelectAll,
    CopyDesign,
    CutDesign,
    PasteDesign,
    Save,
    OpenProject,
    NewProject,
    Undo,
    Redo,
    FitCamera,
    ZoomOut,
    FitReviewTarget,
    TogglePaneZoom,
    CycleCrosshair,
    PreviousReview,
    NextReview,
}

pub(super) fn character_action(text: &str, control: bool) -> Option<WorkspaceCharacterAction> {
    let action = match text {
        value if value.eq_ignore_ascii_case("c") && control => WorkspaceCharacterAction::CopyDesign,
        value if value.eq_ignore_ascii_case("x") && control => WorkspaceCharacterAction::CutDesign,
        value if value.eq_ignore_ascii_case("v") && control => {
            WorkspaceCharacterAction::PasteDesign
        }
        value if value.eq_ignore_ascii_case("s") && control => WorkspaceCharacterAction::Save,
        value if value.eq_ignore_ascii_case("n") && control => WorkspaceCharacterAction::NewProject,
        value if value.eq_ignore_ascii_case("o") && control => {
            WorkspaceCharacterAction::OpenProject
        }
        value if value.eq_ignore_ascii_case("z") && control => WorkspaceCharacterAction::Undo,
        value if value.eq_ignore_ascii_case("y") && control => WorkspaceCharacterAction::Redo,
        value if value.eq_ignore_ascii_case("a") && control => WorkspaceCharacterAction::SelectAll,
        "-" if control => WorkspaceCharacterAction::ZoomOut,
        value if value.eq_ignore_ascii_case("s") => {
            WorkspaceCharacterAction::SetTool(WorkspaceTool::Select)
        }
        value if value.eq_ignore_ascii_case("b") => {
            WorkspaceCharacterAction::SetTool(WorkspaceTool::PlaceBoardText)
        }
        value if value.eq_ignore_ascii_case("v") => {
            WorkspaceCharacterAction::SetTool(WorkspaceTool::PlaceBoardVia)
        }
        value if value.eq_ignore_ascii_case("m") => {
            WorkspaceCharacterAction::SetTool(WorkspaceTool::Move)
        }
        value if value.eq_ignore_ascii_case("r") && !control => {
            WorkspaceCharacterAction::RotateFootprint
        }
        value if value.eq_ignore_ascii_case("x") && !control => {
            WorkspaceCharacterAction::SetTool(WorkspaceTool::DrawBoardTrack)
        }
        value if value.eq_ignore_ascii_case("f") => WorkspaceCharacterAction::FitCamera,
        value if value.eq_ignore_ascii_case("t") => WorkspaceCharacterAction::FitReviewTarget,
        value if value.eq_ignore_ascii_case("z") => WorkspaceCharacterAction::TogglePaneZoom,
        value if value.eq_ignore_ascii_case("c") => WorkspaceCharacterAction::CycleCrosshair,
        "[" => WorkspaceCharacterAction::PreviousReview,
        "]" => WorkspaceCharacterAction::NextReview,
        _ => return None,
    };
    Some(action)
}

pub(super) fn apply(runtime: &mut Runtime, action: WorkspaceCharacterAction) -> bool {
    match action {
        WorkspaceCharacterAction::CopyDesign => runtime.copy_design_selection(false),
        WorkspaceCharacterAction::CutDesign => runtime.copy_design_selection(true),
        WorkspaceCharacterAction::PasteDesign => runtime.paste_design_clipboard(),
        WorkspaceCharacterAction::Save => runtime
            .queue_native_edit(datum_gui_protocol::native_edit_client::NativeEditAction::Save),
        WorkspaceCharacterAction::NewProject => runtime.activate_gui_local_menu_action(
            "project.new.open",
            crate::runtime_view_actions::action_evidence::EntrySurface::Shortcut,
        ),
        WorkspaceCharacterAction::OpenProject => runtime.activate_gui_local_menu_action(
            "project.open",
            crate::runtime_view_actions::action_evidence::EntrySurface::Shortcut,
        ),
        WorkspaceCharacterAction::Undo => {
            runtime.queue_native_history(runtime.modifiers.shift_key())
        }
        WorkspaceCharacterAction::Redo => runtime.queue_native_history(true),
        WorkspaceCharacterAction::SelectAll => runtime.native_select_all(),
        WorkspaceCharacterAction::RotateFootprint => {
            !runtime.modifiers.intersects(
                winit::keyboard::ModifiersState::ALT
                    | winit::keyboard::ModifiersState::SUPER
                    | winit::keyboard::ModifiersState::CONTROL,
            ) && (runtime.rotate_schematic_display_field() || runtime.rotate_board_footprint())
        }
        WorkspaceCharacterAction::SetTool(WorkspaceTool::DrawBoardTrack)
            if runtime.workspace().ui.layout.focused_content()
                != datum_gui_protocol::PaneContent::Board
                || runtime.modifiers.alt_key()
                || runtime.modifiers.super_key() =>
        {
            false
        }
        WorkspaceCharacterAction::SetTool(tool) => runtime.set_workspace_tool(tool),
        WorkspaceCharacterAction::FitCamera => runtime.activate_gui_local_menu_action(
            "view.fit",
            crate::runtime_view_actions::action_evidence::EntrySurface::Shortcut,
        ),
        WorkspaceCharacterAction::ZoomOut => runtime.activate_gui_local_menu_action(
            "view.zoom_out",
            crate::runtime_view_actions::action_evidence::EntrySurface::Shortcut,
        ),
        WorkspaceCharacterAction::FitReviewTarget => runtime.fit_review_target(),
        WorkspaceCharacterAction::TogglePaneZoom => {
            runtime.pane_toggle_zoom();
            true
        }
        WorkspaceCharacterAction::CycleCrosshair => {
            runtime.cycle_crosshair_style();
            true
        }
        WorkspaceCharacterAction::PreviousReview => {
            runtime.dispatch_session_command(SessionCommand::SelectPreviousReviewAction)
        }
        WorkspaceCharacterAction::NextReview => {
            runtime.dispatch_session_command(SessionCommand::SelectNextReviewAction)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{WorkspaceCharacterAction, character_action};
    use datum_gui_protocol::WorkspaceTool;

    #[test]
    fn production_character_dispatch_table_covers_every_workspace_hotkey() {
        for (key, expected) in [
            (
                "s",
                WorkspaceCharacterAction::SetTool(WorkspaceTool::Select),
            ),
            (
                "b",
                WorkspaceCharacterAction::SetTool(WorkspaceTool::PlaceBoardText),
            ),
            (
                "v",
                WorkspaceCharacterAction::SetTool(WorkspaceTool::PlaceBoardVia),
            ),
            ("m", WorkspaceCharacterAction::SetTool(WorkspaceTool::Move)),
            (
                "x",
                WorkspaceCharacterAction::SetTool(WorkspaceTool::DrawBoardTrack),
            ),
            ("r", WorkspaceCharacterAction::RotateFootprint),
            ("f", WorkspaceCharacterAction::FitCamera),
            ("t", WorkspaceCharacterAction::FitReviewTarget),
            ("z", WorkspaceCharacterAction::TogglePaneZoom),
            ("c", WorkspaceCharacterAction::CycleCrosshair),
            ("[", WorkspaceCharacterAction::PreviousReview),
            ("]", WorkspaceCharacterAction::NextReview),
        ] {
            assert_eq!(character_action(key, false), Some(expected));
            assert_eq!(
                character_action(&key.to_ascii_uppercase(), false),
                Some(expected)
            );
        }
        assert_eq!(
            character_action("c", true),
            Some(WorkspaceCharacterAction::CopyDesign)
        );
        assert_eq!(
            character_action("x", true),
            Some(WorkspaceCharacterAction::CutDesign)
        );
        assert_eq!(
            character_action("v", true),
            Some(WorkspaceCharacterAction::PasteDesign)
        );
        assert_eq!(character_action("q", false), None);
        assert_eq!(character_action("o", false), None);
        assert_eq!(character_action("n", false), None);
        assert_eq!(character_action("-", false), None);
        assert_eq!(
            character_action("-", true),
            Some(WorkspaceCharacterAction::ZoomOut)
        );
        for key in ["n", "N"] {
            assert_eq!(
                character_action(key, true),
                Some(WorkspaceCharacterAction::NewProject)
            );
        }
        for key in ["o", "O"] {
            assert_eq!(
                character_action(key, true),
                Some(WorkspaceCharacterAction::OpenProject)
            );
        }
    }
}
