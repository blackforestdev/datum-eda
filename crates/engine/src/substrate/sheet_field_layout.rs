//! Sheet-owned layout edits leave the electrical placement and its bindings at their existing epochs.
use super::schematic_sheet_maps::{insert_sheet_map_value, sheet_map_value, sheet_uuid};
use super::{EngineError, ObjectId, Operation};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SheetFieldLayout {
    pub sheet_id: ObjectId,
    pub symbol_id: ObjectId,
    pub previous: Option<Value>,
    pub presentation: Option<Value>,
}

impl SheetFieldLayout {
    pub(super) fn apply(
        &self,
        sheet: &mut Value,
        inverse: Option<&mut Vec<Operation>>,
    ) -> Result<bool, EngineError> {
        if sheet_uuid(sheet) != Some(self.sheet_id) {
            return Ok(false);
        }
        let mut symbol = sheet_map_value(sheet, "symbols", self.symbol_id)?.clone();
        set_field_presentation(&mut symbol, &self.previous, &self.presentation)?;
        insert_sheet_map_value(sheet, "symbols", self.symbol_id, symbol)?;
        if let Some(ops) = inverse {
            ops.push(Operation::SetSchematicFieldPresentation(Self {
                sheet_id: self.sheet_id,
                symbol_id: self.symbol_id,
                previous: self.presentation.clone(),
                presentation: self.previous.clone(),
            }));
        }
        Ok(true)
    }
}
/// Compare the exact layout preimage, preserving legacy absence and raw extensions.
pub(super) fn set_field_presentation(
    symbol: &mut serde_json::Value,
    previous: &Option<serde_json::Value>,
    presentation: &Option<serde_json::Value>,
) -> Result<(), EngineError> {
    let object = symbol
        .as_object_mut()
        .ok_or_else(|| EngineError::Validation("invalid placed symbol".into()))?;
    if object.get("field_presentation") != previous.as_ref() {
        return Err(EngineError::Validation(
            "field presentation preimage differs".into(),
        ));
    }
    if let Some(value) = presentation {
        serde_json::from_value::<crate::schematic::SymbolFieldPresentation>(value.clone())?;
        object.insert("field_presentation".into(), value.clone());
    } else {
        object.remove("field_presentation");
    }
    Ok(())
}
