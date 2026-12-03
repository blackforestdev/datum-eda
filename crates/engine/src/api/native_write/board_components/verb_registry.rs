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
    Reference {
        component: Uuid,
        reference_element: Uuid,
        reference_local_position: Point,
    },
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
        MoveParams::Reference {
            component,
            reference_element,
            reference_local_position,
        } => crate::pool::instance_delta::move_reference(
            context.model,
            provenance,
            component,
            reference_element,
            reference_local_position,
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
