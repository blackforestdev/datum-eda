//! PCB quarter-turn commands share the footprint Move pose and native writer.
use super::*;
use datum_gui_protocol::gui_menu_model::selected_board_footprint;

impl Runtime {
    pub(crate) fn rotate_board_footprint(&mut self) -> bool {
        if self.workspace().ui.layout.focused_content() != PaneContent::Board {
            return false;
        }
        let component = match selected_board_footprint(self.workspace()) {
            Ok(id) => id,
            Err(reason) => return self.board_authoring_error(reason),
        };
        let pane = self.workspace().ui.layout.focused;
        if self.native_edit.pending() {
            if let Some((owner, queued)) = self.native_edit.repeating_rotation
                && owner == component
            {
                return self.show_queued_footprint_turns(owner, queued.saturating_add(1));
            }
            return self.board_authoring_error("Wait for the pending edit before rotating");
        }
        if self.native_edit.preview.is_some() {
            if !self.guard_native_authoring_view(Some(pane)) {
                return true;
            }
            if let Some(NativeMovePreview::Footprint(preview)) = &mut self.native_edit.preview
                && preview.component.component_uuid == component.to_string()
            {
                if let Err(error) = preview.rotate_clockwise() {
                    return self.board_authoring_error(error.to_string());
                }
                self.native_edit.pending_position = self
                    .native_edit
                    .exact_position
                    .or(self.native_edit.pending_position)
                    .or(self.native_edit.current_position)
                    .or(Some(preview.component.position));
                self.invalidate_frame();
                return true;
            }
            return self.board_authoring_error("Finish or cancel the active placement first");
        }

        let basis = match self.capture_native_authoring_view(Some(pane)) {
            Ok(basis) => basis,
            Err(reason) => return self.board_authoring_error(reason),
        };
        let scene = &self.workspace().scene;
        let target = component.to_string();
        let Some(origin) = scene
            .components
            .iter()
            .find(|part| part.component_uuid == target)
            .map(|part| part.position)
        else {
            return self.board_authoring_error("Footprint is unavailable in this Board");
        };
        let mut preview = match FootprintMovePreview::begin(
            scene,
            &target,
            origin,
            self.workspace().authoring.snap,
        ) {
            Ok(preview) => preview,
            Err(error) => return self.board_authoring_error(error.to_string()),
        };
        if let Err(error) = preview.rotate_clockwise() {
            return self.board_authoring_error(error.to_string());
        }
        let preview = NativeMovePreview::Footprint(preview);
        let action = match preview.action(origin) {
            Ok(action) => action,
            Err(error) => return self.board_authoring_error(error.to_string()),
        };
        self.native_edit.preview_tip = self
            .workspace()
            .supervision
            .journal
            .accepted_transaction_tip
            .clone();
        self.native_edit.preview = Some(preview);
        self.session.workspace_mut().authoring.gesture.view_basis = Some(basis);
        self.queue_native_edit(action);
        if self.native_edit.pending() {
            self.native_edit.repeating_rotation = Some((component, 0));
        } else {
            self.cancel_native_move();
        }
        true
    }

    // The saved edit advances one turn per journal entry. While it catches up,
    // project the whole accepted key sequence from the current write's base.
    fn show_queued_footprint_turns(
        &mut self,
        owner: eda_engine::substrate::ObjectId,
        queued: usize,
    ) -> bool {
        let Some((false, base)) = &self.native_edit.pending_move_base else {
            return self.board_authoring_error("The original footprint pose is unavailable");
        };
        let scene = (|| -> Result<_> {
            let mut preview = FootprintMovePreview::begin(
                base,
                &owner.to_string(),
                PointNm { x: 0, y: 0 },
                self.workspace().authoring.snap,
            )?;
            for _ in 0..(1 + queued % 4) % 4 {
                preview.rotate_clockwise()?;
            }
            preview.scene_at(preview.component.position)
        })();
        match scene {
            Ok(scene) => {
                self.native_edit.repeating_rotation = Some((owner, queued));
                self.set_move_scene(false, scene);
                true
            }
            Err(error) => self.board_authoring_error(error.to_string()),
        }
    }

    pub(super) fn continue_footprint_rotation(&mut self, applied: bool) {
        if let Some((owner, queued)) = self.native_edit.repeating_rotation.take()
            && applied
            && queued > 0
            && self.application_focus()
                == datum_gui_protocol::ApplicationFocus::Editor(self.workspace().ui.layout.focused)
            && selected_board_footprint(self.workspace()) == Ok(owner)
        {
            self.rotate_board_footprint();
            if queued > 1 && self.native_edit.repeating_rotation.is_some() {
                self.show_queued_footprint_turns(owner, queued - 1);
            }
        }
    }
}
