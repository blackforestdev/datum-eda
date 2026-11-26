//! Explicit same-geometry Part/Gate assignment through the shared Proposal lifecycle.
use super::{
    context::{PreparedWrite, WriteProvenance},
    schematic_library::materialized_pool_object,
};
use crate::{
    error::EngineError,
    schematic::PlacedSymbol,
    substrate::{DesignModel, Operation, Proposal},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use uuid::Uuid;
#[path = "schematic_component_assignment.rs"]
mod complete;
#[path = "schematic_assignment_component.rs"]
pub(super) mod component;
pub(super) use component::{delete_bindings, repin_symbols};
#[path = "schematic_assignment_options.rs"]
pub(super) mod options_impl;
pub use options_impl::options;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssignmentChoice {
    pub part: Uuid,
    pub part_name: String,
    pub entity: Uuid,
    pub entity_name: String,
    pub gate: Uuid,
    pub gate_name: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct AssignmentOptions {
    pub sheet: Uuid,
    pub original: PlacedSymbol,
    /// Selected Symbol first, followed by the other members of its shared owner.
    pub members: Vec<PlacedSymbol>,
    pub component_instance: Option<Uuid>,
    pub choices: Vec<AssignmentChoice>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssignmentSummary {
    pub symbol: Uuid,
    pub sheet: Uuid,
    pub instance_path: Vec<Uuid>,
    pub component_instance: Uuid,
    pub reference: String,
    #[serde(default)]
    pub symbols: Vec<Uuid>,
    pub previous_part: Option<Uuid>,
    pub choice: AssignmentChoice,
}
fn invalid(reason: impl Into<String>) -> EngineError {
    EngineError::Validation(reason.into())
}
fn id(value: &Value, field: &str) -> Result<Uuid, EngineError> {
    serde_json::from_value(value[field].clone()).map_err(Into::into)
}
/// Rebind the selected schematic member and its component owner in the same batch.
/// Legacy free symbols are handled by the general schematic writer.
pub fn change_part_binding(
    model: &DesignModel,
    provenance: WriteProvenance,
    sheet: Uuid,
    desired: &PlacedSymbol,
) -> Result<PreparedWrite, EngineError> {
    let options = options(model, desired.uuid, &[])?;
    if options.sheet != sheet {
        return Err(invalid("Symbol belongs to another sheet"));
    }
    if let Some(part) = desired.part {
        let choices: Vec<_> = options.choices.iter().filter(|c| c.part == part).collect();
        let choice = choices
            .iter()
            .copied()
            .find(|c| Some(c.gate) == options.original.gate)
            .or_else(|| match choices.as_slice() {
                [one] => Some(*one),
                _ => None,
            })
            .ok_or_else(|| invalid("Choose one compatible Part and Gate for this Symbol"))?;
        return build(model, provenance, desired.uuid, &[], part, choice.gate);
    }
    if options.members.len() != 1 {
        return Err(invalid(
            "Clear the complete component instead of one shared Gate",
        ));
    }
    let removed = delete_bindings(model, &BTreeSet::from([desired.uuid]), &BTreeSet::new())?;
    let mut source =
        super::schematic_symbol_payload::source_symbol_payload(model, sheet, &options.original)?;
    source["part"] = Value::Null;
    source["entity"] = json!(desired.entity);
    resolve_member_numbers(model, desired, None, &mut source)?;
    let mut operations = vec![Operation::SetSchematicSymbol {
        sheet_id: sheet,
        symbol_id: desired.uuid,
        symbol: source,
    }];
    for (_, (id, old)) in removed {
        operations.push(Operation::DeleteComponentInstance {
            component_instance_id: id,
            component_instance: old,
        });
    }
    Ok(PreparedWrite {
        primary_object_id: Some(desired.uuid),
        batch: super::context::build_batch(model, provenance, operations)?,
    })
}

fn resolve_member_numbers(
    model: &DesignModel,
    member: &PlacedSymbol,
    part: Option<Uuid>,
    raw: &mut Value,
) -> Result<(), EngineError> {
    let resolved = super::schematic_library::materialize_part_symbol_pins(
        model,
        member.lib_id.as_deref(),
        part,
    )?;
    let numbers: std::collections::HashMap<_, _> = resolved
        .into_iter()
        .filter_map(|p| Some((p.library_pin?, p.number)))
        .collect();
    for pin in raw["pins"]
        .as_array_mut()
        .ok_or_else(|| invalid("Placed pins unavailable"))?
    {
        let pin_id = id(pin, "library_pin")?;
        pin["number"] = json!(
            numbers
                .get(&pin_id)
                .ok_or_else(|| invalid("Placed logical pin unavailable"))?
        );
    }
    Ok(())
}

pub(super) fn build(
    model: &DesignModel,
    provenance: WriteProvenance,
    symbol: Uuid,
    path: &[Uuid],
    part: Uuid,
    gate: Uuid,
) -> Result<PreparedWrite, EngineError> {
    build_configured(model, provenance, symbol, path, part, gate, None)
}
pub(super) fn build_configured(
    model: &DesignModel,
    provenance: WriteProvenance,
    symbol: Uuid,
    path: &[Uuid],
    part: Uuid,
    gate: Uuid,
    component: Option<&super::schematic_library::part_placement::CompletePartSelection>,
) -> Result<PreparedWrite, EngineError> {
    build_with_fields(model, provenance, symbol, path, part, gate, component, None)
}
pub(super) fn build_properties(
    model: &DesignModel,
    provenance: WriteProvenance,
    symbol: Uuid,
    path: &[Uuid],
    component: &super::schematic_library::part_placement::CompletePartSelection,
    reference: &str,
    value: &str,
) -> Result<PreparedWrite, EngineError> {
    super::schematic_selection_edit::validate_field_values(Some(reference), Some(value))?;
    if component.value != value {
        return Err(invalid(
            "The component value differs from the confirmed configuration",
        ));
    }
    let snapshot = crate::substrate::ElectricalSelectionSnapshot::capture(model)
        .map_err(|e| invalid(format!("Component source unavailable: {e:?}")))?;
    let source =
        super::schematic_selected_source::SelectedSchematicSource::from_snapshot(&snapshot)?;
    if source
        .source
        .sheets
        .values()
        .flat_map(|sheet| sheet.symbols.values())
        .any(|other| other.uuid != symbol && other.reference == reference)
    {
        return Err(invalid("That reference is already in use"));
    }
    build_with_fields(
        model,
        provenance,
        symbol,
        path,
        component.part.part,
        component.part.gate,
        Some(component),
        Some((reference, value)),
    )
}
fn build_with_fields(
    model: &DesignModel,
    provenance: WriteProvenance,
    symbol: Uuid,
    path: &[Uuid],
    part: Uuid,
    gate: Uuid,
    component: Option<&super::schematic_library::part_placement::CompletePartSelection>,
    fields: Option<(&str, &str)>,
) -> Result<PreparedWrite, EngineError> {
    let options = options(model, symbol, path)?;
    if fields.is_some() && options.members.len() != 1 {
        return Err(invalid(
            "Change a shared multi-gate component through its complete component review",
        ));
    }
    let choice = options
        .choices
        .iter()
        .find(|c| c.part == part && c.gate == gate)
        .ok_or_else(|| invalid("Choose a compatible Part and Gate for this Symbol"))?;
    if let Some(component) = component {
        component.verify(model)?;
        if component.part.part != part
            || component.part.gate != gate
            || options.original.lib_id.as_deref()
                != Some(component.part.symbol.to_string().as_str())
        {
            return Err(invalid(
                "Complete component does not match the selected Part, Gate and Symbol",
            ));
        }
        if options.original.part == Some(part)
            && let Some(owner) = options.component_instance
        {
            // Changing a Gate retains this component's established physical
            // sources. Library-update review is a separate operation.
            component.verify_declared(model, owner)?;
        }
    }
    if options.component_instance.is_some()
        && options.original.part == Some(part)
        && options.original.entity == Some(choice.entity)
        && options.original.gate == Some(gate)
        && fields.is_none_or(|(reference, value)| {
            options.original.reference == reference && options.original.value == value
        })
    {
        return Err(invalid("Part assignment is unchanged"));
    }
    let mut operations = Vec::new();
    for member in &options.members {
        let mut value =
            super::schematic_symbol_payload::source_symbol_payload(model, options.sheet, member)?;
        resolve_member_numbers(model, member, Some(part), &mut value)?;
        value["part"] = json!(part);
        if let Some(component) = component {
            value["value"] = json!(component.value);
        }
        if let Some((reference, field_value)) = fields {
            value["reference"] = json!(reference);
            value["value"] = json!(field_value);
        }
        // Multi-Gate choices retain the complete existing Entity/Gate mapping.
        if options.members.len() == 1 {
            value["entity"] = json!(choice.entity);
            value["gate"] = json!(gate);
        }
        operations.push(Operation::SetSchematicSymbol {
            sheet_id: options.sheet,
            symbol_id: member.uuid,
            symbol: value,
        });
    }
    operations.push(component::operation(model, &options, choice)?);
    let mut prepared = PreparedWrite {
        batch: super::context::build_batch(model, provenance, operations)?,
        primary_object_id: Some(symbol),
    };
    if let Some(component) = component {
        component.guard(&mut prepared);
    }
    Ok(prepared)
}
pub(super) fn is_assignment(proposal: &Proposal) -> bool {
    if super::schematic_annotation::is_annotation(proposal)
        || super::schematic_field_batch::is_field_batch(proposal)
        || super::schematic_project_annotation::is_project_annotation(proposal)
    {
        return false;
    }
    proposal
        .batch
        .operations
        .iter()
        .any(|op| matches!(op, Operation::SetSchematicSymbol { .. }))
        && proposal.batch.operations.iter().any(|op| {
            matches!(
                op,
                Operation::CreateComponentInstance { .. } | Operation::SetComponentInstance { .. }
            )
        })
}
struct RecordedAssignment {
    sheet: Uuid,
    symbol: Uuid,
    component_instance: Uuid,
    members: Vec<(Uuid, Value)>,
    part: Uuid,
    entity: Uuid,
    gate: Uuid,
}
/// Recorded payload validation does not require live source to permit dismissal.
pub(super) fn validate_recorded(proposal: &Proposal) -> Result<(), EngineError> {
    recorded(proposal).map(|_| ())
}
fn recorded(proposal: &Proposal) -> Result<RecordedAssignment, EngineError> {
    let mut set = Vec::new();
    let mut ci = None;
    let mut creates_owner = false;
    for op in &proposal.batch.operations {
        match op {
            Operation::GuardObjectRevision { .. } => {}
            Operation::SetSchematicSymbol {
                sheet_id,
                symbol_id,
                symbol,
            } => set.push((*sheet_id, *symbol_id, symbol)),
            Operation::CreateComponentInstance {
                component_instance_id,
                component_instance,
            }
            | Operation::SetComponentInstance {
                component_instance_id,
                component_instance,
                ..
            } if ci.is_none() => {
                creates_owner = matches!(op, Operation::CreateComponentInstance { .. });
                ci = Some((*component_instance_id, component_instance));
            }
            _ => {
                return Err(invalid(
                    "Assignment proposal contains unrelated or duplicate operations",
                ));
            }
        }
    }
    let &(sheet, symbol, next) = set
        .first()
        .ok_or_else(|| invalid("Assignment Symbol is unavailable"))?;
    let (component_instance, payload) =
        ci.ok_or_else(|| invalid("Assignment component is unavailable"))?;
    let new: PlacedSymbol = serde_json::from_value(next.clone())?;
    let part = new
        .part
        .ok_or_else(|| invalid("Assignment Part is unavailable"))?;
    let entity = new
        .entity
        .ok_or_else(|| invalid("Assignment Entity is unavailable"))?;
    let gate = new
        .gate
        .ok_or_else(|| invalid("Assignment Gate is unavailable"))?;
    let mut ids = BTreeSet::new();
    let mut gates = BTreeSet::new();
    let mut members = Vec::new();
    for (owner, id, next) in &set {
        let member: PlacedSymbol = serde_json::from_value((*next).clone())?;
        if *owner != sheet
            || member.uuid != *id
            || !ids.insert(*id)
            || member.part != Some(part)
            || member.entity != Some(entity)
            || (set.len() > 1 && member.gate.is_none_or(|gate| !gates.insert(gate)))
        {
            return Err(invalid(
                "Assignment must preserve one complete compatible component",
            ));
        }
        members.push((*id, (*next).clone()));
    }
    let refs = payload["placed_symbol_refs"]
        .as_array()
        .ok_or_else(|| invalid("Assignment component members unavailable"))?;
    let recorded_ids = refs
        .iter()
        .map(|r| serde_json::from_value::<Uuid>(r["object_id"].clone()))
        .collect::<Result<BTreeSet<_>, _>>()?;
    if new.uuid != symbol
        || payload["uuid"] != json!(component_instance)
        || payload["part_ref"]["object_id"] != json!(part)
        || refs.len() != ids.len()
        || recorded_ids != ids
        || (creates_owner && set.len() > 1)
        || payload["placed_package_refs"]
            .as_array()
            .is_none_or(|r| !r.is_empty())
    {
        return Err(invalid(
            "Assignment proposal changes unrelated source or binding identity",
        ));
    }
    Ok(RecordedAssignment {
        sheet,
        symbol,
        component_instance,
        members,
        part,
        entity,
        gate,
    })
}
/// Live compatible summaries qualify preview/apply; terminal rejection may omit
/// this optional display detail after the authored source has disappeared.
pub(super) fn summary(
    model: &DesignModel,
    proposal: &Proposal,
    current: bool,
) -> Result<AssignmentSummary, EngineError> {
    let properties = proposal.batch.provenance.reason
        == super::schematic_delete_proposal::component_properties::REASON;
    let RecordedAssignment {
        sheet,
        symbol,
        component_instance,
        members,
        part,
        entity,
        gate,
    } = recorded(proposal)?;

    let snapshot = crate::substrate::ElectricalSelectionSnapshot::capture(model)
        .map_err(|e| invalid(format!("Assignment source unavailable: {e:?}")))?;
    let sources = snapshot
        .authored_sources()
        .map_err(|e| invalid(format!("Assignment occurrence unavailable: {e:?}")))?;
    let paths: Vec<_> = sources
        .iter()
        .filter(|s| s.occurrence.class == "symbols" && s.occurrence.source_id == symbol)
        .map(|s| s.occurrence.instance_path.clone())
        .collect();
    let [path] = paths.as_slice() else {
        return Err(invalid(
            "Assignment requires one matching Symbol occurrence",
        ));
    };
    if current {
        if proposal.prepared_against != model.model_revision
            || proposal.batch.expected_model_revision.as_ref() != Some(&model.model_revision)
        {
            return Err(invalid("Design changed; prepare Part assignment again"));
        }
        if properties {
            let raw = members
                .iter()
                .find(|(id, _)| *id == symbol)
                .map(|(_, raw)| raw)
                .ok_or_else(|| invalid("Component Properties member is unavailable"))?;
            let next: PlacedSymbol = serde_json::from_value(raw.clone())?;
            let source_symbol = next
                .lib_id
                .as_deref()
                .and_then(|s| s.parse().ok())
                .ok_or_else(|| invalid("Component Properties Symbol is unavailable"))?;
            let component =
                super::schematic_library::part_placement::CompletePartSelection::capture(
                    model,
                    part,
                    gate,
                    source_symbol,
                )?;
            let rebuilt = build_properties(
                model,
                WriteProvenance::new(
                    "datum-gui",
                    crate::substrate::CommitSource::Manual,
                    super::schematic_delete_proposal::component_properties::REASON,
                ),
                symbol,
                path,
                &component,
                &next.reference,
                &next.value,
            )?;
            if rebuilt.batch.operations != proposal.batch.operations {
                return Err(invalid(
                    "Component Properties differs from its current source-qualified choice",
                ));
            }
        } else {
            let rebuilt = build(
                model,
                WriteProvenance::new(
                    "datum-gui",
                    crate::substrate::CommitSource::Manual,
                    "Assign schematic Part",
                ),
                symbol,
                path,
                part,
                gate,
            )?;
            if rebuilt.batch.operations != proposal.batch.operations {
                let selected: Uuid = members
                    .iter()
                    .find(|(id, _)| *id == symbol)
                    .and_then(|(_, raw)| raw["lib_id"].as_str())
                    .and_then(|id| id.parse().ok())
                    .ok_or_else(|| invalid("Component Symbol is unavailable"))?;
                let component =
                    super::schematic_library::part_placement::CompletePartSelection::capture(
                        model, part, gate, selected,
                    )?;
                let complete = build_configured(
                    model,
                    WriteProvenance::new(
                        "datum-gui",
                        crate::substrate::CommitSource::Manual,
                        "Assign complete component",
                    ),
                    symbol,
                    path,
                    part,
                    gate,
                    Some(&component),
                )?;
                if complete.batch.operations != proposal.batch.operations {
                    return Err(invalid(
                        "Assignment proposal differs from current compatible component",
                    ));
                }
            }
        }
    }
    let complete_value = complete::recorded_value(model, proposal, part)?;
    let mut selected = None;
    let mut prior_part = None;
    for (id, next) in &members {
        let previous = previous_symbol(model, proposal, sheet, *id, next)?;
        let old: PlacedSymbol = serde_json::from_value(previous.clone())?;
        let mut expected = previous;
        if properties && *id == symbol {
            super::schematic_selection_edit::validate_field_values(
                next["reference"].as_str(),
                next["value"].as_str(),
            )?;
            expected["reference"] = next["reference"].clone();
        }
        expected["part"] = json!(part);
        if expected["value"] != next["value"] {
            let value = complete_value.as_ref().ok_or_else(|| {
                invalid("Legacy Part assignment cannot change unrelated Symbol value")
            })?;
            expected["value"] = json!(value);
        }
        if members.len() == 1 {
            expected["entity"] = json!(entity);
            expected["gate"] = json!(gate);
        } else if old.entity != Some(entity)
            || prior_part
                .replace(old.part)
                .is_some_and(|previous| previous != old.part)
        {
            return Err(invalid(
                "Shared assignment must retain one Entity and original Part",
            ));
        }
        if old.uuid != *id || expected != *next {
            return Err(invalid("Assignment changes unrelated Symbol source"));
        }
        if *id == symbol {
            selected = Some(old);
        }
    }
    let old = selected.ok_or_else(|| invalid("Assignment selected member unavailable"))?;
    let part_value = materialized_pool_object(model, part, "parts")?;
    let entity_value = materialized_pool_object(model, entity, "entities")?;
    Ok(AssignmentSummary {
        symbol,
        sheet,
        instance_path: path.clone(),
        component_instance,
        reference: if properties {
            members
                .iter()
                .find(|(id, _)| *id == symbol)
                .and_then(|(_, next)| next["reference"].as_str())
                .unwrap_or(&old.reference)
                .to_owned()
        } else {
            old.reference
        },
        symbols: members.iter().map(|(id, _)| *id).collect(),
        previous_part: old.part,
        choice: AssignmentChoice {
            part,
            part_name: part_value["mpn"].as_str().unwrap_or("").into(),
            entity,
            entity_name: entity_value["name"].as_str().unwrap_or("").into(),
            gate,
            gate_name: entity_value["gates"][gate.to_string()]["name"]
                .as_str()
                .unwrap_or("")
                .into(),
        },
    })
}
fn previous_symbol(
    model: &DesignModel,
    proposal: &Proposal,
    sheet: Uuid,
    symbol: Uuid,
    next: &Value,
) -> Result<Value, EngineError> {
    let previous = if let Some(transaction) = proposal.applied_transaction_id {
        let tx = model
            .journal
            .iter()
            .find(|tx| tx.transaction_id == transaction)
            .ok_or_else(|| invalid("Assignment transaction is unavailable"))?;
        if !tx.operations.iter().any(|op| {
            matches!(op,
            Operation::SetSchematicSymbol { sheet_id, symbol_id, symbol: payload }
            if *sheet_id == sheet && *symbol_id == symbol && payload == next)
        }) {
            return Err(invalid(
                "Assignment transaction does not match its proposal",
            ));
        }
        tx.inverse_operations
            .iter()
            .find_map(|op| match op {
                Operation::SetSchematicSymbol {
                    sheet_id,
                    symbol_id,
                    symbol: payload,
                } if *sheet_id == sheet && *symbol_id == symbol => Some(payload.clone()),
                _ => None,
            })
            .ok_or_else(|| invalid("Assignment preimage is unavailable"))?
    } else {
        if proposal.prepared_against != model.model_revision {
            return Err(invalid("Assignment source revision is unavailable"));
        }
        let source = super::schematic_symbol_payload::source_sheet_payload(model, sheet, symbol)?;
        source["symbols"][symbol.to_string()].clone()
    };
    Ok(previous)
}
#[cfg(test)]
#[path = "schematic_assignment_tests.rs"]
pub(crate) mod tests;
