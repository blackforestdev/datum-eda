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
    queued: VecDeque<Edit>,
}

impl Runtime {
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
                    && (f.symbol, f.board_reference_element, f.role) == edits.owner
            })
    }

    pub(crate) fn turn_selected_field(&mut self) -> bool {
        self.edit_reference(Edit::Turn)
    }
    pub(crate) fn move_selected_field(&mut self, at: PointNm) -> bool {
        self.edit_reference(Edit::Place(at))
    }

    fn edit_reference(&mut self, edit: Edit) -> bool {
        let Some(field) = self.editable_reference() else {
            return self.board_authoring_error("Select a current, visible, unlocked Reference");
        };
        let owner = (field.symbol, field.board_reference_element, field.role);
        if self.native_edit.pending() && self.can_chain_reference_edit() {
            self.native_edit
                .reference_edits
                .as_mut()
                .unwrap()
                .queued
                .push_back(edit);
            self.preview_reference_edits(owner, [edit]);
            return true;
        }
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
        self.queue_native_edit(action);
        if idle && self.native_edit.pending.is_some() {
            self.native_edit.reference_edits = Some(ReferenceEdits {
                owner,
                queued: VecDeque::new(),
            });
            self.preview_reference_edits(owner, [edit]);
        }
        true
    }

    fn preview_reference_edits(
        &mut self,
        owner: (
            ObjectId,
            Option<ObjectId>,
            datum_gui_protocol::schematic_authoring::DisplayField,
        ),
        edits: impl IntoIterator<Item = Edit>,
    ) {
        let Some(element) = owner.1 else {
            let Some(field) = self.editable_reference().cloned() else {
                return;
            };
            let Some(mut scene) =
                datum_gui_protocol::camera_scene_for_pane(self.workspace(), field.basis.pane)
                    .cloned()
            else {
                return;
            };
            let base = scene.clone();
            let mut position = field.position;
            for edit in edits {
                let at = match edit {
                    Edit::Turn => None,
                    Edit::Place(p) => Some(p),
                };
                if !scene.preview_symbol_field(&field.key, at) {
                    return;
                }
                if let Some(at) = at {
                    position = at;
                }
            }
            if self.native_edit.pending_move_base.is_none() {
                self.native_edit.pending_move_base = Some((true, base));
            }
            let editor = &mut self.session.workspace_mut().schematic_authoring;
            editor.selected_display_field.as_mut().unwrap().position = position;
            editor.circuit_basis = Some(field.basis);
            self.set_move_scene(true, scene);
            return;
        };
        let mut scene = self.workspace().scene.clone();
        let Some(text) = scene
            .component_texts
            .iter_mut()
            .find(|text| text.pcb_reference_owner() == Some((owner.0, element)))
        else {
            return;
        };
        for edit in edits {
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
        if !admitted {
            if self.selection_gesture.is_some() {
                self.cancel_native_selection_gesture();
            }
            return;
        }
        if let Some(next) = edits.queued.pop_front() {
            self.edit_reference(next);
            if self.native_edit.reference_edits.is_some() && !edits.queued.is_empty() {
                self.preview_reference_edits(edits.owner, edits.queued.iter().copied());
                self.native_edit.reference_edits = Some(edits);
            }
        }
    }
}
