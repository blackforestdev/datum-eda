//! Pointer-only input cannot carry source, camera, pane or chrome replacement.
#[path = "frame_target.rs"]
mod frame_target;
pub use super::session_sources::{SourceEpoch, SourceRevision};
use super::*;
use crate::SceneSurface;
use datum_gui_protocol::{CrosshairStyle, HoverTarget, PaneContent, ScreenPointPx};
pub use frame_target::FrameTarget;
#[cfg(feature = "visual")]
pub use frame_target::NativeReadback;

/// Capability for one shared prepared projection, not a caller-supplied revision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PreparationGeneration {
    owner: u64,
    generation: u64,
}

pub struct PointerUpdate<'a> {
    pub generation: Option<PreparationGeneration>,
    pub cursor: Option<ScreenPointPx>,
    pub hover: Option<&'a HoverTarget>,
    pub style: CrosshairStyle,
}

impl RenderSession {
    pub fn pointer_generation(&self) -> Option<PreparationGeneration> {
        (self.prepared.is_some()
            && self
                .preparation
                .is_some_and(|p| p.profile == PreparedProfile::Workspace))
        .then_some(PreparationGeneration {
            owner: self.revisions.owner(),
            generation: self.preparation_generation,
        })
    }

    /// Reject stale/foreign input before changing damage or any projection.
    /// Accepted pointer updates never retire or weaken pending composition work.
    pub fn update_pointer(&mut self, input: PointerUpdate<'_>) -> bool {
        let Some(generation) = input.generation else {
            // Input arrived before preparation or while its snapshot was moved
            // into an attempt. Rebuild from current model input; old completion
            // must not restore a projection that predates this pointer update.
            if self.board.as_ref().is_some_and(|board| {
                self.preparation
                    .is_none_or(|p| !p.hover.permits_pointer(input.hover, board))
            }) {
                self.clear_content();
            } else {
                self.composition_changed();
            }
            return false;
        };
        if self.pointer_generation() != Some(generation) || self.board.is_none() {
            return false;
        }
        if !self
            .preparation
            .expect("validated profile")
            .hover
            .permits_pointer(input.hover, self.board.as_ref().expect("validated board"))
        {
            // Legacy pad material/dimming and hovered net labels belong to the
            // retained/full projection. Invalidate them and their history together;
            // a ring-only update cannot represent this transition correctly.
            self.clear_content();
            return false;
        }
        let prepared = self.prepared.as_ref().expect("validated preparation");
        let menu_hover = prepared.menu_hover;
        let hover_pass = input.cursor.and_then(|cursor| {
            prepared
                .surface_passes
                .iter()
                .find(|pass| pass.scene_viewport.contains(cursor.x, cursor.y))
        });
        let hover_pane = hover_pass.map(|pass| pass.pane_id);
        let bounds = |surface, source: Option<&RetainedScene>| {
            if let Some((board, schematic)) = menu_hover {
                return match surface {
                    PaneContent::Board => board,
                    PaneContent::Schematic => schematic,
                    _ => None,
                };
            }
            let hover = input.hover.filter(|hover| hover.surface == surface)?;
            let scene_surface = match surface {
                PaneContent::Board => SceneSurface::Board,
                PaneContent::Schematic => SceneSurface::Schematic,
                _ => return None,
            };
            if prepared
                .selection_hover
                .suppresses(scene_surface, &hover.object_id, hover_pane)
            {
                return None;
            }
            crate::interaction_overlay::board_hover_bounds(source?, &hover.object_id)
        };
        let board_hover = bounds(PaneContent::Board, self.board.as_ref());
        let schematic_source = match hover_pass {
            Some(pass) if pass.surface == SceneSurface::Schematic => {
                prepared.schematic_for_pass(pass, self.schematic.as_ref())
            }
            _ => self.schematic.as_ref(),
        };
        let schematic_hover = bounds(PaneContent::Schematic, schematic_source);
        self.prepared
            .as_mut()
            .expect("validated preparation")
            .refresh_pointer(
                input.cursor,
                input.style,
                board_hover,
                input
                    .hover
                    .filter(|hover| menu_hover.is_none() && hover.surface == PaneContent::Board)
                    .map(|hover| hover.object_id.as_str()),
                schematic_hover,
            );
        self.prepared_revision = self.revisions.update(Change::Interaction);
        true
    }
}

#[cfg(test)]
#[path = "session_pointer_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "selection_menu_hover_tests.rs"]
mod menu_hover_tests;
