//! SQL library requests share the native service owner, worker guard and wake route.
use super::*;
use datum_gui_protocol::library_browser::{KINDS, LibraryControl as C, database::LibraryDatabase};
use serde_json::{Value, json};
#[path = "library_database_dependencies.rs"]
mod dependencies;

#[derive(Clone)]
pub(super) enum DatabaseOperation {
    Open,
    Search,
    Select(Value),
    Preview,
    Commit,
    History(eda_engine::substrate::ObjectId),
    Undo(eda_engine::substrate::ObjectId),
    Redo(eda_engine::substrate::ObjectId),
}

pub(super) struct DatabaseReply {
    request_id: eda_engine::substrate::ObjectId,
    path: String,
    project_id: String,
    project_revision: String,
    query: String,
    kind: usize,
    operation: DatabaseOperation,
    result: Result<Value, String>,
}

impl Runtime {
    pub(crate) fn open_default_library_database(&mut self) {
        let browser = &mut self.session.workspace_mut().library;
        if browser.database_default_checked || browser.database.is_some() || browser.draft.is_some()
        {
            return;
        }
        browser.database_default_checked = true;
        let mut database = LibraryDatabase::new(Vec::new());
        if !std::path::Path::new(&database.path).exists() {
            return;
        }
        database.project_entries = std::mem::take(&mut browser.entries);
        browser.database = Some(database);
        browser.replace_search(String::new());
        browser.result_offset = 0;
        self.queue_database_request(DatabaseOperation::Open);
    }

    pub(crate) fn database_library_control(&mut self, control: &C) -> bool {
        if let C::ChooseDependency(index) = control {
            if let Err(reason) = self.begin_database_dependency(*index) {
                self.session.workspace_mut().library.refusal = Some(reason);
            }
            return true;
        }
        if *control == C::Cancel && self.cancel_database_dependency() {
            return true;
        }
        if self
            .workspace()
            .library
            .database
            .as_ref()
            .is_some_and(|d| d.dependency_draft.is_some())
            && matches!(
                control,
                C::Database
                    | C::DatabasePath
                    | C::DatabaseOpen
                    | C::ProjectPool
                    | C::Kind(_)
                    | C::New
                    | C::Edit
                    | C::DatabaseHistory
                    | C::DatabaseHistoryPage(_)
            )
        {
            self.session.workspace_mut().library.refusal =
                Some("Choose a dependency or cancel to return to the draft".into());
            return true;
        }
        if self.workspace().library.database.is_some()
            && self.workspace().library.draft.is_some()
            && matches!(
                control,
                C::Database
                    | C::DatabasePath
                    | C::DatabaseOpen
                    | C::ProjectPool
                    | C::ResultsPage(_)
                    | C::DatabaseHistory
                    | C::DatabaseHistoryPage(_)
                    | C::Kind(_)
            )
        {
            self.session.workspace_mut().library.refusal =
                Some("Finish or cancel the library draft before changing its source".into());
            return true;
        }
        if *control == C::Database {
            let browser = &mut self.session.workspace_mut().library;
            if browser.draft.is_some() || browser.acquisition.is_some() {
                return true;
            }
            if browser.database.is_none() {
                browser.database = Some(LibraryDatabase::new(std::mem::take(&mut browser.entries)));
                browser.replace_search(String::new());
                browser.refusal = None;
            }
            browser.focus = Some(C::DatabasePath);
            return true;
        }
        if *control == C::ProjectPool {
            let browser = &mut self.session.workspace_mut().library;
            if browser.draft.is_none() {
                if let Some(database) = browser.database.take() {
                    browser.entries = database.project_entries;
                }
                browser.replace_search(String::new());
                browser.result_offset = 0;
                browser.refusal = None;
            }
            return true;
        }
        let Some(database) = &self.workspace().library.database else {
            return false;
        };
        let operation = match control {
            C::New
                if matches!(
                    KINDS[self.workspace().library.kind].0,
                    "symbols" | "footprints"
                ) =>
            {
                let browser = &mut self.session.workspace_mut().library;
                let kind = KINDS[browser.kind].0;
                let database = browser.database.as_mut().unwrap();
                if database.store_id.is_none() {
                    browser.refusal = Some("Open the library before creating a definition".into());
                    return true;
                }
                database.creation_kind = Some(kind.into());
                database.offset = 0;
                browser.kind = if kind == "symbols" { 0 } else { 4 };
                browser.replace_search(String::new());
                self.queue_database_request(DatabaseOperation::Search);
                return true;
            }
            C::DatabasePath => return true,
            C::DatabaseOpen => Some(DatabaseOperation::Open),
            C::DatabaseHistory | C::DatabaseHistoryPage(_) => {
                let id = self
                    .workspace()
                    .library
                    .selected(&self.workspace().selection)
                    .map(|e| e.id);
                if let Some(id) = id {
                    let database = self
                        .session
                        .workspace_mut()
                        .library
                        .database
                        .as_mut()
                        .unwrap();
                    database.history_offset = match control {
                        C::DatabaseHistoryPage(true) => database.history_offset.saturating_add(16),
                        C::DatabaseHistoryPage(false) => database.history_offset.saturating_sub(16),
                        _ => 0,
                    };
                    self.queue_database_request(DatabaseOperation::History(id));
                }
                return true;
            }
            C::Result(index) if self.workspace().library.draft.is_none() => {
                let reference = self
                    .workspace()
                    .library
                    .entries
                    .get(*index)
                    .and_then(|entry| database.references.get(&entry.id))
                    .cloned();
                reference.map(DatabaseOperation::Select)
            }
            C::Kind(_) => None,
            C::ResultsPage(next) => {
                let browser = &self.workspace().library;
                let count = browser.results().len();
                if *next && browser.result_offset + 3 < count {
                    self.session.workspace_mut().library.result_offset += 3;
                    return true;
                }
                if !*next && browser.result_offset > 0 {
                    let offset = browser.result_offset.saturating_sub(3);
                    self.session.workspace_mut().library.result_offset = offset;
                    return true;
                }
                let offset = if *next {
                    database.next_offset
                } else {
                    (database.offset > 0).then_some(database.offset.saturating_sub(32))
                };
                if let Some(offset) = offset {
                    self.session
                        .workspace_mut()
                        .library
                        .database
                        .as_mut()
                        .unwrap()
                        .offset = offset;
                    self.session
                        .workspace_mut()
                        .library
                        .database
                        .as_mut()
                        .unwrap()
                        .page_to_end = !*next;
                    self.queue_database_request(DatabaseOperation::Search);
                }
                return true;
            }
            C::Preview => Some(DatabaseOperation::Preview),
            C::Commit => Some(DatabaseOperation::Commit),
            _ => return false,
        };
        if let Some(operation) = operation {
            self.queue_database_request(operation);
            return true;
        }
        false
    }

    pub(crate) fn refresh_database_search(&mut self) {
        if self.native_edit.pending() {
            return;
        }
        if self
            .workspace()
            .library
            .database
            .as_ref()
            .is_some_and(|d| d.store_id.is_some())
        {
            self.session
                .workspace_mut()
                .library
                .database
                .as_mut()
                .unwrap()
                .offset = 0;
            self.queue_database_request(DatabaseOperation::Search);
        }
    }

    pub(crate) fn database_search_accepts_text(&self) -> bool {
        let b = &self.workspace().library;
        b.focus == Some(C::Search) && b.database.as_ref().is_some_and(|d| d.searching)
    }

    pub(crate) fn queue_database_history(&mut self, redo: bool) -> bool {
        if self.workspace().ui.layout.focused_content() != PaneContent::Library {
            return false;
        }
        let browser = &self.workspace().library;
        if browser.revision_workflow.is_some()
            || browser.acquisition.is_some()
            || browser.configuration.is_some()
            || browser.resolution.is_some()
            || browser.sql_acquisition_after_review.is_some()
        {
            return false;
        }
        let Some(database) = &self.workspace().library.database else {
            return false;
        };
        let transaction = if redo {
            database.redo_transaction_id
        } else {
            database.transaction_id
        };
        if self.workspace().library.draft.is_some() || database.dependency_draft.is_some() {
            self.session.workspace_mut().library.refusal =
                Some("Finish or cancel the library draft before using history".into());
        } else if let Some(id) = transaction {
            self.queue_database_request(if redo {
                DatabaseOperation::Redo(id)
            } else {
                DatabaseOperation::Undo(id)
            });
        } else {
            self.session.workspace_mut().library.refusal =
                Some("No library transaction is available in this session".into());
        }
        self.invalidate_frame();
        true
    }

    fn queue_database_request(&mut self, operation: DatabaseOperation) {
        let result = self.start_database_request(operation);
        if let Err(reason) = result {
            self.session.workspace_mut().library.refusal = Some(reason);
        }
        self.invalidate_frame();
    }

    fn start_database_request(&mut self, operation: DatabaseOperation) -> Result<(), String> {
        if self.native_edit.pending() || self.native_edit.blocked {
            return Err("Wait for the current edit to finish".into());
        }
        let state = self.workspace();
        let browser = &state.library;
        let database = browser.database.as_ref().ok_or("Open a library database")?;
        let request_id = eda_engine::substrate::ObjectId::new_v4();
        let request = match &operation {
            DatabaseOperation::Open => json!({"action":"describe"}),
            DatabaseOperation::Search => json!({"action":"search","store_id":database.store_id,
                "query":browser.search,"kind":sql_kind(KINDS[browser.kind].0),
                "offset":database.offset,"limit":32,"expected_generation":database.generation}),
            DatabaseOperation::Select(reference) => {
                let mut roots = vec![reference.clone()];
                if database.dependency_draft.is_some() {
                    if let Some(base) = database.current_draft_basis()?.base.as_ref() {
                        roots.push(base.clone());
                    }
                    let live = database
                        .dependency_draft
                        .as_ref()
                        .unwrap()
                        .database_dependency_ids();
                    roots.extend(
                        database
                            .dependency_roots
                            .iter()
                            .filter(|(id, _)| id.parse().is_ok_and(|id| live.contains(&id)))
                            .map(|(_, reference)| reference.clone()),
                    );
                    roots.sort_by_key(Value::to_string);
                    roots.dedup();
                }
                json!({"action":"resolve","store_id":database.store_id,
                "expected_generation":database.generation,"roots":roots})
            }
            DatabaseOperation::Preview => {
                let draft = browser.draft.as_ref().ok_or("Start a library edit")?;
                let basis = database.current_draft_basis()?;
                json!({"action":"preview_definition","store_id":database.store_id,
                    "expected_generation":basis.generation,"base":basis.base,
                    "definition":draft.request()?})
            }
            DatabaseOperation::Commit => {
                let draft = browser.draft.as_ref().ok_or("Start a library edit")?;
                let basis = database.current_draft_basis()?;
                if draft.preview.is_none() {
                    return Err("Preview the current fields before saving".into());
                }
                let preview_digest = database
                    .definition_preview
                    .as_ref()
                    .and_then(|preview| preview["preview_digest"].as_str())
                    .ok_or("Preview the complete definition change before saving")?;
                let purpose = format!(
                    "{} {}: {}",
                    if draft.create { "Create" } else { "Edit" },
                    draft.kind,
                    draft.dirty.iter().copied().collect::<Vec<_>>().join(", ")
                );
                json!({"action":"commit_definition",
                    "request_id":request_id,"store_id":basis.store_id,"expected_generation":basis.generation,
                    "base":basis.base,"definition":draft.request()?,"expected_preview_digest":preview_digest,
                    "actor":"datum-gui","purpose":purpose})
            }
            DatabaseOperation::History(id) => {
                json!({"action":"history","store_id":database.store_id,
                "asset_id":id,"offset":database.history_offset,"limit":16,"expected_generation":database.generation})
            }
            DatabaseOperation::Undo(id) | DatabaseOperation::Redo(id) => json!({
                "action":if matches!(operation, DatabaseOperation::Redo(_)) {"redo"} else {"undo"},
                "request_id":request_id,"store_id":database.store_id,"expected_generation":database.generation,
                "transaction_id":id}),
        };
        let path = database.path.clone();
        if !std::path::Path::new(&path).is_absolute() {
            return Err("Choose an absolute library database path".into());
        }
        let project_id = state.scene.project_uuid.clone();
        let project_revision = state.scene.source_revision.clone();
        let query = browser.search.clone();
        let kind = browser.kind;
        let searching = matches!(operation, DatabaseOperation::Search);
        let client = self.native_edit.client.clone();
        let wake = self.native_edit.wake.clone();
        let (sender, receiver) = mpsc::channel();
        std::thread::Builder::new()
            .name("datum-library-store".into())
            .spawn(move || {
                let result = (|| -> Result<Value> {
                    let mut owner = client
                        .lock()
                        .map_err(|_| anyhow::anyhow!("Native library service unavailable"))?;
                    if owner.is_none() {
                        *owner = Some(NativeProjectClient::spawn()?);
                    }
                    owner
                        .as_ref()
                        .unwrap()
                        .library_store_request(std::path::Path::new(&path), request)
                })()
                .map_err(|e| format!("{e:#}"));
                drop(client);
                let _ = sender.send(DatabaseReply {
                    request_id,
                    path,
                    project_id,
                    project_revision,
                    query,
                    kind,
                    operation,
                    result,
                });
                let _ = wake.send_event(());
            })
            .map_err(|e| e.to_string())?;
        self.native_edit.database_pending = Some(receiver);
        let browser = &mut self.session.workspace_mut().library;
        let database = browser.database.as_mut().unwrap();
        database.request_id = request_id;
        database.loading = true;
        database.searching = searching;
        browser.refusal = None;
        Ok(())
    }

    pub(crate) fn poll_library_database(&mut self) -> bool {
        let Some(receiver) = &self.native_edit.database_pending else {
            return false;
        };
        let answer = match receiver.try_recv() {
            Ok(answer) => answer,
            Err(mpsc::TryRecvError::Empty) => return false,
            Err(_) => {
                self.native_edit.database_pending = None;
                let browser = &mut self.session.workspace_mut().library;
                if let Some(database) = &mut browser.database {
                    database.loading = false;
                    database.searching = false;
                }
                browser.refusal = Some(
                    "Library request stopped; reopen the database to reconcile its state".into(),
                );
                self.invalidate_frame();
                return true;
            }
        };
        self.native_edit.database_pending = None;
        let state = self.session.workspace_mut();
        let browser = &mut state.library;
        let Some(database) = &mut browser.database else {
            return false;
        };
        if database.path != answer.path
            || database.request_id != answer.request_id
            || state.scene.project_uuid != answer.project_id
            || state.scene.source_revision != answer.project_revision
        {
            database.loading = false;
            database.searching = false;
            browser.refusal =
                Some("Library view changed during the request; reopen the database".into());
            return true;
        }
        database.loading = false;
        database.searching = false;
        if matches!(answer.operation, DatabaseOperation::Search)
            && (answer.query != browser.search || answer.kind != browser.kind)
        {
            self.refresh_database_search();
            return true;
        }
        let mut search = false;
        let mut reset_inspector = false;
        let result = answer.result.and_then(|reply| {
            match answer.operation {
                DatabaseOperation::Open => {
                    let id = reply["store_id"]
                        .as_str()
                        .ok_or("Store identity unavailable")?
                        .parse()
                        .map_err(|_| "Invalid store identity")?;
                    let generation = reply["generation"]
                        .as_u64()
                        .ok_or("Store generation unavailable")?;
                    let database = browser.database.as_mut().unwrap();
                    if database.store_id != Some(id) || database.generation != Some(generation) {
                        database.references.clear();
                        database.loaded_ids.clear();
                        database.result_ids.clear();
                        database.history = None;
                        database.creation_kind = None;
                        database.draft_basis = None;
                        browser.entries.clear();
                    }
                    database.store_id = Some(id);
                    database.generation = Some(generation);
                    database.offset = 0;
                    database.set_history_cursor(&reply)?;
                    search = true;
                }
                DatabaseOperation::Search => browser.set_database_page(&reply)?,
                DatabaseOperation::Select(reference) => {
                    let key = browser.set_database_closure(&reply, &reference)?;
                    reset_inspector = true;
                    state.selection = datum_gui_protocol::SelectionTarget::AuthoredObject(key);
                    if dependencies::finish_dependency(browser, &reference)? {
                        return Ok(());
                    }
                    if let Some(kind) = browser.database.as_mut().unwrap().creation_kind.take() {
                        let tip = state
                            .supervision
                            .journal
                            .accepted_transaction_tip
                            .as_ref()
                            .and_then(|tip| tip.parse().ok());
                        let mut draft = datum_gui_protocol::library_authoring::LibraryDraft::begin(
                            browser,
                            None,
                            &kind,
                            state.scene.source_revision.clone(),
                            tip,
                        )?;
                        let field = if kind == "symbols" { "unit" } else { "package" };
                        if let Some(index) = draft.fields.iter().position(|f| f.key == field) {
                            draft.focused = index;
                            draft.change(
                                reference["asset_id"]
                                    .as_str()
                                    .ok_or("Selected dependency identity unavailable")?
                                    .into(),
                            );
                            draft.focused = 0;
                        }
                        browser
                            .database
                            .as_mut()
                            .unwrap()
                            .capture_draft_basis(draft.id)?;
                        browser.kind = KINDS
                            .iter()
                            .position(|(k, _)| *k == kind)
                            .ok_or("Unknown library editor")?;
                        browser.replace_search(String::new());
                        browser.focus = Some(C::Field(0));
                        browser.draft = Some(draft);
                    }
                }
                DatabaseOperation::Preview => {
                    let basis = browser.database.as_ref().unwrap().current_draft_basis()?;
                    let draft = browser.draft.as_ref().ok_or("Library draft closed")?;
                    if reply["store_id"] != json!(basis.store_id)
                        || reply["generation"] != json!(basis.generation)
                        || reply["base"] != json!(basis.base)
                        || reply["kind"] != json!(sql_kind(&draft.kind))
                        || !reply["preview_digest"].is_string()
                    {
                        return Err(
                            "Library preview belongs to a different definition or generation"
                                .into(),
                        );
                    }
                    let raw = eda_engine::library_editor_payload(
                        reply["payload_json"]
                            .as_str()
                            .ok_or("Definition preview unavailable")?,
                    )
                    .map_err(|e| format!("Invalid preview: {e}"))?;
                    if raw["uuid"] != json!(draft.id) {
                        return Err("Library preview identity differs from the draft".into());
                    }
                    let draft = browser.draft.as_mut().ok_or("Library draft closed")?;
                    draft.preview = Some(raw);
                    draft.refusal = None;
                    browser.database.as_mut().unwrap().definition_preview = Some(reply);
                }
                DatabaseOperation::Commit => {
                    let saved_query = browser.draft.as_ref().map(|draft| {
                        draft
                            .preview
                            .as_ref()
                            .and_then(|raw| {
                                raw["name"]
                                    .as_str()
                                    .filter(|name| !name.trim().is_empty())
                                    .or_else(|| {
                                        raw["mpn"].as_str().filter(|mpn| !mpn.trim().is_empty())
                                    })
                            })
                            .map(str::to_owned)
                            .unwrap_or_else(|| draft.id.to_string())
                    });
                    let database = browser.database.as_mut().unwrap();
                    database.generation = Some(
                        reply["generation"]
                            .as_u64()
                            .ok_or("Saved library generation unavailable; reopen to reconcile")?,
                    );
                    database.set_history_cursor(&reply)?;
                    database.offset = 0;
                    database.loaded_ids.clear();
                    database.references.clear();
                    database.result_ids.clear();
                    database.draft_basis = None;
                    database.definition_preview = None;
                    database.dependency_roots.clear();
                    browser.entries.clear();
                    browser.draft = None;
                    if let Some(query) = saved_query {
                        browser.replace_search(query);
                    }
                    search = true;
                }
                DatabaseOperation::History(_) => {
                    let database = browser.database.as_mut().unwrap();
                    if reply["generation"].as_u64() != database.generation {
                        return Err("Library history changed; refresh the database".into());
                    }
                    database.history = Some(reply);
                }
                DatabaseOperation::Undo(_) | DatabaseOperation::Redo(_) => {
                    let database = browser.database.as_mut().unwrap();
                    database.generation = Some(
                        reply["generation"]
                            .as_u64()
                            .ok_or("History generation unavailable; reopen to reconcile")?,
                    );
                    database.set_history_cursor(&reply)?;
                    database.loaded_ids.clear();
                    database.references.clear();
                    database.result_ids.clear();
                    browser.entries.clear();
                    search = true;
                }
            }
            Ok(())
        });
        if let Err(reason) = result {
            browser.refusal = Some(reason);
        }
        if reset_inspector {
            Self::reset_library_inspector_scroll(state);
        }
        if search {
            self.queue_database_request(DatabaseOperation::Search);
        }
        self.invalidate_frame();
        true
    }
}

fn sql_kind(kind: &str) -> &str {
    if let Some(artwork) = eda_engine::pool::artwork_kind::ArtworkKind::from_pool(kind) {
        return artwork.wire;
    }
    match kind {
        "entities" => "entity",
        "pin_pad_maps" => "pin_pad_map",
        other => other.strip_suffix('s').unwrap_or(other),
    }
}
