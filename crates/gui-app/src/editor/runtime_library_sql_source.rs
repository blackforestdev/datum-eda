//! SQL discovery and selected reads run on the existing acquisition worker.
use super::{LibraryAcquisition, LibrarySourceSymbol, ReadResult, Runtime};
use datum_gui_protocol::{
    library_browser::{acquisition::sql::SqlAcquisition, database::LibraryDatabase},
    native_edit_client::NativeProjectClient,
};
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub(super) type ServiceOwner = Arc<Mutex<Option<NativeProjectClient>>>;

pub(super) fn read(
    service: Option<ServiceOwner>,
    mut sql: SqlAcquisition,
    query: String,
    selected: Option<LibrarySourceSymbol>,
) -> Result<ReadResult, String> {
    let service = service.ok_or("Owned SQL library service unavailable")?;
    let mut owner = service
        .lock()
        .map_err(|_| "Owned SQL library service stopped")?;
    if owner.is_none() {
        *owner = Some(NativeProjectClient::spawn().map_err(|e| format!("{e:#}"))?);
    }
    let client = owner.as_ref().unwrap();
    let call = |request: Value| {
        client
            .library_store_request(&sql.path, request)
            .map_err(|e| format!("{e:#}"))
    };
    if let Some(source) = selected {
        let reference = sql
            .row(&source)
            .and_then(|r| r.reference.as_ref())
            .ok_or("This SQL source is unavailable; refresh selection")?
            .clone();
        let reply = call(json!({"action":"resolve","store_id":sql.store_id,
            "expected_generation":sql.generation,"roots":[reference]}))?;
        let preview = sql.preview(&source, &reply)?;
        sql.preview_reference = Some(reference);
        sql.preview_digest = Some(preview.source_digest.clone());
        return Ok(ReadResult::SqlPreview(preview, sql));
    }
    let description = call(json!({"action":"describe"}))?;
    sql.describe(&description)?;
    let mut replies = Vec::new();
    for kind in &sql.kinds {
        replies.push(
            client
                .library_store_request(
                    &sql.path,
                    json!({"action":"search",
            "store_id":sql.store_id,"expected_generation":sql.generation,
            "query":query,"kind":kind,"offset":sql.offset,"limit":32,
            "include_unavailable":sql.include_unavailable}),
                )
                .map_err(|e| format!("{e:#}"))?,
        );
    }
    sql.query = query;
    let catalog = sql.page(&replies)?;
    Ok(ReadResult::SqlNames(catalog, sql))
}

impl Runtime {
    pub(crate) fn extend_sql_component_results(&mut self) {
        let Some(a) = self
            .workspace()
            .library
            .acquisition
            .as_ref()
            .filter(|a| a.component_picker && a.loaded && !a.loading && a.refusal.is_none())
        else {
            return;
        };
        let Some(next) = a.sql.as_ref().and_then(|sql| sql.next_offset) else {
            return;
        };
        let viewport = self
            .component_presented_hits
            .regions()
            .iter()
            .rev()
            .find_map(|hit| {
                if let datum_gui_render::HitTarget::Library(
                    datum_gui_protocol::library_browser::LibraryControl::Scroll {
                        content,
                        height,
                        offset,
                    },
                ) = hit.target
                {
                    Some((content, height, offset))
                } else {
                    None
                }
            });
        let near_end = a.results().is_empty()
            || viewport.is_some_and(|(content, height, offset)| {
                offset
                    + height
                    + datum_gui_protocol::library_browser::acquisition::COMPONENT_PICKER_ROW_HEIGHT
                        as usize
                    >= content
            });
        if !near_end {
            return;
        }
        let a = self
            .session
            .workspace_mut()
            .library
            .acquisition
            .as_mut()
            .unwrap();
        a.sql.as_mut().unwrap().offset = next;
        a.loading = true;
        self.library_acquisition_work.start(a, None);
    }

    pub(crate) fn prepare_sql_acquisition(&mut self, acquisition: &mut LibraryAcquisition) {
        let database = self.workspace().library.database.as_ref();
        let path = database
            .map(|d| d.path.clone())
            .unwrap_or_else(|| LibraryDatabase::new(Vec::new()).path);
        // Before cutover an absent default store keeps the existing compatibility path.
        // An explicitly selected or present store always reports its own refusal.
        if database.is_none() && !Path::new(&path).exists() {
            return;
        }
        let kinds = if acquisition.component_picker {
            vec!["part".into(), "symbol".into()]
        } else if acquisition.native_parts() {
            vec!["part".into()]
        } else if acquisition.footprints() {
            vec!["footprint".into()]
        } else {
            vec!["symbol".into()]
        };
        let mut sql = SqlAcquisition::new(PathBuf::from(&path), kinds);
        if let Some(database) = database {
            sql.store_id = database.store_id;
            sql.generation = database.generation;
        }
        sql.query = acquisition.search.clone();
        sql.include_unavailable = acquisition.include_unavailable;
        acquisition.path = path;
        acquisition.path_editor =
            datum_gui_protocol::single_line_editor::SingleLineEditor::at_end(&acquisition.path);
        acquisition.sql = Some(sql);
        self.library_acquisition_work.service = Some(self.native_library_service_owner());
    }

    pub(super) fn refresh_sql_acquisition_search(&mut self) {
        let Some(acquisition) = &mut self.session.workspace_mut().library.acquisition else {
            return;
        };
        let Some(sql) = &mut acquisition.sql else {
            return;
        };
        if sql.query == acquisition.search
            && sql.include_unavailable == acquisition.include_unavailable
        {
            return;
        }
        sql.query = acquisition.search.clone();
        sql.include_unavailable = acquisition.include_unavailable;
        sql.rows.clear();
        sql.total_matches = None;
        sql.offset = 0;
        sql.next_offset = None;
        acquisition.session = eda_engine::substrate::ObjectId::new_v4();
        crate::append_gui_verbose_diagnostic_line(|| {
            format!(
                "library search request {}",
                serde_json::json!({
                    "query":acquisition.search,"include_unavailable":sql.include_unavailable,
                    "session":acquisition.session,
                })
            )
        });
        acquisition.loading = true;
        acquisition.loaded = false;
        acquisition.preview = None;
        acquisition.selected = None;
        acquisition.selected_source = None;
        acquisition.placement_confirmation = None;
        let component_picker = acquisition.component_picker;
        self.library_acquisition_work.start(acquisition, None);
        if component_picker {
            self.session.workspace_mut().library.configuration = None;
        }
        self.session.workspace_mut().library.scroll_offset = 0;
    }
}
