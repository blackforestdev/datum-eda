//! Named dependency selection uses the shared SQL browser and exact resolver.
use super::*;

impl Runtime {
    pub(super) fn begin_database_dependency(&mut self, index: usize) -> Result<(), String> {
        let browser = &mut self.session.workspace_mut().library;
        let draft = browser
            .draft
            .as_ref()
            .ok_or("Start a library definition first")?;
        let kind = draft
            .dependency_kind(index)
            .ok_or("This field is not a library dependency")?;
        let target = KINDS
            .iter()
            .position(|(k, _)| *k == kind)
            .ok_or("Unknown library dependency")?;
        let database = browser
            .database
            .as_mut()
            .ok_or("Open the library database")?;
        database.current_draft_basis()?;
        database.dependency_field = Some(index);
        database.dependency_draft = browser.draft.take();
        database.offset = 0;
        browser.kind = target;
        browser.replace_search(String::new());
        browser.focus = Some(C::Search);
        self.queue_database_request(DatabaseOperation::Search);
        Ok(())
    }

    pub(super) fn cancel_database_dependency(&mut self) -> bool {
        let browser = &mut self.session.workspace_mut().library;
        let Some(database) = &mut browser.database else {
            return false;
        };
        let Some(draft) = database.dependency_draft.take() else {
            return false;
        };
        browser.kind = KINDS
            .iter()
            .position(|(kind, _)| *kind == draft.kind)
            .unwrap_or(0);
        browser.focus = Some(C::Field(database.dependency_field.take().unwrap_or(0)));
        browser.draft = Some(draft);
        browser.replace_search(String::new());
        browser.refusal = None;
        true
    }
}

pub(super) fn finish_dependency(
    browser: &mut datum_gui_protocol::library_browser::LibraryBrowser,
    selected: &Value,
) -> Result<bool, String> {
    let database = browser.database.as_mut().ok_or("Library database closed")?;
    if database.dependency_draft.is_none() {
        return Ok(false);
    }
    let index = database
        .dependency_field
        .ok_or("Dependency field unavailable")?;
    let value = selected["asset_id"]
        .as_str()
        .ok_or("Selected library identity unavailable")?;
    let Some(mut draft) = database.dependency_draft.take() else {
        return Ok(false);
    };
    database.dependency_field = None;
    if let Err(reason) = draft.refresh_database_choices(browser) {
        draft.refusal = Some(reason.clone());
        browser.kind = KINDS
            .iter()
            .position(|(kind, _)| *kind == draft.kind)
            .unwrap_or(0);
        browser.focus = Some(C::Field(index));
        browser.replace_search(String::new());
        browser.draft = Some(draft);
        return Err(reason);
    }
    draft.focused = index;
    draft.offset = index;
    draft.change(value.into());
    let live = draft.database_dependency_ids();
    let roots = &mut browser.database.as_mut().unwrap().dependency_roots;
    roots.insert(value.into(), selected.clone());
    roots.retain(|id, _| id.parse().is_ok_and(|id| live.contains(&id)));
    browser.kind = KINDS
        .iter()
        .position(|(kind, _)| *kind == draft.kind)
        .ok_or("Unknown library editor")?;
    browser.focus = Some(C::Field(index));
    browser.replace_search(String::new());
    browser.draft = Some(draft);
    Ok(true)
}
