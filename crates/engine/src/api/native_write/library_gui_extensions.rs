//! Retain fields the physical editor does not understand when it edits geometry.
use super::*;

/// Walk the acquired JSON beside the representation of its known type. Unknown
/// siblings belong to the acquired occurrence; replacing its variant cannot
/// silently move them to an unrelated geometry.
pub(super) fn preserve(
    raw: &Value,
    known: &Value,
    next: Option<&mut Value>,
) -> Result<(), EngineError> {
    if raw == known {
        return Ok(());
    }
    match (raw, known) {
        (Value::Object(old), Value::Object(typed)) => {
            let mut target = next.and_then(Value::as_object_mut);
            if typed
                .get("kind")
                .is_some_and(|kind| target.as_ref().is_some_and(|t| t.get("kind") != Some(kind)))
            {
                target = None;
            }
            for (k, v) in old {
                if let Some(recognized) = typed.get(k) {
                    preserve(
                        v,
                        recognized,
                        target.as_deref_mut().and_then(|t| t.get_mut(k)),
                    )?;
                } else if let Some(t) = target.as_deref_mut() {
                    t.entry(k.clone()).or_insert_with(|| v.clone());
                } else {
                    return Err(refusal(
                        "Changing copper shape would discard raw geometry extension fields",
                    ));
                }
            }
        }
        (Value::Array(old), Value::Array(typed)) => {
            let mut target = next.and_then(Value::as_array_mut);
            let sources = crate::library_assets::occurrence_match::sources(
                typed,
                target.as_deref().map(Vec::as_slice).unwrap_or_default(),
            );
            let mut destinations = vec![None; typed.len()];
            for (j, i) in sources.into_iter().enumerate() {
                if let Some(i) = i {
                    destinations[i] = Some(j);
                }
            }
            for (i, (v, recognized)) in old.iter().zip(typed).enumerate() {
                if v == recognized {
                    continue;
                }
                let pos = destinations[i];
                preserve(
                    v,
                    recognized,
                    pos.and_then(|j| target.as_deref_mut()?.get_mut(j)),
                )?;
            }
        }
        _ => {}
    }
    Ok(())
}
