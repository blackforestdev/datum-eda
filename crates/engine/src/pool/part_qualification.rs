//! Authored purchasing eligibility and design-resolvable conditions.
use crate::error::EngineError;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum QualificationState {
    Approved,
    Candidate,
    Disqualified,
    Unqualified,
    Conditional,
    Obsolete,
    Unrecognized,
}

impl QualificationState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Approved => "approved",
            Self::Candidate => "candidate",
            Self::Disqualified => "disqualified",
            Self::Unqualified => "unqualified",
            Self::Conditional => "conditional",
            Self::Obsolete => "obsolete",
            Self::Unrecognized => "unrecognized",
        }
    }
}
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub enum ConditionComparison {
    #[serde(rename = ">=")]
    AtLeast,
    #[serde(rename = "<=")]
    AtMost,
    #[serde(rename = "==")]
    Equal,
    #[serde(rename = "in")]
    In,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum ConditionValue {
    Count(i64),
    Set(Vec<i64>),
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct QualificationCondition {
    pub subject: String,
    pub comparison: ConditionComparison,
    pub value: ConditionValue,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}
impl QualificationCondition {
    pub fn evaluate(&self, copper_layers: Option<i64>) -> Option<bool> {
        if self.subject != "board.copper_layer_count" || self.unit.is_some() {
            return None;
        }
        let count = copper_layers.filter(|n| *n > 0)?;
        Some(match (&self.comparison, &self.value) {
            (ConditionComparison::AtLeast, ConditionValue::Count(n)) => count >= *n,
            (ConditionComparison::AtMost, ConditionValue::Count(n)) => count <= *n,
            (ConditionComparison::Equal, ConditionValue::Count(n)) => count == *n,
            (ConditionComparison::In, ConditionValue::Set(ns)) => ns.contains(&count),
            _ => return None,
        })
    }
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq, Default)]
pub struct PartQualification {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qualification_state: Option<QualificationState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preference_rank: Option<i64>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deprecated_preference: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qualification_condition: Option<QualificationCondition>,
}
impl PartQualification {
    pub const FIELDS: [&str; 4] = [
        "qualification_state",
        "qualification_condition",
        "preference_rank",
        "deprecated_preference",
    ];
    pub fn validate(value: &Value) -> Result<Self, EngineError> {
        let state: Self = serde_json::from_value(value.clone())?;
        if state.preference_rank.is_some_and(|n| n < 1) {
            return Err(EngineError::Validation("First preference rank is 1".into()));
        }
        if state.qualification_condition.is_some()
            != (state.qualification_state == Some(QualificationState::Conditional))
        {
            return Err(EngineError::Validation(
                "A qualification condition belongs to a conditional Part and is required there"
                    .into(),
            ));
        }
        if let Some(c) = &state.qualification_condition {
            if c.subject.trim().is_empty()
                || (c.subject == "board.copper_layer_count" && c.unit.is_some())
                || (c.comparison == ConditionComparison::In)
                    != matches!(&c.value, ConditionValue::Set(_))
            {
                return Err(EngineError::Validation(
                    "Invalid qualification condition subject, unit or operand".into(),
                ));
            }
        }
        Ok(state)
    }
}
