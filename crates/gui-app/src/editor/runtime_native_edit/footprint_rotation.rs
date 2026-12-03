//! PCB quarter-turn commands share the footprint Move pose and native writer.
use super::*;
use datum_gui_protocol::gui_menu_model::selected_board_footprint;
use eda_engine::substrate::ObjectId;

impl Runtime {
    fn preview_reference_turns(&mut self, identity: (ObjectId, ObjectId), turns: usize) {
        let turns = turns % 4;
        if turns == 0 {
            return;
        }
        let mut scene = self.workspace().scene.clone();
        let Some(text) = scene
            .component_texts
            .iter_mut()
            .find(|text| text.pcb_reference_owner() == Some(identity))
        else {
            return;
        };
        if !text.cached_polygons.is_empty() {
            return;
        }
        text.rotation_degrees = (text.rotation_degrees - 90.0 * turns as f32).rem_euclid(360.0);
        if self.native_edit.pending_move_base.is_none() {
            self.native_edit.pending_move_base = Some((false, self.workspace().scene.clone()));
        }
        self.set_move_scene(false, scene);
    }

    pub(super) fn continue_reference_turns(&mut self, applied: bool) {
        let Some((identity, repeats)) = self.native_edit.reference_rotation.take() else {
            return;
        };
        if applied
            && repeats > 0
            && self
                .workspace()
                .schematic_authoring
                .selected_display_field
                .as_ref()
                .is_some_and(|field| {
                    field
                        .board_reference_element
                        .map(|element| (field.symbol, element))
                        == Some(identity)
                })
        {
            self.rotate_board_footprint();
            if let Some((_, queued)) = &mut self.native_edit.reference_rotation {
                *queued = repeats - 1;
                self.preview_reference_turns(identity, repeats - 1);
            }
        }
    }
    pub(crate) fn rotate_board_footprint(&mut self) -> bool {
        if self.workspace().ui.layout.focused_content() != PaneContent::Board {
            return false;
        }
        if let Some(field) = self
            .workspace()
            .schematic_authoring
            .selected_display_field
            .as_ref()
            && let Some(element) = field.board_reference_element
        {
            let Some(action) = field.board_reference_rotation(self.workspace()) else {
                return self.board_authoring_error("Select a current, visible, unlocked Reference");
            };
            let identity = (field.symbol, element);
            let basis = field.basis.clone();
            if let Some((pending, repeats)) = &mut self.native_edit.reference_rotation
                && *pending == identity
                && self.native_edit.pending.is_some()
            {
                *repeats += 1;
                self.preview_reference_turns(identity, 1);
                return true;
            }
            let idle = !self.native_edit.pending();
            self.session.workspace_mut().authoring.gesture.view_basis = Some(basis);
            self.queue_native_edit(action);
            if idle && self.native_edit.pending.is_some() {
                self.native_edit.reference_rotation = Some((identity, 0));
                self.preview_reference_turns(identity, 1);
            }
            return true;
        }
        let component = match selected_board_footprint(self.workspace()) {
            Ok(id) => id,
            Err(reason) => return self.board_authoring_error(reason),
        };
        let pane = self.workspace().ui.layout.focused;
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
        if self.native_edit.preview.is_some() {
            self.cancel_native_move();
        }
        true
    }
}
