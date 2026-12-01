//! Shared pointer selection for in-window text editors.
use super::*;
impl Runtime {
    pub(crate) fn start_dialog_editor_pointer(
        &mut self,
        region: datum_gui_render::HitRegion,
        x: f32,
        scale: f32,
    ) -> bool {
        let target = match region.target {
            HitTarget::BoardAuthoring(
                datum_gui_protocol::board_authoring_controls::BoardControl::Process(
                    datum_gui_protocol::board_process_form::ProcessControl::Field(field),
                ),
            ) => Target::ProcessField(field),
            HitTarget::BoardAuthoring(
                datum_gui_protocol::board_authoring_controls::BoardControl::Field(field),
            ) => Target::BoardField(field),
            HitTarget::CoordinateEntry(datum_gui_protocol::CoordinateEntryControl::X) => {
                Target::CoordinateX
            }
            HitTarget::CoordinateEntry(datum_gui_protocol::CoordinateEntryControl::Y) => {
                Target::CoordinateY
            }
            HitTarget::Library(ref control) => {
                let Some(target) = super::library_text_editor::pointer_target(self, control) else {
                    return false;
                };
                target
            }
            HitTarget::SchematicName => Target::SchematicName,
            HitTarget::SchematicLabelName => Target::SchematicLabel,
            HitTarget::SchematicReference => Target::SchematicPlacement(PlacementField::Reference),
            HitTarget::SchematicValue => Target::SchematicPlacement(PlacementField::Value),
            HitTarget::SchematicFieldTable(
                datum_gui_protocol::schematic_authoring::field_table::FieldTableControl::Cell(
                    row,
                    field,
                ),
            ) => Target::SchematicFieldTable(row, field),
            HitTarget::NewProjectName => Target::ProjectName,
            HitTarget::NewProjectFolderName => Target::FolderName,
            HitTarget::FolderBrowser(Focus::Path) => Target::Location,
            HitTarget::FolderBrowser(Focus::NameEditor) => Target::EntryName,
            _ => return false,
        };
        let Some(mut snapshot) = self.editor_snapshot(target) else {
            return false;
        };
        let Ok(byte) = datum_gui_render::single_line_caret_at_sized(
            &snapshot.text,
            snapshot.editor,
            region.rect.width / scale,
            (x - region.rect.x) / scale,
            self.component_picker_input_size(matches!(target, Target::LibrarySearch)),
        ) else {
            return true;
        };
        snapshot
            .editor
            .position(&snapshot.text, byte, self.modifiers.shift_key());
        self.store_editor(target, snapshot, false);
        match target {
            Target::ProcessField(field) => {
                if let Some(form) = &mut self.session.workspace_mut().authoring.board_process {
                    form.focus =
                        datum_gui_protocol::board_process_form::ProcessControl::Field(field);
                }
            }
            Target::BoardField(field) => {
                if let Some(setup) = &mut self.session.workspace_mut().authoring.board_controls {
                    setup.focus = Some(
                        datum_gui_protocol::board_authoring_controls::BoardControl::Field(field),
                    );
                }
            }
            Target::CoordinateX | Target::CoordinateY => {
                if let Some(form) = &mut self.session.workspace_mut().authoring.coordinates {
                    form.focus = if target == Target::CoordinateX {
                        datum_gui_protocol::CoordinateEntryControl::X
                    } else {
                        datum_gui_protocol::CoordinateEntryControl::Y
                    };
                }
            }

            Target::SchematicFieldTable(row, field) => {
                if let Some(table) = self
                    .session
                    .workspace_mut()
                    .schematic_authoring
                    .delete_review
                    .as_mut()
                    .and_then(|r| r.fields.as_mut())
                {
                    table.focus_row = row;
                    table.field = field;
                }
            }
            Target::SchematicLabel => {
                if let Some(label) = &mut self.session.workspace_mut().schematic_authoring.label {
                    label.focus = 0;
                }
            }
            Target::SchematicPlacement(field) => {
                self.session.workspace_mut().schematic_authoring.field = field;
            }
            Target::LibraryPath | Target::LibrarySearch => {
                self.session.workspace_mut().library.focus =
                    Some(if target == Target::LibraryPath {
                        datum_gui_protocol::library_browser::LibraryControl::AcquirePath
                    } else {
                        datum_gui_protocol::library_browser::LibraryControl::AcquireSearch
                    });
            }
            Target::LibraryField(..) => {}
            Target::SchematicName => {
                if let Some(d) = &mut self.session.workspace_mut().schematic_authoring.creation {
                    d.focus = 0;
                }
            }
            Target::ProjectName => {
                self.session.workspace_mut().ui.new_project.focus = NewProjectFocus::ProjectName
            }
            Target::FolderName => {
                self.session.workspace_mut().ui.new_project.focus = NewProjectFocus::FolderName
            }
            Target::Location => self.set_folder_navigation_focus(Focus::Path),
            Target::EntryName => self.set_folder_navigation_focus(Focus::NameEditor),
        }
        self.folder_browser.editor_drag = Some(EditorDrag {
            target,
            region,
            scale,
        });
        self.refresh_folder_browser();
        true
    }
    pub(crate) fn drag_dialog_editor_pointer(&mut self, x: f32) -> bool {
        let Some(drag) = &self.folder_browser.editor_drag else {
            return false;
        };
        let target = drag.target;
        let width = drag.region.rect.width / drag.scale;
        let offset = (x - drag.region.rect.x) / drag.scale;
        let Some(mut snapshot) = self.editor_snapshot(target) else {
            self.folder_browser.editor_drag = None;
            return false;
        };
        if let Ok(byte) = datum_gui_render::single_line_caret_at_sized(
            &snapshot.text,
            snapshot.editor,
            width,
            offset,
            self.component_picker_input_size(matches!(target, Target::LibrarySearch)),
        ) {
            snapshot.editor.position(&snapshot.text, byte, true);
            self.store_editor(target, snapshot, false);
            self.refresh_folder_browser();
        }
        true
    }
    pub(crate) fn finish_dialog_editor_pointer(&mut self) -> bool {
        self.folder_browser.editor_drag.take().is_some()
    }
}
