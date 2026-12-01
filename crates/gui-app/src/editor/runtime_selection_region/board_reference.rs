//! Bind the displayed package text to its placed owner and source element.
use super::*;
use datum_gui_protocol::{
    AuthoredSelectionClass, AuthoringViewBasis, PaneContent, PaneId,
    schematic_authoring::{DisplayField, SelectedDisplayField},
};

impl Runtime {
    pub(super) fn pick_board_reference(
        &mut self,
        screen: (f32, f32),
        pane: PaneId,
    ) -> Option<SelectedDisplayField> {
        // This text is painted in screen space. Its clipped, presented hit
        // rectangle remains the correct pickup area at every camera zoom.
        let HitTarget::AuthoredObject(key) = self.presented_hits.hit_test(screen.0, screen.1)?
        else {
            return None;
        };
        let (text, component, element) = self.workspace().scene.pcb_reference_field(key)?;
        let package = self
            .workspace()
            .scene
            .components
            .iter()
            .find(|package| package.source_object_uuid == text.component_uuid)?;
        let layer = text.layer_id.as_deref().unwrap_or(&package.placement_layer);
        if !datum_gui_protocol::selection_scene::acquisition_eligible(
            AuthoredSelectionClass::Footprint,
            [layer],
            &self.workspace().ui.filters,
        ) {
            return None;
        }
        let basis = AuthoringViewBasis::capture(self.workspace(), pane).ok()?;
        if basis.content != PaneContent::Board {
            return None;
        }
        let package_key = package.object_id.clone();
        let field = SelectedDisplayField {
            basis,
            tip: self
                .workspace()
                .supervision
                .journal
                .accepted_transaction_tip
                .as_deref()
                .and_then(|id| id.parse().ok()),
            symbol: component,
            board_reference_element: Some(element),
            role: DisplayField::Reference,
            key: key.clone(),
            position: text.position,
            height_nm: text.height_nm,
            locked: package.locked,
        };
        let bindings = self
            .native_binding_basis(SceneSurface::Board, Some(pane))
            .ok()??;
        let identity = &bindings.bindings.get(&package_key)?.acquired;
        (identity.class == AuthoredSelectionClass::Footprint
            && identity.id == component
            && identity.instance_path.is_empty())
        .then_some(field)
    }
}
