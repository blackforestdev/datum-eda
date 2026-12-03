//! The canvas can display the designer's next placement while the worker
//! serializes earlier accepted poses. Each completed gesture is one edit.
use super::*;
use datum_gui_protocol::gui_menu_model::selected_board_footprint;
use eda_engine::substrate::ObjectId;

#[derive(Clone, Copy)]
pub(super) struct Pose {
    owner: ObjectId,
    pane: datum_gui_protocol::PaneId,
    from: PointNm,
    angle: f32,
    destination: PointNm,
    turns: u8,
}

impl Pose {
    fn final_angle(self) -> f32 {
        (self.angle + f32::from(self.turns) * 90.).rem_euclid(360.)
    }
}

impl Runtime {
    pub(crate) fn can_chain_footprint_pose(&self) -> bool {
        self.native_edit.footprint_poses.front().is_some_and(|p| {
            !self.native_edit.blocked
                && !self.check_work.pending()
                && self.workspace().ui.layout.focused == p.pane
                && self.application_focus() == datum_gui_protocol::ApplicationFocus::Editor(p.pane)
                && selected_board_footprint(self.workspace()) == Ok(p.owner)
        })
    }

    pub(super) fn footprint_pose(&self, action: NativeEditAction) -> Option<Pose> {
        let NativeEditAction::Move {
            component,
            x_nm,
            y_nm,
            quarter_turns,
        } = action
        else {
            return None;
        };
        let NativeMovePreview::Footprint(p) = self.native_edit.preview.as_ref()? else {
            return None;
        };
        Some(Pose {
            owner: component,
            pane: self.workspace().ui.layout.focused,
            from: p.component.position,
            angle: p.component.rotation_degrees,
            destination: PointNm { x: x_nm, y: y_nm },
            turns: quarter_turns,
        })
    }

    pub(super) fn enqueue_footprint_pose(&mut self, pose: Pose) -> bool {
        let Some(preview) = self.native_edit.preview.as_ref() else {
            return false;
        };
        match preview.scene_at(pose.destination) {
            Ok(scene) => {
                self.native_edit.footprint_poses.push_back(pose);
                self.cancel_native_move();
                self.set_move_scene(false, scene);
                true
            }
            Err(e) => self.board_authoring_error(e.to_string()),
        }
    }

    pub(super) fn continue_footprint_poses(&mut self, applied: bool) {
        let Some(completed) = self.native_edit.footprint_poses.front().copied() else {
            return;
        };
        let live = self.native_edit.preview.take();
        let result = self.resume_footprint_poses(completed, applied, live);
        if let Err(reason) = result {
            self.native_edit.footprint_poses.clear();
            self.native_edit.preview = None;
            self.cancel_native_selection_gesture();
            self.session.workspace_mut().cancel_authoring_gesture();
            if applied {
                self.board_authoring_error(reason.to_string());
            }
        }
    }

    fn resume_footprint_poses(
        &mut self,
        completed: Pose,
        applied: bool,
        live: Option<NativeMovePreview>,
    ) -> Result<()> {
        let pending_input = live.is_some()
            || self.native_edit.footprint_poses.len() > 1
            || self.selection_move.is_some();
        let admitted = applied && self.can_chain_footprint_pose();
        self.native_edit.footprint_poses.pop_front();
        if !pending_input {
            return Ok(());
        }
        anyhow::ensure!(admitted, "The footprint changed before the next placement");
        let snap = self.workspace().authoring.snap;
        let id = completed.owner.to_string();
        let basis = self
            .capture_native_authoring_view(Some(completed.pane))
            .map_err(anyhow::Error::msg)?;
        let mut preview =
            FootprintMovePreview::begin(&self.workspace().scene, &id, completed.destination, snap)?;
        anyhow::ensure!(
            preview.component.position == completed.destination
                && preview.component.rotation_degrees.rem_euclid(360.) == completed.final_angle(),
            "Footprint placement changed during refresh"
        );
        let gesture = self.workspace().authoring.gesture.clone();
        let cursor = self.native_edit.exact_cursor;
        let exact = self.native_edit.exact_position;
        let position = self
            .native_edit
            .pending_position
            .or(self.native_edit.current_position);
        let tip = self
            .workspace()
            .supervision
            .journal
            .accepted_transaction_tip
            .clone();
        if let Some(next) = self.native_edit.footprint_poses.pop_front() {
            anyhow::ensure!(
                next.owner == completed.owner
                    && next.from == preview.component.position
                    && next.angle.rem_euclid(360.) == completed.final_angle(),
                "Queued footprint placement changed"
            );
            for _ in 0..next.turns {
                preview.rotate_clockwise()?;
            }
            let preview = NativeMovePreview::Footprint(preview);
            let action = preview.action(next.destination)?;
            self.native_edit.preview = Some(preview);
            self.native_edit.preview_tip = tip.clone();
            self.session.workspace_mut().authoring.gesture.view_basis = Some(basis.clone());
            self.queue_native_edit(action);
            anyhow::ensure!(
                self.native_edit.pending(),
                "Could not save the next footprint placement"
            );
            if let Some(last) = self.native_edit.footprint_poses.back().copied()
                && self.native_edit.footprint_poses.len() > 1
            {
                let mut latest = FootprintMovePreview::begin(
                    &self.workspace().scene,
                    &id,
                    next.destination,
                    snap,
                )?;
                for _ in 0..((last.final_angle() - next.final_angle()).rem_euclid(360.) / 90.) as u8
                {
                    latest.rotate_clockwise()?;
                }
                self.set_move_scene(false, latest.scene_at(last.destination)?);
            }
        }
        self.rebind_footprint_press(completed.owner);
        if let Some(NativeMovePreview::Footprint(old)) = live {
            let mut resumed =
                FootprintMovePreview::begin(&self.workspace().scene, &id, old.cursor_anchor, snap)?;
            anyhow::ensure!(
                resumed.component.position == old.component.position
                    && resumed.component.rotation_degrees.rem_euclid(360.)
                        == old.component.rotation_degrees.rem_euclid(360.),
                "Move pickup changed during refresh"
            );
            for _ in 0..old.clockwise_quarter_turns() {
                resumed.rotate_clockwise()?;
            }
            let at = position.unwrap_or(resumed.component.position);
            self.set_move_scene(false, resumed.scene_at(at)?);
            self.native_edit.preview = Some(NativeMovePreview::Footprint(resumed));
            self.native_edit.preview_tip = tip;
            self.native_edit.current_position = Some(at);
            self.native_edit.pending_position = None;
            self.native_edit.exact_position = exact;
            self.native_edit.exact_cursor = cursor;
            self.session.workspace_mut().authoring.gesture = gesture;
            self.session.workspace_mut().authoring.gesture.view_basis = Some(basis);
        }
        Ok(())
    }
}
