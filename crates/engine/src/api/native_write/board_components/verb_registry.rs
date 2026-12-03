//! Move a board component in board coordinates or its reference in footprint coordinates.
use super::*;
use crate::api::native_write::registry::{NativeWriteContext, NativeWriteVerb, parse_verb_params};
use crate::ir::geometry::Point;

#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum MoveParams {
    Component {
        component: Uuid,
        x_nm: i64,
        y_nm: i64,
        #[serde(default)]
        clockwise_quarter_turns: u8,
    },
    RotateReference {
        component: Uuid,
        reference_element: Uuid,
        reference_transform: ReferenceTransform,
    },
    Reference {
        component: Uuid,
        reference_element: Uuid,
        reference_local_position: Point,
    },
}
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum ReferenceTransform {
    RotateClockwise,
}
pub(crate) const VERBS: &[NativeWriteVerb] = &[NativeWriteVerb {
    id: "datum.pcb.move_component",
    build: build_move,
}];
fn build_move(
    context: &NativeWriteContext<'_>,
    provenance: WriteProvenance,
    params: serde_json::Value,
) -> Result<PreparedWrite, EngineError> {
    match parse_verb_params("datum.pcb.move_component", params)? {
        MoveParams::RotateReference {
            component,
            reference_element,
            reference_transform: ReferenceTransform::RotateClockwise,
        } => crate::pool::instance_delta::edit_reference(
            context.model,
            provenance,
            component,
            reference_element,
            crate::pool::instance_delta::ReferenceEdit::RotateClockwise,
        ),
        MoveParams::Reference {
            component,
            reference_element,
            reference_local_position,
        } => crate::pool::instance_delta::edit_reference(
            context.model,
            provenance,
            component,
            reference_element,
            crate::pool::instance_delta::ReferenceEdit::Position(reference_local_position),
        ),
        MoveParams::Component {
            component,
            x_nm,
            y_nm,
            clockwise_quarter_turns,
        } => super::move_pose::build(
            context.model,
            provenance,
            component,
            Point::new(x_nm, y_nm),
            clockwise_quarter_turns,
        ),
    }
}
