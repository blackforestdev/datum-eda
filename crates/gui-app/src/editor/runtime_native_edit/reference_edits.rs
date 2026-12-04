//! Keep pointer and keyboard edits on the selected reference responsive while
//! its journal operations are committed in gesture order.
use super::*;
use datum_gui_protocol::schematic_authoring::SelectedDisplayField;
use eda_engine::substrate::ObjectId;
use std::collections::VecDeque;

#[derive(Clone, Copy)]
enum Edit {
    Turn,
    Place(PointNm),
}

pub(super) struct ReferenceEdits {
    owner: (
        ObjectId,
        Option<ObjectId>,
        datum_gui_protocol::schematic_authoring::DisplayField,
    ),
    queued: VecDeque<(SelectedDisplayField, Edit)>,
}

impl ReferenceEdits {
    pub(super) fn remaining(&self) -> usize {
        self.queued.len() + 1
    }
}

impl Runtime {
    pub(crate) fn schematic_field_write_pending(&self) -> bool {
        self.native_edit.pending.is_some()
            && !self.native_edit.blocked
            && self
                .native_edit
                .reference_edits
                .as_ref()
                .is_some_and(|edits| edits.owner.1.is_none())
    }

    fn editable_reference(&self) -> Option<&SelectedDisplayField> {
        let field = self
            .workspace()
            .schematic_authoring
            .selected_display_field
            .as_ref()?;
        if field.board_reference_element.is_some() {
            field.board_reference_rotation(self.workspace())?;
        } else if field.locked
            || !field.current(self.workspace())
            || field.basis.pane != self.workspace().ui.layout.focused
        {
            return None;
        }
        Some(field)
    }

    pub(crate) fn can_chain_reference_edit(&self) -> bool {
        let Some(edits) = &self.native_edit.reference_edits else {
            return false;
        };
        !self.native_edit.blocked
            && !self.check_work.pending()
            && self.editable_reference().is_some_and(|f| {
                self.application_focus()
                    == datum_gui_protocol::ApplicationFocus::Editor(f.basis.pane)
                    && ((f.board_reference_element.is_none() && edits.owner.1.is_none())
                        || (f.symbol, f.board_reference_element, f.role) == edits.owner)
            })
    }

    pub(crate) fn turn_selected_field(&mut self) -> bool {
        self.edit_reference(Edit::Turn)
    }
    pub(crate) fn move_selected_field(&mut self, at: PointNm) -> bool {
        self.edit_reference(Edit::Place(at))
    }

    fn edit_reference(&mut self, edit: Edit) -> bool {
        let Some(field) = self.editable_reference().cloned() else {
            return self.board_authoring_error("Select a current, visible, unlocked Reference");
        };
        if self.native_edit.pending() && self.can_chain_reference_edit() {
            self.native_edit
                .reference_edits
                .as_mut()
                .unwrap()
                .queued
                .push_back((field.clone(), edit));
            self.preview_reference_edit(&field, edit);
            return true;
        }
        self.start_reference_edit(field, edit)
    }

    fn start_reference_edit(&mut self, field: SelectedDisplayField, edit: Edit) -> bool {
        let owner = (field.symbol, field.board_reference_element, field.role);
        let basis = field.basis.clone();
        let action = if owner.1.is_none() {
            let request = match edit {
                Edit::Turn => field.request(None, None, true),
                Edit::Place(at) => field.request(Some(at), None, false),
            };
            let editor = &mut self.session.workspace_mut().schematic_authoring;
            editor.circuit_basis = Some(basis.clone());
            editor.pending_request = Some(request);
            Some(NativeEditAction::Schematic)
        } else {
            match edit {
                Edit::Turn => field.board_reference_rotation(self.workspace()),
                Edit::Place(at) => self
                    .workspace()
                    .scene
                    .pcb_reference_local_position(&field.key, at)
                    .and_then(|local| field.board_reference_move(local)),
            }
        };
        let Some(action) = action else {
            return self.board_authoring_error("Reference placement unavailable");
        };
        let idle = !self.native_edit.pending();
        self.session.workspace_mut().authoring.gesture.view_basis = Some(basis);
        // This field was checked at gesture admission or rebound to its original
        // source on replay. Focus and the Inspector may now belong to the board.
        self.queue_native_edit_for_field(action, owner.1.is_none().then_some(&field));
        if idle && self.native_edit.pending.is_some() {
            self.native_edit.reference_edits = Some(ReferenceEdits {
                owner,
                queued: VecDeque::new(),
            });
            self.preview_reference_edit(&field, edit);
        }
        true
    }

    fn preview_reference_edit(&mut self, field: &SelectedDisplayField, edit: Edit) {
        let Some(element) = field.board_reference_element else {
            let Some(mut scene) =
                datum_gui_protocol::camera_scene_for_pane(self.workspace(), field.basis.pane)
                    .cloned()
            else {
                return;
            };
            let base = scene.clone();
            let at = match edit {
                Edit::Turn => None,
                Edit::Place(point) => Some(point),
            };
            if !scene.preview_symbol_field(&field.key, at) {
                return;
            }
            if self.native_edit.pending_move_base.is_none() {
                self.native_edit.pending_move_base = Some((true, base));
            }
            let editor = &mut self.session.workspace_mut().schematic_authoring;
            if let Some(selected) = editor.selected_display_field.as_mut()
                && selected.key == field.key
                && let Some(at) = at
            {
                selected.position = at;
            }
            editor.circuit_basis = Some(field.basis.clone());
            self.set_move_scene(true, scene);
            return;
        };
        let mut scene = self.workspace().scene.clone();
        let Some(text) = scene
            .component_texts
            .iter_mut()
            .find(|text| text.pcb_reference_owner() == Some((field.symbol, element)))
        else {
            return;
        };
        {
            match edit {
                Edit::Turn => {
                    text.rotation_degrees = (text.rotation_degrees - 90.).rem_euclid(360.)
                }
                Edit::Place(at) => text.position = at,
            }
        }
        if let Some(field) = &mut self
            .session
            .workspace_mut()
            .schematic_authoring
            .selected_display_field
        {
            field.position = text.position;
        }
        if self.native_edit.pending_move_base.is_none() {
            self.native_edit.pending_move_base = Some((false, self.workspace().scene.clone()));
        }
        self.set_move_scene(false, scene);
    }

    pub(super) fn continue_reference_edits(&mut self, applied: bool) {
        let admitted = applied && self.can_chain_reference_edit();
        let Some(mut edits) = self.native_edit.reference_edits.take() else {
            return;
        };
        if !applied || (!admitted && edits.owner.1.is_some()) {
            if self.selection_gesture.is_some() {
                self.cancel_native_selection_gesture();
            }
            return;
        }
        // Selection can change while the journal commits. Each queued gesture
        // carries its original target, independent of the current Inspector.
        if let Some((field, next)) = edits.queued.pop_front() {
            let Some(field) = self.refreshed_display_field(field) else {
                self.board_authoring_error("Field edit target is no longer available");
                return;
            };
            self.start_reference_edit(field, next);
            if self.native_edit.reference_edits.is_some() {
                for (field, edit) in &edits.queued {
                    if let Some(field) = self.refreshed_display_field(field.clone()) {
                        self.preview_reference_edit(&field, *edit);
                    }
                }
                self.native_edit.reference_edits.as_mut().unwrap().queued = edits.queued;
            }
        }
    }
}
