//! Direct manipulation of one source-qualified built-in symbol text field.
use super::*;
use datum_gui_protocol::{
    AuthoringViewBasis, PaneId, SelectionTarget,
    schematic_authoring::{DisplayField, SelectedDisplayField},
};

impl Runtime {
    pub(super) fn pick_display_field(
        &mut self,
        point: PointNm,
        pane: PaneId,
    ) -> Option<SelectedDisplayField> {
        let bindings = self
            .display_field_bindings(SceneSurface::Schematic, pane)
            .ok()??;
        let basis = AuthoringViewBasis::capture_qualified_schematic(self.workspace(), pane).ok()?;
        // Focusing the clicked pane invalidates composition. Rebuild its pass
        // so the very first press resolves the displayed occurrence's geometry.
        self.prepared_scene()?;
        let scene = datum_gui_protocol::camera_scene_for_pane(self.workspace(), pane)?;
        let retained = self.renderer.render_session().schematic_for_pane(pane)?;
        let target = retained.hit_test_authored_world_eligible(point, self.workspace(), |hit| {
            let HitTarget::AuthoredObject(key) = hit else {
                return false;
            };
            bindings
                .bindings
                .get(key)
                .is_some_and(|b| b.eligible(&self.workspace().ui.filters))
                && scene
                    .board_texts
                    .iter()
                    .find(|t| &t.object_id == key)
                    .is_some_and(|t| t.schematic_symbol_text_field().is_some())
        })?;
        let HitTarget::AuthoredObject(key) = target else {
            return None;
        };
        let text = scene.board_texts.iter().find(|t| t.object_id == key)?;
        let (symbol, role) = text.schematic_symbol_text_field()?;
        let binding = bindings.bindings.get(&key)?;
        if binding.acquired.class != datum_gui_protocol::AuthoredSelectionClass::Symbol
            || binding.acquired.id != symbol
            || basis.document.as_ref()?.instance_path != binding.acquired.instance_path
        {
            return None;
        }
        let role = match role {
            "reference" => DisplayField::Reference,
            "value" => DisplayField::Value,
            _ => return None,
        };
        let native = self.native_selection.as_ref()?;
        let shard = native.model.objects.get(&symbol)?.source_shard_id;
        let raw = native
            .authority
            .snapshot()
            .source_shard_value(&native.model.model_revision, shard)
            .ok()?;
        if raw.get("uuid")?.as_str()? != basis.source.to_string() {
            return None;
        }
        let member = raw.get("symbols")?.get(symbol.to_string())?;
        let locked = member.get("locked").and_then(serde_json::Value::as_bool) == Some(true);
        Some(SelectedDisplayField {
            locked,
            basis,
            symbol,
            board_reference_element: None,
            role,
            key,
            position: text.position,
            height_nm: text.height_nm,
            tip: self
                .workspace()
                .supervision
                .journal
                .accepted_transaction_tip
                .as_deref()
                .and_then(|t| t.parse().ok()),
        })
    }

    pub(crate) fn refreshed_display_field(
        &self,
        mut field: SelectedDisplayField,
    ) -> Option<SelectedDisplayField> {
        // Bind the same field and occurrence against the refreshed project.
        let state = self.workspace();
        let basis = if field.board_reference_element.is_none() {
            AuthoringViewBasis::resolve_qualified_schematic(state, field.basis.pane).ok()?
        } else {
            field.current_basis(state)?
        };
        if basis.project != field.basis.project
            || basis.source != field.basis.source
            || basis.document != field.basis.document
        {
            return None;
        }
        let Some(scene) = datum_gui_protocol::camera_scene_for_pane(state, basis.pane) else {
            return None;
        };
        let (position, height) = if let Some(element) = field.board_reference_element {
            let Some((text, owner, id)) = scene.pcb_reference_field(&field.key) else {
                return None;
            };
            if owner != field.symbol || element != id {
                return None;
            }
            (text.position, text.height_nm)
        } else {
            let Some(text) = scene.board_texts.iter().find(|t| t.object_id == field.key) else {
                return None;
            };
            if !text
                .schematic_symbol_text_field()
                .is_some_and(|(id, role)| {
                    id == field.symbol && role.eq_ignore_ascii_case(field.role.label())
                })
            {
                return None;
            }
            (text.position, text.height_nm)
        };
        field.basis = basis;
        field.position = position;
        field.height_nm = height;
        field.tip = state
            .supervision
            .journal
            .accepted_transaction_tip
            .as_deref()
            .and_then(|t| t.parse().ok());
        Some(field)
    }

    pub(crate) fn restore_display_field_selection(
        &mut self,
        field: SelectedDisplayField,
        held_preview: Option<PointNm>,
    ) {
        let Some(field) = self.refreshed_display_field(field) else {
            return;
        };
        self.select_display_field(field.clone());
        if self.selection_gesture.is_some() && self.can_chain_reference_edit() {
            if field.board_reference_element.is_none()
                && let Some(at) = held_preview
            {
                self.show_schematic_field_drag(&field, at);
            } else {
                self.session
                    .workspace_mut()
                    .schematic_authoring
                    .display_field_preview = held_preview;
            }
        }
    }

    pub(super) fn select_display_field(&mut self, field: SelectedDisplayField) {
        if let Some(native) = &mut self.native_selection {
            native.reset_click_depth();
        }
        let state = self.session.workspace_mut();
        state.inspector_context.owner =
            datum_gui_protocol::inspector_context::InspectorOwner::Selection;
        state.selection = SelectionTarget::AuthoredObject(field.key.clone());
        state.schematic_authoring.selected_display_field = Some(field);
        self.refresh_selection_accessibility();
        self.invalidate_frame();
    }

    pub(crate) fn drop_display_field_selection(&mut self) {
        let state = self.session.workspace_mut();
        if let Some(field) = state.schematic_authoring.selected_display_field.take()
            && matches!(&state.selection, SelectionTarget::AuthoredObject(k) if k == &field.key)
        {
            state.clear_selection();
            self.refresh_selection_accessibility();
            self.invalidate_frame();
        }
    }

    fn field_position(
        &self,
        field: &SelectedDisplayField,
        press: PointNm,
        world: PointNm,
    ) -> Option<PointNm> {
        if field.locked || !field.current(self.workspace()) {
            return None;
        }
        let snap = self.workspace().authoring.snap;
        field.destination(
            datum_gui_protocol::checked_snap_authoring_point(press, snap).ok()?,
            datum_gui_protocol::checked_snap_authoring_point(world, snap).ok()?,
        )
    }

    pub(super) fn preview_field_drag(&mut self, press: PointNm, world: PointNm) {
        let Some(field) = self
            .workspace()
            .schematic_authoring
            .selected_display_field
            .clone()
        else {
            return;
        };
        let Some(at) = self.field_position(&field, press, world) else {
            self.clear_field_drag_preview();
            return;
        };
        if self.workspace().schematic_authoring.display_field_preview == Some(at) {
            return;
        }
        if field.board_reference_element.is_some() {
            self.session
                .workspace_mut()
                .schematic_authoring
                .display_field_preview = Some(at);
            self.invalidate_frame();
            return;
        }
        self.show_schematic_field_drag(&field, at);
    }

    fn show_schematic_field_drag(&mut self, field: &SelectedDisplayField, at: PointNm) {
        let Some(mut scene) =
            datum_gui_protocol::camera_scene_for_pane(self.workspace(), field.basis.pane).cloned()
        else {
            return;
        };
        if scene.preview_symbol_field(&field.key, Some(at)) {
            let editor = &mut self.session.workspace_mut().schematic_authoring;
            editor.circuit_basis = Some(field.basis.clone());
            editor.display_field_preview = Some(at);
            self.publish_schematic_preview_scene(scene);
        }
    }

    pub(super) fn clear_field_drag_preview(&mut self) {
        if self.native_edit.pending()
            && self.can_chain_reference_edit()
            && let Some(field) = self
                .workspace()
                .schematic_authoring
                .selected_display_field
                .clone()
            && field.board_reference_element.is_none()
            && self
                .workspace()
                .schematic_authoring
                .display_field_preview
                .is_some()
        {
            self.show_schematic_field_drag(&field, field.position);
            self.session
                .workspace_mut()
                .schematic_authoring
                .display_field_preview = None;
            return;
        }
        let e = &mut self.session.workspace_mut().schematic_authoring;
        if e.display_field_preview.take().is_some() {
            if e.selected_display_field
                .as_ref()
                .is_some_and(|field| field.board_reference_element.is_some())
            {
                self.invalidate_frame();
                return;
            }
            e.circuit_basis = None;
            e.circuit_preview = None;
            self.invalidate_scene();
        }
    }

    pub(super) fn finish_field_drag(&mut self, field: &SelectedDisplayField, origin: PointNm) {
        let position = self.last_cursor_pos.and_then(|(x, y)| {
            if self.pane_at_screen(x, y) != Some(field.basis.pane) {
                return None;
            }
            let (world, surface) = self.prepared_scene()?.world_point_at_screen(x, y)?;
            if (surface == SceneSurface::Board) != field.board_reference_element.is_some() {
                return None;
            };
            self.field_position(field, origin, world)
        });
        self.clear_field_drag_preview();
        if let Some(at) = position.filter(|at| *at != field.position) {
            self.submit_display_field(field, Some(at), None, false);
        }
    }

    pub(crate) fn resize_display_field(
        &mut self,
        field: &SelectedDisplayField,
        height: i64,
    ) -> bool {
        if field.board_reference_element.is_none() && height > 0 && height != field.height_nm {
            self.submit_display_field(field, None, Some(height), false);
        }
        true
    }

    pub(crate) fn rotate_schematic_display_field(&mut self) -> bool {
        let Some(field) = self
            .workspace()
            .schematic_authoring
            .selected_display_field
            .clone()
        else {
            return false;
        };
        if field.board_reference_element.is_some()
            || field.basis.pane != self.workspace().ui.layout.focused
        {
            return false;
        }
        self.submit_display_field(&field, None, None, true);
        true
    }

    fn submit_display_field(
        &mut self,
        field: &SelectedDisplayField,
        at: Option<PointNm>,
        height: Option<i64>,
        rotate_clockwise: bool,
    ) {
        if field.locked
            || !field.current(self.workspace())
            || self.native_edit.pending() && !self.can_chain_reference_edit()
            || self
                .workspace()
                .schematic_authoring
                .selected_display_field
                .as_ref()
                != Some(field)
        {
            return;
        }
        if height.is_none() && self.can_chain_reference_edit() && self.native_edit.pending() {
            if let Some(at) = at {
                self.move_selected_field(at);
            } else if rotate_clockwise {
                self.turn_selected_field();
            }
            return;
        }
        let verb = if field.board_reference_element.is_some() {
            "datum.pcb.move_component"
        } else {
            "datum.schematic.set_symbol_field"
        };
        if let Some(reason) = datum_gui_protocol::gui_menu_model::native_edit_unavailable_reason(
            self.workspace(),
            verb,
        ) {
            self.log_console_refusal(ConsoleFeedbackSource::Tool, reason);
            return;
        }
        if height.is_none() {
            if let Some(position) = at {
                self.move_selected_field(position);
            } else if rotate_clockwise {
                self.turn_selected_field();
            }
            return;
        }
        let state = self.session.workspace_mut();
        state.authoring.gesture.view_basis = Some(field.basis.clone());
        state.schematic_authoring.circuit_basis = Some(field.basis.clone());
        state.schematic_authoring.pending_request =
            Some(field.request(at, height, rotate_clockwise));
        self.queue_native_edit(datum_gui_protocol::native_edit_client::NativeEditAction::Schematic);
    }
}
