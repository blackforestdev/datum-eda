//! Match submitted array rows to the occurrences from which an editor acquired them.
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// Result is indexed by the new array. Reserve identified and unchanged rows
/// before considering an in-place edit. A removed row has no destination.
pub(crate) fn sources(old: &[Value], new: &[Value]) -> Vec<Option<usize>> {
    let mut ids = BTreeMap::new();
    let mut values = BTreeMap::<String, Vec<usize>>::new();
    for (index, row) in old.iter().enumerate() {
        if let Some(id) = row.get("uuid").and_then(Value::as_str) {
            ids.insert(id, index);
        } else {
            values.entry(row.to_string()).or_default().push(index);
        }
    }
    let mut matches = vec![None; new.len()];
    let mut used = BTreeSet::new();
    for (i, row) in new.iter().enumerate() {
        let source = if let Some(id) = row.get("uuid").and_then(Value::as_str) {
            ids.get(id).copied()
        } else {
            values
                .get(&row.to_string())
                .and_then(|indices| match indices.as_slice() {
                    [one] => Some(*one),
                    many if many.contains(&i) => Some(i),
                    _ => None,
                })
        };
        if let Some(j) = source
            && used.insert(j)
        {
            matches[i] = Some(j);
        }
    }
    let remaining: Vec<_> = old
        .iter()
        .enumerate()
        .filter(|(i, row)| !used.contains(i) && row.get("uuid").is_none())
        .map(|(i, _)| i)
        .collect();
    let edits: Vec<_> = new
        .iter()
        .enumerate()
        .filter(|(i, row)| matches[*i].is_none() && row.get("uuid").is_none())
        .map(|(i, _)| i)
        .collect();
    if let ([source], [edit]) = (remaining.as_slice(), edits.as_slice()) {
        matches[*edit] = Some(*source);
    } else if old.len() == new.len()
        && matches
            .iter()
            .enumerate()
            .all(|(i, m)| m.is_none_or(|j| j == i))
        && remaining == edits
    {
        for index in edits {
            matches[index] = Some(index);
        }
    }
    matches
}
