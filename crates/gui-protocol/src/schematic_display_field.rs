//! Per-placement presentation target for the existing Reference and Value text.
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DisplayField {
    Reference,
    Value,
}

impl DisplayField {
    pub fn label(self) -> &'static str {
        match self {
            Self::Reference => "Reference",
            Self::Value => "Value",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectedDisplayField {
    pub basis: crate::AuthoringViewBasis,
    pub tip: Option<Uuid>,
    /// Placed symbol on a schematic, or placed package on a board.
    pub symbol: Uuid,
    pub board_reference_element: Option<Uuid>,
    pub role: DisplayField,
    pub key: String,
    pub position: PointNm,
    pub height_nm: i64,
    pub locked: bool,
}

impl SelectedDisplayField {
    pub fn current(&self, state: &crate::ReviewWorkspaceState) -> bool {
        matches!(&state.selection, crate::SelectionTarget::AuthoredObject(key) if key == &self.key)
            && self
                .current_basis(state)
                .is_some_and(|current| current == self.basis)
            && state
                .supervision
                .journal
                .accepted_transaction_tip
                .as_deref()
                .and_then(|id| id.parse().ok())
                == self.tip
    }

    pub fn current_basis(
        &self,
        state: &crate::ReviewWorkspaceState,
    ) -> Option<crate::AuthoringViewBasis> {
        let pane = self.basis.pane;
        match self.board_reference_element {
            Some(_) => crate::AuthoringViewBasis::capture(state, pane)
                .ok()
                .filter(|basis| basis.content == crate::PaneContent::Board),
            None => crate::AuthoringViewBasis::capture_qualified_schematic(state, pane).ok(),
        }
    }

    pub fn board_reference_rotation(
        &self,
        state: &crate::ReviewWorkspaceState,
    ) -> Option<crate::native_edit_client::NativeEditAction> {
        let (text, component, reference_element) = state.scene.pcb_reference_field(&self.key)?;
        let package = state
            .scene
            .components
            .iter()
            .find(|p| p.source_object_uuid == text.component_uuid)?;
        let layer = text.layer_id.as_deref().unwrap_or(&package.placement_layer);
        (self.current(state)
            && self.basis.pane == state.ui.layout.focused
            && self.role == DisplayField::Reference
            && !self.locked
            && !package.locked
            && state.authoring.board_controls.is_none()
            && component == self.symbol
            && Some(reference_element) == self.board_reference_element
            && crate::selection_scene::acquisition_eligible(
                crate::AuthoredSelectionClass::Footprint,
                [layer],
                &state.ui.filters,
            ))
        .then_some(
            crate::native_edit_client::NativeEditAction::RotateBoardReference {
                component,
                reference_element,
            },
        )
    }

    pub fn board_reference_move(
        &self,
        local_position: PointNm,
    ) -> Option<crate::native_edit_client::NativeEditAction> {
        if self.locked
            || self.basis.content != crate::PaneContent::Board
            || self.role != DisplayField::Reference
        {
            return None;
        }
        Some(
            crate::native_edit_client::NativeEditAction::MoveBoardReference {
                component: self.symbol,
                reference_element: self.board_reference_element?,
                local_position,
            },
        )
    }

    pub fn destination(&self, press: PointNm, cursor: PointNm) -> Option<PointNm> {
        let translate = |start: i64, from: i64, to: i64| {
            i64::try_from(i128::from(start) + i128::from(to) - i128::from(from)).ok()
        };
        Some(PointNm {
            x: translate(self.position.x, press.x, cursor.x)?,
            y: translate(self.position.y, press.y, cursor.y)?,
        })
    }

    pub fn request(
        &self,
        position: Option<PointNm>,
        height_nm: Option<i64>,
        rotate_clockwise: bool,
    ) -> SchematicEditRequest {
        SchematicEditRequest::FieldPresentation {
            symbol: self.symbol,
            instance_path: self
                .basis
                .document
                .as_ref()
                .map(|d| d.instance_path.clone())
                .unwrap_or_default(),
            field: self.role,
            position,
            height_nm,
            rotate_clockwise,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn board_reference_move_binds_placed_owner_and_exact_element() {
        let owner = Uuid::from_u128(39);
        let element = Uuid::from_u128(9);
        let mut field = SelectedDisplayField {
            basis: crate::AuthoringViewBasis {
                pane: crate::PaneId(1),
                content: crate::PaneContent::Board,
                project: Uuid::from_u128(1),
                source: Uuid::from_u128(2),
                document: None,
                revision: "saved".into(),
            },
            symbol: owner,
            board_reference_element: Some(element),
            role: DisplayField::Reference,
            position: PointNm { x: 70, y: 25 },
            tip: None,
            locked: false,
            height_nm: 900_000,
            key: "reference geometry".into(),
        };
        let destination = field
            .destination(PointNm { x: 75, y: 22 }, PointNm { x: 55, y: 70 })
            .unwrap();
        assert_eq!(destination, PointNm { x: 50, y: 73 });
        let action = field.board_reference_move(destination).unwrap();
        assert!(action.is_move());
        assert!(
            matches!(action, crate::native_edit_client::NativeEditAction::MoveBoardReference{component, reference_element, local_position}
            if component == owner && reference_element == element && local_position == destination)
        );
        field.locked = true;
        assert!(field.board_reference_move(destination).is_none());
        field.locked = false;
        field.board_reference_element = None;
        assert!(field.board_reference_move(destination).is_none());
    }

    #[test]
    fn display_field_drag_and_resize_address_one_role_on_its_occurrence() {
        let owner = Uuid::from_u128(39);
        let basis = crate::AuthoringViewBasis {
            project: Uuid::from_u128(1),
            revision: "saved".into(),
            pane: crate::PaneId(1),
            content: crate::PaneContent::Schematic,
            source: Uuid::from_u128(3),
            document: Some(crate::schematic_documents::SchematicDocumentKey {
                project: Uuid::from_u128(1),
                schematic: Uuid::from_u128(2),
                source_sheet: Uuid::from_u128(3),
                instance_path: vec![Uuid::from_u128(4)],
            }),
        };
        for (role, selector) in [
            (DisplayField::Reference, "reference"),
            (DisplayField::Value, "value"),
        ] {
            let field = SelectedDisplayField {
                basis: basis.clone(),
                tip: None,
                symbol: owner,
                board_reference_element: None,
                role,
                key: "projected text".into(),
                position: PointNm { x: -150, y: 175 },
                height_nm: 900_000,
                locked: false,
            };
            let at = field
                .destination(PointNm { x: -145, y: 180 }, PointNm { x: -120, y: 310 })
                .unwrap();
            assert_eq!(at, PointNm { x: -125, y: 305 });
            let (verb, params) = field.request(Some(at), None, false).verb_params();
            assert_eq!(verb, "datum.schematic.set_symbol_field");
            assert_eq!(
                params,
                serde_json::json!({"symbol":owner,"instance_path":[Uuid::from_u128(4)],"field":selector,"position":at})
            );
            assert_eq!(
                field.request(None, Some(1_250_000), false).verb_params().1,
                serde_json::json!({"symbol":owner,"instance_path":[Uuid::from_u128(4)],"field":selector,"height_nm":1_250_000})
            );
            assert!(
                field
                    .destination(PointNm { x: i64::MAX, y: 0 }, PointNm { x: i64::MIN, y: 0 })
                    .is_none()
            );
        }
    }
}
