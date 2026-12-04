//! Occurrence-qualified symbol field edits retaining the raw symbol payload.
use super::{
    context::{BatchComposer, PreparedWrite, WriteProvenance},
    registry::{NativeWriteContext, NativeWriteVerb, parse_verb_params},
    schematic_selection_edit::{SymbolFieldsParams, selected_source, set_symbol_fields},
    schematic_symbol_payload::{set_point, source_symbol_payload},
};
use crate::{error::EngineError, ir::geometry::Point, substrate::Operation};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use uuid::Uuid;

pub(crate) const VERBS: &[NativeWriteVerb] = &[NativeWriteVerb {
    id: "datum.schematic.set_symbol_field",
    build: set_symbol_field,
}];

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Field {
    Reference,
    Value,
    Custom,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Params {
    symbol: Uuid,
    instance_path: Vec<Uuid>,
    field: Field,
    field_id: Option<Uuid>,
    key: Option<String>,
    value: Option<String>,
    visible: Option<bool>,
    position: Option<Point>,
    height_nm: Option<i64>,
    #[serde(default)]
    rotate_clockwise: bool,
    #[serde(default)]
    clear: bool,
}

fn invalid(message: impl Into<String>) -> EngineError {
    EngineError::Validation(message.into())
}

fn set_symbol_field(
    context: &NativeWriteContext<'_>,
    provenance: WriteProvenance,
    params: Value,
) -> Result<PreparedWrite, EngineError> {
    let params: Params = parse_verb_params("datum.schematic.set_symbol_field", params)?;
    if !matches!(params.field, Field::Custom) {
        return set_builtin_field(context, provenance, params);
    }
    if params.height_nm.is_some() || params.rotate_clockwise {
        return Err(invalid(
            "Text height and rotation are only supported for reference and value",
        ));
    }
    let presentation = params.visible.is_some() || params.position.is_some();
    if params.clear {
        if params.field_id.is_none()
            || params.key.is_some()
            || params.value.is_some()
            || presentation
        {
            return Err(invalid("Clear requires field_id and forbids field edits"));
        }
    } else {
        if params.field_id.is_none() && presentation {
            return Err(invalid(
                "New metadata must be hidden and unpositioned; edit an existing field to place it",
            ));
        }
        if params.field_id.is_none() && (params.key.is_none() || params.value.is_none()) {
            return Err(invalid("A new custom field requires key and value"));
        }
        if params.key.is_none() && params.value.is_none() && !presentation {
            return Err(invalid(
                "A custom field edit requires metadata or presentation",
            ));
        }
        if params
            .key
            .as_ref()
            .is_some_and(|key| key.trim().is_empty() || key.chars().any(char::is_control))
        {
            return Err(invalid("Custom field key must be nonempty and single-line"));
        }
        if params
            .value
            .as_ref()
            .is_some_and(|value| value.chars().any(char::is_control))
        {
            return Err(invalid("Custom field value must be single-line"));
        }
    }
    let (source, sheet) =
        selected_source(context, "symbols", params.symbol, &params.instance_path)?;
    let original = &source.sheets[&sheet].symbols[&params.symbol];
    let mut ids = BTreeSet::new();
    if original.fields.iter().any(|field| !ids.insert(field.uuid)) {
        return Err(invalid("Custom field UUID ownership is ambiguous"));
    }

    let mut symbol = source_symbol_payload(context.model, sheet, original)?;
    let before = symbol.clone();
    let fields = symbol
        .get_mut("fields")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| invalid("Selected symbol fields are unavailable"))?;
    if let Some(id) = params.field_id {
        let index = original
            .fields
            .iter()
            .position(|field| field.uuid == id)
            .ok_or_else(|| invalid("Selected custom field no longer exists"))?;
        if params.clear {
            fields.remove(index);
        } else {
            let field = fields[index]
                .as_object_mut()
                .ok_or_else(|| invalid("Selected custom field payload is invalid"))?;
            if let Some(key) = params.key {
                field.insert("key".into(), Value::String(key));
            }
            if let Some(value) = params.value {
                field.insert("value".into(), Value::String(value));
            }
            if let Some(visible) = params.visible {
                field.insert("visible".into(), Value::Bool(visible));
            }
            if let Some(position) = params.position {
                set_point(field.entry("position").or_insert(Value::Null), position);
            }
        }
    } else {
        let mut id = Uuid::new_v4();
        while context.model.objects.contains_key(&id) || ids.contains(&id) {
            id = Uuid::new_v4();
        }
        fields.push(json!({"uuid":id, "key":params.key, "value":params.value,
            "visible":false, "position":null}));
    }
    if symbol == before {
        return Err(invalid("Custom field is unchanged"));
    }
    BatchComposer::compose(context.model, provenance)
        .push_op(Operation::SetSchematicSymbol {
            sheet_id: sheet,
            symbol_id: params.symbol,
            symbol,
        })
        .push_ops(super::schematic_assignment::repin_symbols(
            context.model,
            std::slice::from_ref(original),
        )?)
        .primary_object(params.symbol)
        .finish()
}

fn set_builtin_field(
    context: &NativeWriteContext<'_>,
    provenance: WriteProvenance,
    params: Params,
) -> Result<PreparedWrite, EngineError> {
    if params.field_id.is_some() || params.key.is_some() || params.visible.is_some() {
        return Err(invalid(
            "Reference and value edits forbid custom-field parameters",
        ));
    }
    if params.position.is_some() || params.height_nm.is_some() || params.rotate_clockwise {
        if params.value.is_some() || params.clear {
            return Err(invalid(
                "A text layout edit cannot also change the field content",
            ));
        }
        let key = match params.field {
            Field::Reference => "reference",
            Field::Value => "value",
            Field::Custom => unreachable!("custom fields use their metadata editor"),
        };
        return set_field_appearance(context, provenance, key, params);
    }
    let value = match (params.clear, params.value) {
        (true, None) => String::new(),
        (false, Some(value)) => value,
        (true, Some(_)) => return Err(invalid("Clear forbids value")),
        (false, None) => return Err(invalid("A field edit requires value or clear")),
    };
    let (reference, value) = match params.field {
        Field::Reference => (Some(value), None),
        Field::Value => (None, Some(value)),
        Field::Custom => unreachable!("custom fields use their metadata editor"),
    };
    set_symbol_fields(
        context,
        provenance,
        SymbolFieldsParams {
            symbol: params.symbol,
            instance_path: params.instance_path,
            reference,
            value,
        },
    )
}

/// Patch only the selected presentation attributes on the original raw member.
fn set_field_appearance(
    context: &NativeWriteContext<'_>,
    provenance: WriteProvenance,
    key: &str,
    params: Params,
) -> Result<PreparedWrite, EngineError> {
    if params
        .height_nm
        .is_some_and(|nm| !(1..=i64::from(i32::MAX)).contains(&nm))
    {
        return Err(invalid(
            "Field text height must be between 1 and 2147483647 nm",
        ));
    }
    let (source, sheet) =
        selected_source(context, "symbols", params.symbol, &params.instance_path)?;
    let original = &source.sheets[&sheet].symbols[&params.symbol];
    let mut symbol = source_symbol_payload(context.model, sheet, original)?;
    super::schematic_selection_edit::require_unlocked(&symbol)?;
    let before = symbol.clone();
    let field = &mut symbol["field_presentation"][key];
    if let Some(position) = params.position {
        set_point(&mut field["position"], position);
    }
    if let Some(height) = params.height_nm {
        field["height_nm"] = json!(height);
    }
    if params.rotate_clockwise {
        let angle = field
            .get("rotation_deg")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let next = (angle.rem_euclid(360) + 90) % 360;
        field["rotation_deg"] = json!(next);
    }
    if symbol == before {
        return Err(invalid("Field text layout is unchanged"));
    }
    BatchComposer::compose(context.model, provenance)
        .push_op(Operation::SetSchematicFieldPresentation(
            crate::substrate::SheetFieldLayout {
                sheet_id: sheet,
                symbol_id: params.symbol,
                previous: before.get("field_presentation").cloned(),
                presentation: symbol.get("field_presentation").cloned(),
            },
        ))
        .primary_object(params.symbol)
        .finish()
}

#[cfg(test)]
#[path = "schematic_custom_fields_tests.rs"]
mod tests;
