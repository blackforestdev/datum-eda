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
    pub symbol: Uuid,
    pub role: DisplayField,
    pub key: String,
    pub position: PointNm,
    pub height_nm: i64,
    pub locked: bool,
}

impl SelectedDisplayField {
    pub fn current(&self, state: &crate::ReviewWorkspaceState) -> bool {
        matches!(&state.selection, crate::SelectionTarget::AuthoredObject(key) if key == &self.key)
            && crate::AuthoringViewBasis::capture_qualified_schematic(state, self.basis.pane)
                .is_ok_and(|current| current == self.basis)
            && state
                .supervision
                .journal
                .accepted_transaction_tip
                .as_deref()
                .and_then(|id| id.parse().ok())
                == self.tip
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
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
            let (verb, params) = field.request(Some(at), None).verb_params();
            assert_eq!(verb, "datum.schematic.set_symbol_field");
            assert_eq!(
                params,
                serde_json::json!({"symbol":owner,"instance_path":[Uuid::from_u128(4)],"field":selector,"position":at})
            );
            assert_eq!(
                field.request(None, Some(1_250_000)).verb_params().1,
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
