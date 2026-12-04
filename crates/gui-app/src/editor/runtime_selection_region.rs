//! Native gesture plumbing over the shared qualification and acquisition owners.
use super::*;
use datum_gui_viewport::{
    selection_acquisition::{AcquisitionEntry, AcquisitionMode},
    selection_gesture::SelectionGesture,
};
#[path = "runtime_selection_region/board_reference.rs"]
mod board_reference;
#[path = "runtime_selection_region/display_field.rs"]
mod display_field;
#[path = "runtime_selection_region/drag.rs"]
mod drag;
pub(super) use drag::SelectionMoveDrag;
impl Runtime {
    pub(super) fn begin_native_selection_press(&mut self) -> bool {
        if !matches!(
            self.workspace().tool,
            WorkspaceTool::Select | WorkspaceTool::Move
        ) || self.native_edit.preview.is_some()
            || self.native_edit.pending()
                && !self.can_chain_footprint_pose()
                && !self.can_chain_reference_edit()
                && !self.schematic_field_write_pending()
            || self.workspace().ui.active_menu.is_some()
            || self.workspace().schematic_authoring.active()
            || self.workspace().schematic_authoring.picker
        {
            return false;
        }
        if !self
            .workspace()
            .backing
            .as_ref()
            .is_some_and(|b| b.request.board_file.is_none())
        {
            return false;
        }
        if self.selection_evaluation.is_some() {
            self.cancel_native_selection_gesture();
            self.selection_release_suppressed = false;
        }
        let Some((x, y)) = self.last_cursor_pos else {
            return false;
        };
        if self
            .presented_hits
            .hit_test(x, y)
            .is_some_and(|target| !matches!(target, HitTarget::AuthoredObject(_)))
        {
            return false;
        }
        let Some(pane) = self.pane_at_screen(x, y) else {
            return false;
        };
        let Some((world, surface)) = self
            .prepared_scene()
            .and_then(|p| p.world_point_at_screen(x, y))
        else {
            return false;
        };
        let identity = match surface {
            SceneSurface::Board => format!(
                "{}@{}",
                self.workspace().scene.scene_id,
                self.workspace().scene.source_revision
            ),
            SceneSurface::Schematic => {
                let Some(scene) = datum_gui_protocol::camera_scene_for_pane(self.workspace(), pane)
                else {
                    return false;
                };
                format!("{}@{}", scene.scene_id, scene.source_revision)
            }
        };
        let Some(gesture) = SelectionGesture::begin(
            pane,
            (x, y),
            world,
            self.modifiers.shift_key(),
            self.modifiers.control_key(),
            self.pan_gesture.space_is_held(),
            identity,
        ) else {
            return false;
        };
        self.set_application_focus(keyboard_focus::focus_after_canvas_click(pane));
        if pane != self.workspace().ui.layout.focused {
            self.swap_pane_focus(|l| l.focused = pane);
        }
        let switch_field_selection = gesture.mode == AcquisitionMode::Replace
            && (surface == SceneSurface::Schematic
                || matches!(self.presented_hits.hit_test(x,y), Some(HitTarget::AuthoredObject(key)) if self.workspace().scene.pcb_reference_field(key).is_some()))
            && self.schematic_field_write_pending();
        if self.native_edit.pending() && !switch_field_selection {
            if gesture.mode == AcquisitionMode::Replace
                && !self.modifiers.alt_key()
                && !self.modifiers.super_key()
                && self.can_chain_reference_edit()
                && let Some(field) = &self.workspace().schematic_authoring.selected_display_field
                && field.basis.pane == pane
                && match surface {
                    SceneSurface::Board => matches!(self.presented_hits.hit_test(x, y),
                        Some(HitTarget::AuthoredObject(key)) if key == &field.key),
                    SceneSurface::Schematic => self.renderer.render_session().schematic_for_pane(pane)
                        .and_then(|scene| scene.hit_test_authored_world_eligible(world, self.workspace(),
                            |target| matches!(target, HitTarget::AuthoredObject(key) if key == &field.key)))
                        .is_some(),
                }
            {
                self.selection_gesture = Some(gesture);
                return true;
            }
            if surface == SceneSurface::Board
                && gesture.mode == AcquisitionMode::Replace
                && !matches!(self.presented_hits.hit_test(x,y), Some(HitTarget::AuthoredObject(key))
                    if self.workspace().scene.pcb_reference_field(key).is_some())
                && let Some(drag) = self.capture_selection_move(world, surface, pane)
            {
                self.selection_move = Some(drag);
                self.selection_gesture = Some(gesture);
                return true;
            }
            return false;
        }
        if gesture.mode != AcquisitionMode::Replace
            && let Err(reason) = self.prepare_native_region_basis(surface, pane)
        {
            self.selection_notice(reason);
            self.selection_release_suppressed = true;
            return true;
        }
        if gesture.mode == AcquisitionMode::Replace
            && !self.modifiers.alt_key()
            && !self.modifiers.super_key()
            && let Some(field) = match surface {
                SceneSurface::Schematic => self.pick_display_field(world, pane),
                SceneSurface::Board => self.pick_board_reference((x, y), pane),
            }
        {
            self.select_display_field(field);
            self.selection_gesture = Some(gesture);
            return true;
        }
        self.drop_display_field_selection();
        self.selection_move = if gesture.mode == AcquisitionMode::Replace {
            self.capture_selection_move(world, surface, pane)
        } else {
            None
        };
        self.selection_gesture = Some(gesture);
        true
    }
    fn prepare_native_region_basis(
        &mut self,
        surface: SceneSurface,
        pane: datum_gui_protocol::PaneId,
    ) -> Result<(), String> {
        match self.ensure_selection_authority() {
            Ok(true) => {}
            Ok(false) => return Err("Native region authority unavailable".into()),
            Err(error) => return Err(error.to_string()),
        }
        let native = self.native_selection.as_ref().unwrap();
        let scene = match surface {
            SceneSurface::Board => &self.workspace().scene,
            SceneSurface::Schematic => {
                datum_gui_protocol::camera_scene_for_pane(self.workspace(), pane)
                    .ok_or("Qualified schematic region authority unavailable")?
            }
        };
        if scene.source_revision != native.model.model_revision.0
            || scene.project_uuid != native.model.project.project_id.to_string()
        {
            return Err("Region source revision does not match resolved authority".into());
        }
        let key = match surface {
            SceneSurface::Board => "board",
            SceneSurface::Schematic => "schematic",
        };
        if native
            .region_bases
            .get(key)
            .is_some_and(|basis| basis.matches(scene))
        {
            return Ok(());
        }
        let key = key.to_owned();
        let basis = std::sync::Arc::new(selection_region_evaluation::RegionBasis::capture(
            &native.model,
            &native.authority,
            scene,
        ));
        self.native_selection
            .as_mut()
            .unwrap()
            .region_bases
            .insert(key, basis);
        Ok(())
    }
    pub(super) fn advance_native_selection(&mut self, screen: (f32, f32)) -> bool {
        let Some(pane) = self.selection_gesture.as_ref().map(|g| g.pane) else {
            return false;
        };
        let Some(world) = self
            .prepared_scene()
            .and_then(|p| p.world_point_for_pane_unclipped(pane, screen.0, screen.1))
        else {
            self.cancel_native_selection_gesture();
            return true;
        };
        let gesture = self.selection_gesture.as_mut().unwrap();
        if !gesture.motion(screen, world) {
            return false;
        }
        let origin = gesture.origin;
        if gesture.mode == AcquisitionMode::Replace {
            if self
                .workspace()
                .schematic_authoring
                .selected_display_field
                .is_some()
            {
                self.preview_field_drag(origin, world);
                return true;
            }
            return self.advance_selection_move(world);
        }
        let feedback = datum_gui_protocol::SelectionRegionFeedback {
            pane,
            path: self.selection_gesture.as_ref().unwrap().boundary(),
            subtractive: self.selection_gesture.as_ref().unwrap().mode == AcquisitionMode::Remove,
            evaluating: None,
            phase: self
                .workspace()
                .ui
                .selection_region
                .as_ref()
                .map(|f| f.phase)
                .unwrap_or(0),
        };
        self.session.workspace_mut().ui.selection_region = Some(feedback);
        self.selection_tick =
            Some(std::time::Instant::now() + std::time::Duration::from_millis(33));
        self.invalidate_frame();
        true
    }
    pub(super) fn cancel_native_selection_gesture(&mut self) -> bool {
        self.clear_field_drag_preview();
        let move_changed = self.cancel_selection_move();
        let gesture_changed = self.selection_gesture.take().is_some();
        let evaluation_changed = self.selection_evaluation.take().is_some();
        let changed = gesture_changed || evaluation_changed || move_changed;
        self.session.workspace_mut().ui.selection_region = None;
        self.selection_tick = None;
        self.refresh_selection_accessibility();
        if changed {
            self.selection_release_suppressed = true;
            self.invalidate_frame();
        }
        changed
    }
    pub(super) fn finish_native_selection_press(&mut self) -> Option<bool> {
        if std::mem::take(&mut self.selection_release_suppressed) {
            return Some(true);
        }
        let gesture = self.selection_gesture.take()?;
        let direct_move = self.selection_move.take();
        self.session.workspace_mut().ui.selection_region = None;
        self.selection_tick = None;
        if let Some(field) = self
            .workspace()
            .schematic_authoring
            .selected_display_field
            .clone()
        {
            if gesture.kind.is_some() {
                self.finish_field_drag(&field, gesture.origin);
            }
            return Some(true);
        }
        if gesture.kind.is_none() && direct_move.is_some() && self.can_chain_footprint_pose() {
            return Some(true);
        }
        gesture.kind?;
        self.invalidate_frame();
        if gesture.mode == AcquisitionMode::Replace {
            self.finish_selection_move(direct_move, &gesture);
            return Some(true);
        }
        let Some(content) = self.workspace().ui.layout.content_for(gesture.pane) else {
            return Some(true);
        };
        let scene = match content {
            datum_gui_protocol::PaneContent::Board => Some(&self.workspace().scene),
            datum_gui_protocol::PaneContent::Schematic => {
                datum_gui_protocol::camera_scene_for_pane(self.workspace(), gesture.pane)
            }
            _ => None,
        };
        if scene.is_none_or(|s| {
            format!("{}@{}", s.scene_id, s.source_revision) != gesture.source_revision
        }) {
            return Some(true);
        }
        match self.ensure_selection_authority() {
            Ok(true) => {}
            Ok(false) => return Some(true),
            Err(e) => {
                self.selection_notice(e.to_string());
                return Some(true);
            }
        }
        let state = self.workspace();
        let native = self.native_selection.as_ref().unwrap();
        let scene = if content == datum_gui_protocol::PaneContent::Schematic {
            datum_gui_protocol::camera_scene_for_pane(state, gesture.pane)
                .expect("qualified gesture pane")
        } else {
            &state.scene
        };
        let cache_key = if content == datum_gui_protocol::PaneContent::Schematic {
            "schematic"
        } else {
            "board"
        };
        let Some(basis) = native
            .region_bases
            .get(cache_key)
            .filter(|basis| basis.matches_source(scene))
            .cloned()
        else {
            self.selection_notice(
                "Region cancelled: source bounds unavailable; previous selection preserved".into(),
            );
            return Some(true);
        };
        let filters = state.ui.filters.clone();
        let revision = native.model.model_revision.0.clone();
        match selection_region_evaluation::RegionEvaluation::begin(
            gesture.pane,
            gesture.mode,
            revision,
            basis,
            filters,
            &gesture.boundary(),
        ) {
            Ok(evaluation) => {
                self.selection_evaluation = Some(evaluation);
                self.session.workspace_mut().ui.selection_region =
                    Some(datum_gui_protocol::SelectionRegionFeedback {
                        pane: gesture.pane,
                        path: gesture.boundary(),
                        subtractive: gesture.mode == AcquisitionMode::Remove,
                        phase: 0,
                        evaluating: Some(0),
                    });
                self.selection_tick = Some(std::time::Instant::now());
                self.advance_native_region_evaluation();
            }
            Err(reason) => self.selection_notice(reason),
        }
        Some(true)
    }
    fn advance_native_region_evaluation(&mut self) -> bool {
        let Some(mut evaluation) = self.selection_evaluation.take() else {
            return false;
        };
        let scene = self
            .workspace()
            .ui
            .layout
            .content_for(evaluation.pane)
            .and_then(|content| match content {
                datum_gui_protocol::PaneContent::Board => Some(&self.workspace().scene),
                datum_gui_protocol::PaneContent::Schematic => {
                    datum_gui_protocol::camera_scene_for_pane(self.workspace(), evaluation.pane)
                }
                _ => None,
            });
        if scene.is_none_or(|scene| !evaluation.basis.matches_source(scene))
            || &self.workspace().ui.filters != evaluation.filters()
        {
            self.session.workspace_mut().ui.selection_region = None;
            self.selection_tick = None;
            self.selection_notice(
                "Region cancelled: source or eligibility changed; previous selection preserved"
                    .into(),
            );
            return true;
        }
        // Resolve the current canonical basis before publication, never mix revisions.
        let outcome = evaluation.advance();
        match outcome {
            Ok(Some(candidates)) => {
                self.session.workspace_mut().ui.selection_region = None;
                self.selection_tick = None;
                match self.ensure_selection_authority() {
                    Ok(true) if self.native_selection.as_ref().unwrap().model.model_revision.0==evaluation.revision=> {
                        self.native_selection.as_mut().unwrap().reset_click_depth();
                        return self.publish_native_acquisition(candidates,evaluation.mode,AcquisitionEntry::Region,None);
                    }
                    Ok(_)=>self.selection_notice("Region cancelled: resolved revision changed; no partial selection published".into()),
                    Err(error)=>self.selection_notice(error.to_string()),
                }
            }
            Ok(None) => {
                if let Some(feedback) = &mut self.session.workspace_mut().ui.selection_region {
                    feedback.evaluating = Some(evaluation.examined());
                }
                self.selection_evaluation = Some(evaluation);
                self.selection_tick =
                    Some(std::time::Instant::now() + std::time::Duration::from_millis(33));
            }
            Err(reason) => {
                self.session.workspace_mut().ui.selection_region = None;
                self.selection_tick = None;
                self.selection_notice(reason);
            }
        }
        self.refresh_selection_accessibility();
        self.invalidate_frame();
        true
    }
    pub(super) fn poll_native_selection_tick(&mut self) -> bool {
        if self
            .selection_tick
            .is_none_or(|due| due > std::time::Instant::now())
        {
            return false;
        }
        if self.selection_evaluation.is_some() {
            return self.advance_native_region_evaluation();
        }
        let Some(gesture) = &self.selection_gesture else {
            self.selection_tick = None;
            return false;
        };
        let Some(pane) = self
            .current_layout()
            .viewport_panes(&self.workspace().ui.layout)
            .panes
            .into_iter()
            .find(|p| p.id == gesture.pane)
        else {
            return self.cancel_native_selection_gesture();
        };
        let Some(screen) = self.last_cursor_pos else {
            return self.cancel_native_selection_gesture();
        };
        let delta = gesture.edge_pan(
            screen,
            [
                pane.rect.scene.x,
                pane.rect.scene.y,
                pane.rect.scene.width,
                pane.rect.scene.height,
            ],
        );
        if delta != (0.0, 0.0) {
            self.pan_selection_pane(gesture.pane, delta);
            self.advance_native_selection(screen);
        }
        let reduced = self.workspace().ui.global_preferences.reduced_motion;
        if let Some(feedback) = &mut self.session.workspace_mut().ui.selection_region
            && !reduced
        {
            feedback.phase = (feedback.phase + 1) % 12;
        }
        self.selection_tick =
            Some(std::time::Instant::now() + std::time::Duration::from_millis(33));
        self.invalidate_frame();
        true
    }
}

#[cfg(test)]
#[path = "runtime_selection_region/tests.rs"]
mod tests;
