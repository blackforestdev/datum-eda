//! Named database dependency choices reuse the Library browser and shared forms.
use super::*;

pub(super) fn render(p: &mut Painter<'_>, draft: &LibraryDraft) {
    if p.state.library.database.is_none() {
        return;
    }
    for (index, field) in draft.fields.iter().enumerate() {
        if draft.dependency_kind(index).is_some() {
            p.button(
                &format!("Choose {}…", field.label),
                C::ChooseDependency(index),
            );
        }
    }
    if draft.preview.is_some()
        && let Some(changes) = p
            .state
            .library
            .database
            .as_ref()
            .and_then(|database| database.definition_preview.as_ref())
            .and_then(|preview| preview["changes"].as_array())
    {
        p.line("Previewed library changes");
        for change in changes {
            let kind = change["kind"].as_str().unwrap_or("definition");
            let label = kind_label(kind);
            p.line(&format!(
                "{} {label}: {}",
                change["action"].as_str().unwrap_or("Update"),
                change["name"].as_str().unwrap_or("Unnamed definition")
            ));
        }
    }
    if draft.preview.is_some()
        && let Some(users) = p
            .state
            .library
            .database
            .as_ref()
            .and_then(|database| database.definition_preview.as_ref())
            .and_then(|preview| preview["affected_users"].as_array())
    {
        p.line(&format!("Related definitions checked: {}", users.len()));
        for user in users {
            p.line(&format!(
                "{}: {}",
                kind_label(user["kind"].as_str().unwrap_or("definition")),
                user["name"].as_str().unwrap_or("Unnamed definition")
            ));
        }
        p.line("Existing Project snapshots stay frozen until a separate reviewed adoption.");
    }
}

fn kind_label(kind: &str) -> &str {
    KINDS
        .iter()
        .find(|(key, _)| {
            key.trim_end_matches('s') == kind || (*key == "entities" && kind == "entity")
        })
        .map_or(kind, |(_, label)| *label)
}
