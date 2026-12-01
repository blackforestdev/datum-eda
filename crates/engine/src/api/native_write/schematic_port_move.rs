//! Port geometry shared by the captured Move preview and the journaled writer.
use super::{
    context::{BatchComposer, PreparedWrite, WriteProvenance},
    schematic_selection_edit::{append_moved_wires, require_unlocked},
    schematic_symbol_payload::{member_payload, set_point, source_sheet_payload},
};
use crate::{
    connectivity::SymbolContactBasis,
    error::EngineError,
    ir::geometry::Point,
    schematic::{HierarchicalPort, SchematicWire, Sheet},
    substrate::{DesignModel, Operation},
};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub struct PortMoveBasis {
    pub port: HierarchicalPort,
    contacts: Option<SymbolContactBasis>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PortMoveDestination {
    pub port: HierarchicalPort,
    pub wires: Vec<SchematicWire>,
}

impl PortMoveBasis {
    pub fn capture(sheet: &Sheet, id: Uuid) -> Result<Self, EngineError> {
        let port = sheet
            .ports
            .get(&id)
            .filter(|port| port.uuid == id)
            .ok_or_else(|| EngineError::Validation("Port Move source unavailable".into()))?
            .clone();
        let contacts = SymbolContactBasis::capture_port(sheet, id)?;
        // A free port can still be placed onto a wire. A wired port must
        // preserve its exact physical contacts on each destination.
        let contacts = contacts.has_source_wire_contact().then_some(contacts);
        Ok(Self { port, contacts })
    }

    pub fn destination_edit(&self, position: Point) -> Result<PortMoveDestination, EngineError> {
        let mut port = self.port.clone();
        port.position = position;
        let wires = match &self.contacts {
            Some(contacts) => contacts.moved_port_wires(&port)?,
            None => Vec::new(),
        };
        Ok(PortMoveDestination { port, wires })
    }
}

pub(super) fn set_port(
    model: &DesignModel,
    provenance: WriteProvenance,
    sheet: &Sheet,
    port: &HierarchicalPort,
) -> Result<PreparedWrite, EngineError> {
    let original = sheet
        .ports
        .get(&port.uuid)
        .ok_or_else(|| EngineError::Validation("Selected Port is missing".into()))?;
    let raw = source_sheet_payload(model, sheet.uuid, port.uuid)?;
    let mut payload = member_payload(&raw, "ports", port.uuid, original)?;
    payload["name"] = serde_json::to_value(&port.name)?;
    payload["direction"] = serde_json::to_value(&port.direction)?;
    set_point(&mut payload["position"], port.position);
    let mut operations = vec![Operation::SetSchematicPort {
        sheet_id: sheet.uuid,
        port_id: port.uuid,
        port: payload,
    }];
    if original.position != port.position {
        require_unlocked(&raw["ports"][port.uuid.to_string()])?;
        let destination =
            PortMoveBasis::capture(sheet, port.uuid)?.destination_edit(port.position)?;
        append_moved_wires(&mut operations, &raw, sheet, destination.wires)?;
    }
    BatchComposer::compose(model, provenance)
        .push_ops(operations)
        .primary_object(port.uuid)
        .finish()
}
