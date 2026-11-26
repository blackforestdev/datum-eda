//! Apply a native form edit without re-encoding untouched extension numbers through f64.
use super::{exact_json, invalid};
use crate::error::EngineError;
use serde_json::{Value, value::RawValue};
use std::collections::BTreeMap;

/// All callers supply raw JSON, including the original spelling of numbers. Validate
/// duplicate keys before serde's object map can fold them together.
pub(crate) fn validate_raw_payload(raw: &[u8]) -> Result<(), EngineError> {
    exact_json::parse(raw)?;
    Ok(())
}

pub(crate) fn same_payload(a: &[u8], b: &[u8]) -> Result<bool, EngineError> {
    Ok(exact_json::parse(a)?.value == exact_json::parse(b)?.value)
}

/// Preserve the existing deterministic encoding for ordinary values. For values
/// with precision outside serde_json::Value's range, splice the edited members
/// into their original subtrees. This operation also handles removal of local
/// counters and insertion of the portable schema version at creation.
pub(crate) fn encode_edit(original: &[u8], value: &Value) -> Result<String, EngineError> {
    let before: Value = serde_json::from_slice(original)?;
    let exact = exact_json::parse(original)?;
    if exact.value == exact_json::parse(&serde_json::to_vec(&before)?)?.value {
        return Ok(format!(
            "{}\n",
            crate::ir::serialization::to_json_deterministic(value)?
        ));
    }
    let raw: &RawValue = serde_json::from_slice(original)?;
    let mut out = String::new();
    write_edit(raw, &before, value, &mut out)?;
    out.push('\n');
    Ok(out)
}

fn write_edit(
    raw: &RawValue,
    before: &Value,
    after: &Value,
    out: &mut String,
) -> Result<(), EngineError> {
    if before == after {
        out.push_str(raw.get());
        return Ok(());
    }
    match (before, after) {
        (Value::Object(old), Value::Object(new)) => {
            let members: BTreeMap<String, &RawValue> = serde_json::from_str(raw.get())?;
            out.push('{');
            for (i, (key, value)) in new.iter().enumerate() {
                if i != 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(key)?);
                out.push(':');
                if let Some(previous) = old.get(key) {
                    write_edit(members[key], previous, value, out)?;
                } else {
                    out.push_str(&serde_json::to_string(value)?);
                }
            }
            out.push('}');
        }
        (Value::Array(old), Value::Array(new)) => {
            let items: Vec<&RawValue> = serde_json::from_str(raw.get())?;
            let sources = super::occurrence_match::sources(old, new);
            if sources.iter().any(Option::is_none) {
                let used: std::collections::BTreeSet<_> =
                    sources.iter().flatten().copied().collect();
                for (j, previous) in old.iter().enumerate() {
                    if !used.contains(&j)
                        && !same_payload(items[j].get().as_bytes(), &serde_json::to_vec(previous)?)?
                    {
                        return Err(invalid("ambiguous occurrence in exact array edit"));
                    }
                }
            }
            out.push('[');
            for (i, value) in new.iter().enumerate() {
                if i != 0 {
                    out.push(',');
                }
                if let Some(j) = sources[i] {
                    write_edit(items[j], &old[j], value, out)?;
                } else {
                    out.push_str(&serde_json::to_string(value)?);
                }
            }
            out.push(']');
        }
        _ => out.push_str(&serde_json::to_string(after)?),
    }
    Ok(())
}
