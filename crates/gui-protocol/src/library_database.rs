//! Disposable, generation-qualified SQL library projection for the shared editor.
use super::{LibraryBrowser, LibraryEntry};
use crate::single_line_editor::SingleLineEditor;
use serde_json::Value;
use std::{collections::BTreeMap, path::PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub struct LibraryDatabase {
    pub draft_basis: Option<DatabaseDraftBasis>,
    pub definition_preview: Option<Value>,
    pub creation_kind: Option<String>,
    pub dependency_draft: Option<crate::library_authoring::LibraryDraft>,
    pub dependency_field: Option<usize>,
    pub dependency_roots: BTreeMap<String, Value>,
    pub path: String,
    pub path_editor: SingleLineEditor,
    pub store_id: Option<Uuid>,
    pub generation: Option<u64>,
    pub offset: usize,
    pub page_to_end: bool,
    pub next_offset: Option<usize>,
    pub references: BTreeMap<Uuid, Value>,
    pub loaded_ids: Vec<Uuid>,
    pub result_ids: Vec<Uuid>,
    pub request_id: Uuid,
    pub loading: bool,
    pub searching: bool,
    pub history_offset: usize,
    pub history: Option<Value>,
    pub transaction_id: Option<Uuid>,
    pub redo_transaction_id: Option<Uuid>,
    pub project_entries: Vec<LibraryEntry>,
}

impl LibraryDatabase {
    pub fn set_history_cursor(&mut self, reply: &Value) -> Result<(), String> {
        if reply["generation"].as_u64() != self.generation {
            return Err("Library history cursor belongs to another generation".into());
        }
        let decode = |key: &str| -> Result<Option<Uuid>, String> {
            match reply.get(key) {
                Some(Value::String(id)) => id
                    .parse()
                    .map(Some)
                    .map_err(|_| "Invalid library history cursor".into()),
                Some(Value::Null) | None => Ok(None),
                _ => Err("Invalid library history cursor".into()),
            }
        };
        let undo = decode("undo_transaction_id")?;
        let redo = decode("redo_transaction_id")?;
        self.transaction_id = undo;
        self.redo_transaction_id = redo;
        Ok(())
    }

    pub fn new(project_entries: Vec<LibraryEntry>) -> Self {
        let root = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/share")))
            .unwrap_or_default();
        let path = root
            .join("datum-eda/library/library.sqlite")
            .to_string_lossy()
            .into_owned();
        Self {
            draft_basis: None,
            definition_preview: None,
            creation_kind: None,
            dependency_draft: None,
            dependency_field: None,
            dependency_roots: BTreeMap::new(),
            path_editor: SingleLineEditor::at_end(&path),
            path,
            store_id: None,
            generation: None,
            offset: 0,
            page_to_end: false,
            next_offset: None,
            references: BTreeMap::new(),
            loaded_ids: Vec::new(),
            result_ids: Vec::new(),
            request_id: Uuid::new_v4(),
            loading: false,
            searching: false,
            history_offset: 0,
            history: None,
            transaction_id: None,
            redo_transaction_id: None,
            project_entries,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DatabaseDraftBasis {
    pub path: String,
    pub store_id: Uuid,
    pub generation: u64,
    pub base: Option<Value>,
}

impl LibraryDatabase {
    pub fn capture_draft_basis(&mut self, id: Uuid) -> Result<(), String> {
        self.definition_preview = None;
        self.dependency_roots.clear();
        for id in &self.loaded_ids {
            if let Some(reference) = self.references.get(id) {
                self.dependency_roots
                    .insert(id.to_string(), reference.clone());
            }
        }
        self.draft_basis = Some(DatabaseDraftBasis {
            path: self.path.clone(),
            store_id: self
                .store_id
                .ok_or("Open the library before starting a draft")?,
            generation: self.generation.ok_or("Library generation unavailable")?,
            base: self.references.get(&id).cloned(),
        });
        Ok(())
    }

    pub fn current_draft_basis(&self) -> Result<&DatabaseDraftBasis, String> {
        let basis = self
            .draft_basis
            .as_ref()
            .ok_or("Reopen the definition before previewing")?;
        if self.path != basis.path
            || self.store_id != Some(basis.store_id)
            || self.generation != Some(basis.generation)
        {
            return Err(
                "Library changed since this draft began; cancel and reopen the definition".into(),
            );
        }
        Ok(basis)
    }
}

impl LibraryBrowser {
    /// Publish one metadata page atomically; payloads are fetched on selection.
    pub fn set_database_page(&mut self, reply: &Value) -> Result<(), String> {
        let database = self.database.as_ref().ok_or("Library database closed")?;
        let generation = reply["generation"]
            .as_u64()
            .ok_or("Missing library generation")?;
        if database.generation.is_some_and(|g| g != generation) {
            return Err("Library changed; refresh the database before continuing".into());
        }
        let mut entries = Vec::new();
        let mut references = BTreeMap::new();
        let mut result_ids = Vec::new();
        for row in reply["results"]
            .as_array()
            .ok_or("Library results unavailable")?
        {
            let reference = &row["asset"];
            if reference.is_null() {
                let id = Uuid::new_v4(); // Disposable unavailable-row identity, never an asset UUID.
                let kind = row["kind"]
                    .as_str()
                    .and_then(|k| native_kind(k).ok())
                    .unwrap_or(super::KINDS[self.kind].0);
                entries.push(LibraryEntry {
                    id,
                    kind: kind.into(),
                    name: row["name"].as_str().unwrap_or("Unavailable source").into(),
                    source_path: format!("unavailable:{}", row["source_key"]),
                    revision: None,
                    raw: Value::Null,
                    warning: Some(
                        row["reason"]
                            .as_str()
                            .unwrap_or(
                                "Unavailable source; no engineering definition was substituted",
                            )
                            .into(),
                    ),
                });
                result_ids.push(id);
                continue;
            }
            let id: Uuid = reference["asset_id"]
                .as_str()
                .ok_or("Missing asset identity")?
                .parse()
                .map_err(|_| "Invalid library identity")?;
            if !reference["revision_id"].is_string() || references.contains_key(&id) {
                return Err("Missing or ambiguous exact library revision".into());
            }
            let kind = native_kind(row["kind"].as_str().ok_or("Missing library kind")?)?;
            entries.push(LibraryEntry {
                id,
                kind: kind.into(),
                name: row["name"]
                    .as_str()
                    .filter(|name| !name.trim().is_empty())
                    .map(str::to_owned)
                    .unwrap_or_else(|| format!("{kind} ({id})")),
                source_path: format!("pool/{kind}/{id}.json"),
                revision: None,
                raw: Value::Null,
                warning: Some("Select to load the exact definition".into()),
            });
            references.insert(id, reference.clone());
            result_ids.push(id);
        }
        // Retain just the last selected closure for relationship/authoring choices.
        // Moving between metadata pages never accumulates catalog payloads.
        for id in &database.loaded_ids {
            if let Some(entry) = self.entries.iter().find(|entry| entry.id == *id) {
                let Some(reference) = database.references.get(id) else {
                    continue;
                };
                if let Some(existing) = entries.iter_mut().find(|entry| entry.id == *id) {
                    if references.get(id) == Some(reference) {
                        *existing = entry.clone();
                    }
                } else {
                    entries.push(entry.clone());
                    references.insert(*id, reference.clone());
                }
            }
        }
        let next_offset = reply["next_offset"]
            .as_u64()
            .map(usize::try_from)
            .transpose()
            .map_err(|_| "Invalid page offset")?;
        let database = self.database.as_mut().unwrap();
        database.generation = Some(generation);
        database.references = references;
        database.result_ids = result_ids;
        database.next_offset = next_offset;
        database.history = None;
        self.entries = entries;
        self.result_offset = if database.page_to_end {
            database.result_ids.len().saturating_sub(1) / 3 * 3
        } else {
            0
        };
        database.page_to_end = false;
        Ok(())
    }

    /// A closure replaces only selected definitions, keeping the visible page.
    pub fn set_database_closure(
        &mut self,
        reply: &Value,
        selected: &Value,
    ) -> Result<String, String> {
        let database = self.database.as_ref().ok_or("Library database closed")?;
        if reply["generation"].as_u64() != database.generation
            || reply["store_id"]
                .as_str()
                .and_then(|s| s.parse::<Uuid>().ok())
                != database.store_id
        {
            return Err("Library selection changed; refresh before editing".into());
        }
        let mut entries: Vec<_> = self
            .entries
            .iter()
            .filter(|entry| database.result_ids.contains(&entry.id))
            .cloned()
            .map(|mut entry| {
                entry.raw = Value::Null;
                if database.references.contains_key(&entry.id) {
                    entry.warning = Some("Select to load the exact definition".into());
                }
                entry
            })
            .collect();
        let mut references: BTreeMap<_, _> = database
            .references
            .iter()
            .filter(|(id, _)| database.result_ids.contains(id))
            .map(|(id, r)| (*id, r.clone()))
            .collect();
        let mut loaded_ids = Vec::new();
        let mut selected_key = None;
        for row in reply["assets"]
            .as_array()
            .ok_or("Library closure unavailable")?
        {
            let reference = &row["asset"];
            let id: Uuid = reference["asset_id"]
                .as_str()
                .ok_or("Missing asset identity")?
                .parse()
                .map_err(|_| "Invalid library identity")?;
            if loaded_ids.contains(&id) {
                return Err(
                    "Library closure contains conflicting revisions of one identity".into(),
                );
            }
            let kind = native_kind(row["kind"].as_str().ok_or("Missing library kind")?)?;
            let raw = eda_engine::library_editor_payload(
                row["payload_json"]
                    .as_str()
                    .ok_or("Missing native library payload")?,
            )
            .map_err(|e| e.to_string())?;
            if raw["uuid"].as_str().and_then(|s| s.parse::<Uuid>().ok()) != Some(id) {
                return Err("Library payload identity differs from its revision".into());
            }
            let entry = LibraryEntry {
                id,
                kind: kind.into(),
                name: raw["name"]
                    .as_str()
                    .filter(|name| !name.trim().is_empty())
                    .map(str::to_owned)
                    .or_else(|| super::display_identity(kind, &raw))
                    .unwrap_or_else(|| format!("{kind} ({id})")),
                source_path: format!("pool/{kind}/{id}.json"),
                revision: None,
                raw,
                warning: None,
            };
            if reference == selected {
                selected_key = Some(entry.key());
            }
            if let Some(existing) = entries.iter_mut().find(|e| e.id == id) {
                *existing = entry;
            } else {
                entries.push(entry);
            }
            references.insert(id, reference.clone());
            loaded_ids.push(id);
        }
        let key = selected_key.ok_or("Requested exact definition is missing from the closure")?;
        super::map_labels::project(&mut entries);
        self.entries = entries;
        self.database.as_mut().unwrap().references = references;
        self.database.as_mut().unwrap().loaded_ids = loaded_ids;
        self.detail_offset = 0;
        self.preview_pad = 0;
        self.scroll_offset = 0;
        Ok(key)
    }
    pub fn database_results(&self) -> Option<Vec<usize>> {
        let database = self.database.as_ref()?;
        Some(
            database
                .result_ids
                .iter()
                .filter_map(|id| self.entries.iter().position(|entry| entry.id == *id))
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn browser() -> (LibraryBrowser, Uuid, Value) {
        let mut browser = LibraryBrowser::default();
        let store = Uuid::new_v4();
        let asset = json!({"asset_id":Uuid::new_v4(),"revision_id":"sha256:exact"});
        let mut database = LibraryDatabase::new(Vec::new());
        database.store_id = Some(store);
        database.generation = Some(7);
        browser.database = Some(database);
        (browser, store, asset)
    }

    #[test]
    fn stale_or_foreign_selection_cannot_replace_the_visible_definition() {
        let (mut browser, store, asset) = browser();
        browser
            .set_database_page(&json!({"generation":7,"results":[{
            "asset":asset,"kind":"unit","name":"Current"}],"next_offset":null}))
            .unwrap();
        assert!(browser.entries[0].raw.is_null());
        let before = browser.clone();
        let mut reply = json!({"store_id":store,"generation":8,"assets":[{
            "asset":asset,"kind":"unit","payload_json":"{}"}]});
        assert!(browser.set_database_closure(&reply, &asset).is_err());
        assert_eq!(browser, before);
        reply["generation"] = json!(7);
        reply["assets"][0]["payload_json"] = json!(json!({"uuid":Uuid::new_v4()}).to_string());
        assert!(browser.set_database_closure(&reply, &asset).is_err());
        assert_eq!(browser, before);
    }

    #[test]
    fn exact_selected_unknown_fields_survive_paging_without_eager_payload_loading() {
        let (mut browser, store, asset) = browser();
        let page = json!({"generation":7,"results":[{"asset":asset,"kind":"unit","name":"Native"}],"next_offset":32});
        browser.set_database_page(&page).unwrap();
        let payload =
            json!({"uuid":asset["asset_id"],"name":"Native","future":{"raw":[null,1,"exact"]}});
        browser
            .set_database_closure(
                &json!({"store_id":store,"generation":7,"assets":[{
            "asset":asset,"kind":"unit","payload_json":payload.to_string()}]}),
                &asset,
            )
            .unwrap();
        browser
            .set_database_page(&json!({"generation":7,"results":[],"next_offset":null}))
            .unwrap();
        assert!(browser.results().is_empty());
        assert_eq!(browser.entries.len(), 1);
        assert_eq!(browser.entries[0].raw, payload);
        assert_eq!(browser.database.unwrap().loaded_ids.len(), 1);
    }

    #[test]
    fn existing_procurement_only_part_keeps_its_manual_display_identity() {
        let (mut browser, store, mut asset) = browser();
        let payload: Value = serde_json::from_str(include_str!(
            "../../test-harness/testdata/library/native_authored_baseline_v1/pool/parts/90000000-0000-4000-8000-000000000001.json"
        )).unwrap();
        assert!(payload.get("name").is_none());
        asset["asset_id"] = payload["uuid"].clone();
        browser
            .set_database_page(&json!({"generation":7,"results":[{
            "asset":asset,"kind":"part","name":""}],"next_offset":null}))
            .unwrap();
        assert!(!browser.entries[0].name.trim().is_empty());
        browser
            .set_database_closure(
                &json!({"store_id":store,"generation":7,"assets":[{
            "asset":asset,"kind":"part","payload_json":payload.to_string()}]}),
                &asset,
            )
            .unwrap();
        assert_eq!(browser.entries[0].name, "Datum DATUM-OPAMP-SOIC8");
        assert_eq!(browser.entries[0].raw, payload);
    }

    #[test]
    fn refresh_cannot_rebase_a_preview_onto_an_intervening_revision() {
        let (mut browser, _, asset) = browser();
        let id = asset["asset_id"].as_str().unwrap().parse().unwrap();
        let database = browser.database.as_mut().unwrap();
        database.references.insert(id, asset.clone());
        database.capture_draft_basis(id).unwrap();
        let frozen = database.current_draft_basis().unwrap().clone();
        database.generation = Some(8);
        database.references.insert(
            id,
            serde_json::json!({"asset_id":id,"revision_id":"intervening"}),
        );
        assert!(database.current_draft_basis().is_err());
        assert_eq!(database.draft_basis.as_ref().unwrap(), &frozen);
        assert_eq!(frozen.base, Some(asset));
    }
}

fn native_kind(kind: &str) -> Result<&'static str, String> {
    match kind {
        "unit" => Ok("units"),
        "symbol" => Ok("symbols"),
        "entity" => Ok("entities"),
        "part" => Ok("parts"),
        "package" => Ok("packages"),
        "footprint" => Ok("footprints"),
        "padstack" => Ok("padstacks"),

        "pin_pad_map" => Ok("pin_pad_maps"),
        _ => eda_engine::pool::artwork_kind::ArtworkKind::from_wire(kind)
            .map(|k| k.pool)
            .ok_or_else(|| format!("Unsupported library editor kind: {kind}")),
    }
}
