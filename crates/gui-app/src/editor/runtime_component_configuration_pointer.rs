//! Component overlay hit and primary-gesture ownership, shared by all entrypoints.
use super::*;
impl Runtime {
    pub(crate) fn trace_component_editor(&self, label: &str) {
        if let Some(c) = &self.workspace().library.configuration {
            self.trace_click(format!("component editor {label}; focus {:?}; field {:?}; phase {:?}; native_pending {}; value_bytes {}; search_bytes {}; legacy_picker {}; legacy_label {}",
                self.application_focus(), self.workspace().library.focus, c.phase, self.native_edit.pending(), c.value.len(), self.workspace().library.acquisition.as_ref().map_or(0,|a|a.search.len()), self.workspace().schematic_authoring.picker, self.workspace().schematic_authoring.label.is_some()));
        }
    }

    pub(crate) fn component_form_open(&self) -> bool {
        self.component_pointer_owner().is_some()
    }
    pub(crate) fn cancel_component_form(&mut self) {
        use datum_gui_protocol::library_browser::{
            LibraryControl as C, component_resolution::configuration::ConfigurationControl as F,
        };
        if self
            .workspace()
            .library
            .component_review_acquisition()
            .is_some()
        {
            let review = self.workspace().library.revision_workflow.as_ref().unwrap();
            self.activate_library(C::Revision(
                datum_gui_protocol::library_browser::revision_workflow::RevisionControl::Cancel(
                    review.session_id(),
                ),
            ));
            return;
        }
        if self
            .workspace()
            .library
            .configuration
            .as_ref()
            .is_some_and(|c| c.target.is_some() || c.footprint_chooser.is_some())
        {
            self.configuration_library_control(&C::Configure(F::Cancel));
        } else {
            self.activate_library(C::Cancel);
        }
    }
    pub(crate) fn component_form_pointer(&mut self, target: Option<HitTarget>, pressed: bool) {
        if pressed {
            self.component_pointer_press = self
                .component_pointer_owner()
                .zip(target)
                .map(|((session, _), hit)| (session, hit));
        } else if let Some((session, hit)) = self.component_pointer_press.take()
            && self
                .component_pointer_owner()
                .is_some_and(|(owner, _)| owner == session)
            && target.as_ref() == Some(&hit)
            && let HitTarget::Library(control) = hit
        {
            self.activate_library(control);
        }
    }

    pub(super) fn component_pointer_owner(
        &self,
    ) -> Option<(
        eda_engine::substrate::ObjectId,
        Option<datum_gui_protocol::PaneId>,
    )> {
        let library = &self.workspace().library;
        if let Some(a) = library.component_review_acquisition() {
            let pane = a.placement_pane.or_else(|| {
                a.sql
                    .as_ref()?
                    .configuration
                    .as_ref()?
                    .picker
                    .as_ref()?
                    .placement_pane
            });
            return Some((library.revision_workflow.as_ref()?.session_id(), pane));
        }
        if let Some(c) = library
            .configuration
            .as_ref()
            .filter(|c| c.target.is_some() || c.footprint_chooser.is_some())
        {
            return Some((
                c.session,
                c.target
                    .as_ref()
                    .map(|t| t.basis.pane)
                    .or_else(|| c.picker.as_ref().and_then(|p| p.placement_pane)),
            ));
        }
        let a = library
            .acquisition
            .as_ref()
            .filter(|a| a.component_picker)?;
        Some((a.session, a.placement_pane))
    }

    pub(crate) fn component_configuration_hit(&self) -> Option<HitTarget> {
        self.component_pointer_owner()?;
        if self.workspace().ui.active_menu.is_some()
            || self.marking_menu_active()
            || self.terminal_clipboard_menu_active()
        {
            return None;
        }
        let (x, y) = self.last_cursor_pos?;
        let regions = self.presented_hits.regions();
        let (surface, _) = regions.iter().enumerate().rev().find(|(_, region)| {
            region.target == HitTarget::SchematicPicker && region.rect.contains(x, y)
        })?;
        Some(
            regions[surface + 1..]
                .iter()
                .rev()
                .find(|region| {
                    matches!(region.target, HitTarget::Library(_)) && region.rect.contains(x, y)
                })
                .map_or(HitTarget::SchematicPicker, |region| region.target.clone()),
        )
    }
    pub(crate) fn begin_component_configuration_press(&mut self) -> bool {
        if self.pan_gesture.is_active()
            || self.dock_drag_active
            || self.divider_drag.is_some()
            || self.terminal_tab_drag.is_some()
            || self.terminal_split_drag.is_some()
            || self.terminal_text_selection_drag.is_some()
            || self.terminal_mouse_button.is_some()
            || self.selection_gesture.is_some()
            || self.selection_move.is_some()
        {
            return false;
        }
        let Some(hit) = self.component_configuration_hit() else {
            return false;
        };
        let Some((session, pane)) = self.component_pointer_owner() else {
            return false;
        };
        self.trace_click(format!(
            "component pointer press owner={session} target={hit:?}"
        ));
        self.component_pointer_press = Some((session, hit));
        if let Some(pane) = pane.filter(|pane| *pane == self.workspace().ui.layout.focused) {
            self.set_application_focus(datum_gui_protocol::ApplicationFocus::Editor(pane));
        }
        true
    }
    pub(crate) fn finish_component_configuration_press(&mut self) -> bool {
        let Some((session, hit)) = self.component_pointer_press.take() else {
            return false;
        };
        self.trace_click(format!(
            "component pointer release owner={session} pressed={hit:?} current={:?}",
            self.component_configuration_hit()
        ));
        if self
            .component_pointer_owner()
            .is_some_and(|(owner, _)| owner == session)
            && self.component_configuration_hit().as_ref() == Some(&hit)
        {
            self.select_hit_target(&hit);
        }
        true
    }
}
