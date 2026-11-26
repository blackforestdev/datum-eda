//! A declared board-separation feature belongs to a panel, independently of its geometry.
use crate::error::EngineError;
use serde_json::Value;

pub(crate) fn validate_authoring(raw: &Value) -> Result<(), EngineError> {
    validate_feature(&raw["declared_feature"])
}
pub(crate) fn validate_feature(feature: &Value) -> Result<(), EngineError> {
    let kind = feature.get("kind").and_then(Value::as_str);
    if feature.get("scope").and_then(Value::as_str) == Some("panel")
        || matches!(kind, Some("break_tab" | "mouse_bite" | "v_score"))
    {
        return Err(EngineError::Validation(format!(
            "Cannot author {} as a library asset: board-separation features require a separate panel scope",
            kind.unwrap_or("panel feature")
        )));
    }
    Ok(())
}
