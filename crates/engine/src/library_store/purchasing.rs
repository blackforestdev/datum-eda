//! Evidence for a new or changed purchasing identity on an authored Part.
use super::*;

const FIELDS: [(&str, &str); 3] = [
    ("mpn", "mpn_basis"),
    ("manufacturer", "manufacturer_basis"),
    ("datasheet", "datasheet_basis"),
];

/// A form entry in an explicit purchasing field is a designer assertion. Reading
/// a symbol name, re-saving an old Part, or changing its description supplies no basis.
pub(super) fn record_form_input(
    raw: &mut Value,
    previous: Option<&Value>,
    fields: &serde_json::Map<String, Value>,
) {
    for (field, basis) in FIELDS {
        if let Some(input) = fields.get(field) {
            if previous.is_some_and(|old| old.get(field) == Some(input)) {
                continue;
            } else if input.as_str().is_some_and(|v| !v.trim().is_empty()) {
                raw[basis] = json!({"kind":"authored"});
            } else if let Some(obj) = raw.as_object_mut() {
                obj.remove(basis);
            }
        }
    }
}

/// An unchanged legacy assertion stays readable and unverified. Identity changes
/// require a basis even on that legacy record; no claim comes from string shape.
pub(super) fn validate(before: Option<&Value>, raw: &Value) -> Result<(), EngineError> {
    crate::pool::part_qualification::PartQualification::validate(raw)?;
    for (field, basis) in FIELDS {
        if before
            .is_some_and(|old| old.get(field) == raw.get(field) && old.get(basis) == raw.get(basis))
        {
            continue;
        }
        if raw
            .get(field)
            .and_then(Value::as_str)
            .is_none_or(|v| v.trim().is_empty())
        {
            if raw.get(basis).is_some_and(|v| !v.is_null()) {
                return Err(refusal(&format!("{basis} has no corresponding {field}")));
            }
            continue;
        }
        let provenance = &raw[basis];
        let method = provenance
            .as_str()
            .or_else(|| provenance.get("kind").and_then(Value::as_str));
        match method {
            Some("authored") => {}
            Some("derived") if field == "datasheet" => {}
            Some("corroborated") => {
                let evidence = &provenance["evidence"];
                if evidence["field"].as_str() != Some(field) || evidence["value"] != raw[field] {
                    return Err(refusal(&format!(
                        "corroborated {field} requires evidence for this exact field and value"
                    )));
                }
                for key in ["issuer", "locator"] {
                    if evidence[key].as_str().is_none_or(|v| v.trim().is_empty()) {
                        return Err(refusal(&format!(
                            "corroborated {field} requires independent evidence with {key}"
                        )));
                    }
                }
            }
            _ => {
                return Err(refusal(&format!(
                    "record the {basis} for {field}; a symbol name does not establish purchasing identity"
                )));
            }
        }
    }
    Ok(())
}

/// Evaluate the evidence attached to this exact local purchasing field.
pub(super) fn confirmed_identity(raw: &Value, field: &str) -> Option<String> {
    let value = raw[field].as_str()?.trim();
    if value.is_empty() {
        return None;
    }
    let basis = format!("{field}_basis");
    // Validate this identity in isolation. Unrelated legacy data neither
    // confirms it nor revokes evidence supplied for this exact literal.
    let mut one = json!({});
    one[field] = raw[field].clone();
    one[&basis] = raw[&basis].clone();
    validate(None, &one).ok()?;
    raw[field].as_str().map(str::to_owned)
}
