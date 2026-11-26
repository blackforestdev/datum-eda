//! Purchasing controls for the native Part authoring form.
use super::*;
impl LibraryDraft {
    pub(super) fn purchasing_fields(&mut self, raw: &Value) {
        let choices = |values: &[&str]| {
            values
                .iter()
                .map(|v| (v.to_string(), v.to_string()))
                .collect()
        };
        self.field(
            "qualification_state",
            "Qualification",
            raw.get("qualification_state"),
            choices(&[
                "",
                "approved",
                "candidate",
                "disqualified",
                "unqualified",
                "conditional",
                "obsolete",
                "unrecognized",
            ]),
        );
        self.field(
            "preference_rank",
            "Preference rank (1 is first)",
            raw.get("preference_rank"),
            vec![],
        );
        self.field(
            "deprecated_preference",
            "Deprecated preference",
            Some(&json!(
                raw["deprecated_preference"].as_bool().unwrap_or(false)
            )),
            choices(&["false", "true"]),
        );
        let condition = &raw["qualification_condition"];
        self.field(
            "condition_subject",
            "Condition subject",
            condition.get("subject"),
            vec![],
        );
        self.field(
            "condition_comparison",
            "Condition comparison",
            condition.get("comparison"),
            choices(&["", ">=", "<=", "==", "in"]),
        );
        let value = condition.get("value").map(|v| json!(v.to_string()));
        self.field(
            "condition_value",
            "Condition value (integer or list)",
            value.as_ref(),
            vec![],
        );
        self.field(
            "condition_unit",
            "Condition unit",
            condition.get("unit"),
            vec![],
        );
        self.field(
            "condition_note",
            "Condition note",
            condition.get("note"),
            vec![],
        );
    }
    pub(super) fn purchasing_request(&self, fields: &mut Map<String, Value>) -> Result<(), String> {
        let state = self.value("qualification_state");
        for key in [
            "qualification_state",
            "preference_rank",
            "deprecated_preference",
        ] {
            let text = self.value(key);
            if !self.dirty.contains(key) && !(self.create && !text.is_empty() && text != "false") {
                continue;
            }
            let value = match (key, text) {
                (_, "") => Value::Null,
                ("preference_rank", n) => json!(
                    n.parse::<i64>()
                        .map_err(|_| "Preference rank must be a positive integer")?
                ),
                ("deprecated_preference", v) => json!(
                    v.parse::<bool>()
                        .map_err(|_| "Choose a deprecated preference value")?
                ),
                _ => json!(text),
            };
            fields.insert(key.into(), value);
        }
        let changed = [
            "condition_subject",
            "condition_comparison",
            "condition_value",
            "condition_unit",
            "condition_note",
        ]
        .iter()
        .any(|k| self.dirty.contains(*k));
        if changed
            || self.dirty.contains("qualification_state")
            || (self.create && state == "conditional")
        {
            let condition = if state == "conditional" {
                let value: Value = serde_json::from_str(self.value("condition_value"))
                    .map_err(|_| "Enter an integer or a JSON list of integers")?;
                let mut p = self
                    .part
                    .original
                    .as_ref()
                    .and_then(|v| v["qualification_condition"].as_object())
                    .cloned()
                    .unwrap_or_default();
                p.insert("subject".into(), json!(self.value("condition_subject")));
                p.insert(
                    "comparison".into(),
                    json!(self.value("condition_comparison")),
                );
                p.insert("value".into(), value);
                for (key, field) in [("unit", "condition_unit"), ("note", "condition_note")] {
                    let value = self.value(field);
                    if value.is_empty() {
                        p.remove(key);
                    } else {
                        p.insert(key.into(), json!(value));
                    }
                }
                Value::Object(p)
            } else {
                Value::Null
            };
            fields.insert("qualification_condition".into(), condition);
        }
        let mut merged = self.part.original.clone().unwrap_or_else(|| json!({}));
        for (k, v) in fields.iter() {
            merged[k] = v.clone();
        }
        eda_engine::pool::part_qualification::PartQualification::validate(&merged)
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}
