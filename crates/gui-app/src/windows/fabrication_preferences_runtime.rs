//! Keyboard, pointer, and guarded Apply for Project Fabrication settings.
use super::{fabrication::*, *};
use crate::global_preferences_window::DialogInputOutcome as Outcome;
use eda_engine::api::native_write::process::{FabricationSettings, build_set_fabrication_settings};
use winit::event::KeyEvent;
use winit::keyboard::{Key, NamedKey};

impl ProjectPreferencesCoordinator {
    pub(super) fn publish_draft(&self, dialog: &mut GlobalPreferencesDialogState) {
        if let Some(draft) = &self.fabrication {
            dialog.rows.retain(|r| r.section_id != SECTION);
            dialog.rows.extend(draft.rows(&dialog.scope));
        }
    }
    pub(super) fn apply_fabrication(
        &mut self,
        dialog: &mut GlobalPreferencesDialogState,
    ) -> Result<()> {
        let settings = self
            .fabrication
            .as_ref()
            .context("Fabrication settings unavailable")?
            .parsed()?;
        let root = self
            .project_root
            .clone()
            .context("Project is unavailable")?;
        let model = self.preference_model(&root)?;
        if self.expected_revision.as_ref() != Some(&model.model_revision) {
            self.publish_model(&root, &model, dialog)?;
            anyhow::bail!(
                "Project changed. Fabrication settings were reloaded; review them before applying."
            );
        }
        let prepared = build_set_fabrication_settings(
            &model,
            WriteProvenance::new(
                "datum-gui",
                CommitSource::Manual,
                "Edit Project Fabrication settings",
            ),
            settings,
        )?;
        let model = self.apply_preference(&root, model, prepared)?;
        self.publish_model(&root, &model, dialog)?;
        dialog.notice = Some(GlobalPreferencesNoticeUi::Polite(
            "Fabrication settings applied. Project Undo restores the previous values.".into(),
        ));
        Ok(())
    }
}

impl Runtime {
    pub(super) fn end_fabrication_input(&mut self) {
        if let Some(draft) = self.project_preferences.fabrication.as_mut() {
            draft.editing = None;
            draft.filter.clear();
            self.project_preferences
                .publish_draft(&mut self.session.workspace_mut().ui.project_preferences);
        }
    }
    pub(super) fn activate_fabrication(&mut self, key: &str) -> bool {
        let dialog = &mut self.session.workspace_mut().ui.project_preferences;
        if !dialog.rows.iter().any(|r| r.key == key && r.writable) {
            return false;
        }
        dialog.focus = GlobalPreferencesFocus::Control(key.into());
        dialog.explanation_key = None;
        if key == CANCEL {
            return self.choose_fabrication(PROFILE, "saved");
        }
        if key == APPLY {
            let result = self.project_preferences.apply_fabrication(dialog);
            if result.is_ok() && self.project_preferences.working.is_none() {
                self.schedule_workspace_refresh();
            }
            return self.finish_project_preference_mutation(result);
        }
        let Some(draft) = self.project_preferences.fabrication.as_mut() else {
            return false;
        };
        if key == PROFILE {
            draft.editing = None;
            dialog.toggle_choice(key);
        } else {
            draft.begin(key);
            dialog.open_choice_key = (key == FOIL).then(|| key.into());
            dialog.scroll_to_row(key);
        }
        self.project_preferences.publish_draft(dialog);
        self.refresh_dialog_state();
        true
    }
    pub(super) fn choose_fabrication(&mut self, key: &str, value: &str) -> bool {
        let Some(draft) = self.project_preferences.fabrication.as_mut() else {
            return false;
        };
        match key {
            PROFILE => {
                let source = match value {
                    "saved" => draft.saved,
                    "factory" => FabricationSettings::FACTORY,
                    _ => return false,
                };
                let saved = draft.saved;
                let legacy = draft.legacy_foil;
                *draft = Draft::new(source);
                draft.saved = saved;
                draft.legacy_foil = legacy;
            }
            FOIL => {
                if !presets(&draft.filter).iter().any(|(nm, _)| nm == value) {
                    return false;
                }
                let Ok(nm) = value.parse::<i64>() else {
                    return false;
                };
                draft.foil = nm;
            }
            _ => return false,
        }
        self.end_fabrication_input();
        let dialog = &mut self.session.workspace_mut().ui.project_preferences;
        dialog.focus = GlobalPreferencesFocus::Control(key.into());
        dialog.open_choice_key = None;
        dialog.notice = None;
        self.refresh_dialog_state();
        true
    }
    pub(super) fn handle_fabrication_key(&mut self, event: &KeyEvent) -> Option<Outcome> {
        let dialog = &mut self.session.workspace_mut().ui.project_preferences;
        if dialog.focus == GlobalPreferencesFocus::SectionNavigation && dialog.sections.len() > 1 {
            let next = match event.logical_key {
                Key::Named(NamedKey::ArrowDown | NamedKey::ArrowRight | NamedKey::End) => SECTION,
                Key::Named(NamedKey::ArrowUp | NamedKey::ArrowLeft | NamedKey::Home) => "units",
                _ => return None,
            };
            dialog.select_section(next);
            self.refresh_dialog_state();
            return Some(Outcome::Dialog);
        }
        let key = self
            .project_preferences
            .fabrication
            .as_ref()?
            .editing
            .clone()?;
        if dialog.focus != GlobalPreferencesFocus::Control(key.clone()) {
            return None;
        }
        let draft = self.project_preferences.fabrication.as_mut()?;
        if key == FOIL
            && matches!(
                event.logical_key,
                Key::Named(NamedKey::ArrowUp | NamedKey::ArrowDown)
            )
        {
            let choices = presets(&draft.filter);
            let current = draft.highlighted.or_else(|| {
                choices
                    .iter()
                    .position(|(v, _)| *v == draft.foil.to_string())
            });
            let n = choices.len();
            if n > 0 {
                draft.highlighted = Some(match (current, event.logical_key.clone()) {
                    (Some(i), Key::Named(NamedKey::ArrowDown)) => (i + 1).min(n - 1),
                    (Some(i), _) => i.saturating_sub(1),
                    (None, Key::Named(NamedKey::ArrowDown)) => 0,
                    _ => n - 1,
                });
                self.project_preferences.publish_draft(dialog);
                self.refresh_dialog_state();
            }
            return Some(Outcome::Dialog);
        }
        let highlighted = draft.highlighted.take();
        let (editor, text) = draft.field(&key)?;
        let shift = self.modifiers.shift_key();
        match &event.logical_key {
            Key::Named(NamedKey::Escape | NamedKey::Tab) => {
                dialog.open_choice_key = None;
                self.end_fabrication_input();
                self.refresh_dialog_state();
                return if matches!(event.logical_key, Key::Named(NamedKey::Tab)) {
                    None
                } else {
                    Some(Outcome::Dialog)
                };
            }
            Key::Named(NamedKey::Enter) => {
                if key == FOIL {
                    if text.is_empty() && highlighted.is_none() {
                        dialog.open_choice_key = None;
                        self.end_fabrication_input();
                        self.refresh_dialog_state();
                    } else if let Some((value, _)) = presets(text).get(highlighted.unwrap_or(0)) {
                        self.choose_fabrication(FOIL, value);
                    }
                } else {
                    self.end_fabrication_input();
                    self.refresh_dialog_state();
                }
                return Some(Outcome::Dialog);
            }
            Key::Named(NamedKey::Home) => editor.home(text, shift),
            Key::Named(NamedKey::End) => editor.end(text, shift),
            Key::Named(NamedKey::ArrowLeft) => editor.left(text, shift),
            Key::Named(NamedKey::ArrowRight) => editor.right(text, shift),
            Key::Named(NamedKey::Backspace) => {
                editor.backspace(text);
            }
            Key::Named(NamedKey::Delete) => {
                editor.delete(text);
            }
            Key::Character(c) if c.eq_ignore_ascii_case("a") && self.modifiers.control_key() => {
                editor.select_all(text)
            }
            logical => {
                if let Some(s) =
                    crate::global_preferences_window::dialog_text_input(logical, self.modifiers)
                {
                    if text.len() + s.len() <= 80 {
                        let _ = editor.replace(text, s);
                    }
                } else {
                    return Some(Outcome::Consumed);
                }
            }
        }
        self.project_preferences.publish_draft(dialog);
        self.refresh_dialog_state();
        Some(Outcome::Dialog)
    }
}
