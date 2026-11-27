//! Native engineering values. Historical free-form parameters retain their wire shape.
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Number;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum PartParameter {
    Legacy(String),
    Defined(DefinedParameter),
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct DefinedParameter {
    #[serde(deserialize_with = "nonempty")]
    pub definition_source: String,
    #[serde(default)]
    pub levels: ParameterLevels,
    #[serde(flatten, deserialize_with = "checked_shape")]
    pub value: ParameterValue,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct ParameterLevels {
    pub min: bool,
    pub nom: bool,
    pub typ: bool,
    pub max: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "shape", rename_all = "snake_case", deny_unknown_fields)]
pub enum ParameterValue {
    Measured {
        value: Number,
        #[serde(deserialize_with = "nonempty")]
        unit: String,
    },
    Ranged {
        lower: Number,
        upper: Number,
        #[serde(deserialize_with = "nonempty")]
        unit: String,
    },
    Enumerated {
        value: String,
    },
    Textual {
        value: String,
    },
}

impl DefinedParameter {
    pub(crate) fn unit(&self) -> Option<&str> {
        match &self.value {
            ParameterValue::Measured { unit, .. } | ParameterValue::Ranged { unit, .. } => {
                Some(unit)
            }
            _ => None,
        }
    }
}

fn nonempty<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let value = String::deserialize(deserializer)?;
    if value.trim().is_empty() {
        return Err(serde::de::Error::custom(
            "expected a nonempty definition or unit",
        ));
    }
    Ok(value)
}

fn checked_shape<'de, D: Deserializer<'de>>(deserializer: D) -> Result<ParameterValue, D::Error> {
    let shape = ParameterValue::deserialize(deserializer)?;
    if let ParameterValue::Ranged { lower, upper, .. } = &shape {
        if crate::library_assets::compare_numbers(lower, upper).is_gt() {
            return Err(serde::de::Error::custom(
                "parameter lower bound exceeds upper bound",
            ));
        }
    }
    Ok(shape)
}

/// Keep an authored engineering number from changing silently when read as JSON.
pub fn check_numeric_precision(
    raw: &[u8],
    parsed: &serde_json::Value,
) -> Result<(), crate::error::EngineError> {
    crate::library_assets::verify_native_snapshot(raw, parsed)
}
