//! Background local-file reads with disposable, origin-qualified publication.
use super::*;
use datum_gui_protocol::library_browser::acquisition::{
    LibraryAcquisition, LibraryAcquisitionPreview, LibrarySourceSymbol,
    catalog::{self, SourceCatalog},
};
use datum_gui_protocol::native_edit_client::NativeEditAction;
use std::sync::mpsc;
#[path = "runtime_library_footprint_acquisition.rs"]
mod source_read;
#[path = "runtime_library_sql_source.rs"]
mod sql_source;

enum ReadResult {
    Names(SourceCatalog),
    SqlNames(
        SourceCatalog,
        datum_gui_protocol::library_browser::acquisition::sql::SqlAcquisition,
    ),
    Preview(LibraryAcquisitionPreview),
    SqlPreview(
        LibraryAcquisitionPreview,
        datum_gui_protocol::library_browser::acquisition::sql::SqlAcquisition,
    ),
}
struct Answer {
    session: eda_engine::substrate::ObjectId,
    revision: String,
    append: bool,
    result: Result<ReadResult, String>,
}
pub(crate) struct AcquisitionWork {
    pending: Option<mpsc::Receiver<Answer>>,
    wake: winit::event_loop::EventLoopProxy<()>,
    service: Option<sql_source::ServiceOwner>,
    queued: Option<(LibraryAcquisition, Option<LibrarySourceSymbol>)>,
    cancelled: bool,
}
impl AcquisitionWork {
    pub(crate) fn new(wake: winit::event_loop::EventLoopProxy<()>) -> Self {
        Self {
            pending: None,
            wake,
            service: None,
            queued: None,
            cancelled: false,
        }
    }
    pub(crate) fn cancel(&mut self) {
        self.queued = None;
        self.cancelled = true;
    }
    pub(crate) fn start(
        &mut self,
        acquisition: &LibraryAcquisition,
        source: Option<LibrarySourceSymbol>,
    ) {
        if self.pending.is_some() {
            self.queued = Some((acquisition.clone(), source));
            return;
        }
        self.cancelled = false;
        let (sender, receiver) = mpsc::channel();
        self.pending = Some(receiver);
        let session = acquisition.session;
        let revision = acquisition.revision.clone();
        let path = std::path::PathBuf::from(&acquisition.path);
        let bundled = acquisition.bundled();
        let footprints = acquisition.footprints();
        let native_parts = acquisition.is_native_part();
        let sql = acquisition
            .sql
            .clone()
            .filter(|sql| source.as_ref().is_none_or(|s| s.path == sql.path));
        let service = self.service.clone();
        let query = acquisition.search.clone();
        let append = acquisition.component_picker
            && source.is_none()
            && sql.as_ref().is_some_and(|sql| sql.offset > 0);
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let result = if let Some(sql) = sql {
                sql_source::read(service, sql, query, source)
            } else if native_parts {
                read_native_parts(&path, source)
            } else {
                source_read::read(&path, bundled, footprints, source)
            };
            let _ = sender.send(Answer {
                session,
                revision,
                append,
                result,
            });
            let _ = wake.send_event(());
        });
    }
}
impl Runtime {
    pub(crate) fn poll_library_acquisition(&mut self) -> bool {
        self.refresh_sql_acquisition_search();
        self.extend_sql_component_results();
        let Some(receiver) = &self.library_acquisition_work.pending else {
            return false;
        };
        let answer = match receiver.try_recv() {
            Ok(answer) => answer,
            Err(mpsc::TryRecvError::Empty) => return false,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.library_acquisition_work.pending = None;
                if let Some((acquisition, source)) = self.library_acquisition_work.queued.take() {
                    self.library_acquisition_work.start(&acquisition, source);
                    return true;
                }
                if self.library_acquisition_work.cancelled {
                    return false;
                }
                if let Some(a) = &mut self.session.workspace_mut().library.acquisition {
                    a.loading = false;
                    a.placement_confirmation = None;
                    a.refusal = Some("Local source read stopped; load the source again".into());
                }
                self.invalidate_frame();
                return true;
            }
        };
        self.library_acquisition_work.pending = None;
        if let Some((acquisition, source)) = self.library_acquisition_work.queued.take() {
            self.library_acquisition_work.start(&acquisition, source);
            return true;
        }
        if self.library_acquisition_work.cancelled {
            return false;
        }
        let current_revision = self.workspace().scene.source_revision.clone();
        let Some(a) = &mut self.session.workspace_mut().library.acquisition else {
            return false;
        };
        if a.session != answer.session || a.revision != answer.revision {
            return false;
        }
        if current_revision != answer.revision {
            a.loading = false;
            a.preview = None;
            a.placement_confirmation = None;
            a.refusal =
                Some("Project changed during the source read; cancel and acquire again".into());
            self.invalidate_frame();
            return true;
        }
        a.loading = false;
        let mut catalog_arrived = false;
        let result = match answer.result {
            Ok(ReadResult::SqlPreview(preview, sql)) => {
                a.sql = Some(sql);
                Ok(ReadResult::Preview(preview))
            }
            other => other,
        };
        match result {
            Ok(ReadResult::SqlPreview(..)) => unreachable!("SQL preview normalized above"),
            Ok(ReadResult::SqlNames(catalog, sql)) => {
                crate::append_gui_verbose_diagnostic_line(|| {
                    format!(
                        "library search publication {}",
                        serde_json::json!({
                            "query":sql.query,"total_matches":sql.total_matches,
                            "include_unavailable":sql.include_unavailable,
                            "page_rows":catalog.symbols.len(),"offset":sql.offset,
                            "session":answer.session,
                        })
                    )
                });
                let append = a.component_picker && sql.offset > 0;
                a.sql = Some(sql);
                let mut catalog = catalog;
                if a.component_picker && !append {
                    catalog.symbols.splice(0..0, a.project_components.clone());
                }
                if append {
                    a.names
                        .extend(catalog.symbols.iter().map(|s| s.label.clone()));
                    a.sources.extend(catalog.symbols);
                } else {
                    a.names = catalog.symbols.iter().map(|s| s.label.clone()).collect();
                    a.sources = catalog.symbols;
                }
                a.catalog_notices = catalog.notices;
                a.loaded = true;
                catalog_arrived = true;
            }
            Ok(ReadResult::Names(mut catalog)) => {
                if a.component_picker {
                    catalog.symbols.splice(0..0, a.project_components.clone());
                }
                a.names = catalog.symbols.iter().map(|s| s.label.clone()).collect();
                a.sources = catalog.symbols;
                a.catalog_notices = catalog.notices;
                a.loaded = true;
                catalog_arrived = true;
            }
            Ok(ReadResult::Preview(preview)) => {
                if a.component_picker
                    && a.placement_confirmation == Some(a.session)
                    && a.preview
                        .as_ref()
                        .is_none_or(|p| p.source_digest != preview.source_digest)
                {
                    a.preview = None;
                    a.placement_confirmation = None;
                    a.refusal = Some("Component source changed since preview; refresh the source and choose again".into());
                } else {
                    a.preview = Some(preview);
                }
            }
            Err(reason) => {
                if answer.append {
                    if let Some(sql) = &mut a.sql {
                        sql.next_offset = None;
                    }
                } else if a.component_picker {
                    a.preview = None;
                }
                a.placement_confirmation = None;
                a.refusal = Some(reason);
            }
        }
        let footprint_confirmed =
            self.workspace()
                .library
                .configuration
                .as_ref()
                .is_some_and(|c| {
                    c.footprint_chooser.is_some()
                        && c.footprint_accept_session == Some(answer.session)
                });
        let a = self
            .session
            .workspace_mut()
            .library
            .acquisition
            .as_mut()
            .unwrap();
        let confirmed = a.take_placement_confirmation();
        let component = a.component_picker;
        let native_part = a.is_native_part();
        if !answer.append {
            self.preview_existing_project_symbol();
            self.sync_component_configuration();
        }
        if footprint_confirmed {
            use datum_gui_protocol::library_browser::component_resolution::configuration::ConfigurationControl as F;
            self.configuration_library_control(
                &datum_gui_protocol::library_browser::LibraryControl::Configure(F::AcceptFootprint),
            );
        }
        if confirmed {
            if catalog_arrived {
                self.confirm_acquisition_search();
            } else if component && native_part {
                self.finish_component_picker_placement();
            } else if !component && !native_part {
                self.acquire_symbol_for_placement();
            }
        }
        self.invalidate_frame();
        true
    }

    /// Enter confirms the first usable match. A slow catalog keeps this explicit
    /// intent only until its session is retired by a source/query edit or Cancel.
    pub(super) fn confirm_acquisition_search(&mut self) -> bool {
        let Some(a) = &mut self.session.workspace_mut().library.acquisition else {
            return false;
        };
        if a.placement_pane.is_none() {
            return false;
        }
        if a.loading && !a.loaded {
            a.placement_confirmation = Some(a.session);
            return true;
        }
        if !a.loaded {
            a.refusal = Some("The library catalog is not available yet".into());
            self.invalidate_frame();
            return true;
        }
        let first = a.results().into_iter().find(|index| {
            a.sources
                .get(*index)
                .is_some_and(|source| !source.is_unavailable())
        });
        if let Some(index) = first {
            return self.activate_acquisition(&C::AcquireResult(index));
        }
        a.refusal = Some(
            if a.component_picker {
                "No matching components or schematic-only Symbols"
            } else {
                "No usable symbol matches this search"
            }
            .into(),
        );
        self.invalidate_frame();
        true
    }

    pub(super) fn activate_acquisition(&mut self, control: &C) -> bool {
        match control {
            C::ProjectSymbols => {
                if self
                    .workspace()
                    .library
                    .acquisition
                    .as_ref()
                    .is_some_and(|a| a.is_native_part())
                {
                    return true;
                }
                return self.browse_project_symbols_for_placement();
            }
            C::Acquire | C::BrowseBundled => {
                if !self.native_edit_available() || self.check_work.pending() {
                    self.log_console_refusal(ConsoleFeedbackSource::Tool, "Open a native Project and finish its check job before acquiring library content");
                    return true;
                }
                let state = self.workspace();
                let mut acquisition = LibraryAcquisition::begin(
                    state.scene.source_revision.clone(),
                    state
                        .supervision
                        .journal
                        .accepted_transaction_tip
                        .as_ref()
                        .and_then(|s| s.parse().ok()),
                );
                if *control == C::Acquire
                    && datum_gui_protocol::library_browser::KINDS
                        .get(state.library.kind)
                        .is_some_and(|(kind, _)| *kind == "parts")
                {
                    acquisition.use_native_part_source();
                } else if *control == C::Acquire
                    && datum_gui_protocol::library_browser::KINDS
                        .get(state.library.kind)
                        .is_some_and(|(kind, _)| {
                            matches!(*kind, "footprints" | "packages" | "padstacks")
                        })
                {
                    acquisition.use_footprint_source();
                }
                if *control == C::BrowseBundled {
                    acquisition.source = datum_gui_protocol::library_browser::acquisition::AcquisitionSource::BundledSymbols;
                }
                if acquisition.bundled() {
                    acquisition.path.clear();
                }
                self.prepare_sql_acquisition(&mut acquisition);
                acquisition.loading = acquisition.sql.is_some() || !acquisition.is_native_part();
                if acquisition.loading {
                    self.library_acquisition_work.start(&acquisition, None);
                }
                let browser = &mut self.session.workspace_mut().library;
                browser.acquisition = Some(acquisition);
                browser.focus = Some(C::AcquireSearch);
                browser.scroll_offset = 0;
            }
            C::AcquirePath | C::AcquireSearch => {
                if let Some(region) = self
                    .presented_hits
                    .regions()
                    .iter()
                    .find(|region| region.target == HitTarget::Library(control.clone()))
                    .cloned()
                    && let Some((x, _)) = self.last_cursor_pos
                {
                    self.start_dialog_editor_pointer(region, x, self.scale_factor);
                    self.finish_dialog_editor_pointer();
                }
            }
            C::AcquireLoad | C::AcquireResult(_) => {
                let Some(a) = &mut self.session.workspace_mut().library.acquisition else {
                    return true;
                };
                let source = if let C::AcquireResult(index) = control {
                    let Some(source) = a.sources.get(*index).cloned() else {
                        return true;
                    };
                    if !a.results().contains(index) {
                        return true;
                    }
                    if a.placement_pane.is_some() && source.is_unavailable()
                        && (!a.component_picker || a.picker_result_kind(&source) == datum_gui_protocol::library_browser::acquisition::ComponentPickerResultKind::CompletePart)
                    {
                        a.search_changed();
                        a.refusal = Some(if a.component_picker {
                            source.description.clone()
                        } else {
                            "This symbol is unavailable for placement".into()
                        });
                        self.invalidate_frame();
                        return true;
                    }
                    if a.loading
                        && a.selected.as_deref() == Some(source.name.as_str())
                        && a.selected_source.as_ref() == Some(&source.path)
                    {
                        if a.placement_pane.is_some() && !a.component_picker {
                            a.placement_confirmation = Some(a.session);
                        }
                        return true;
                    }
                    if a.component_picker {
                        a.source = match a.picker_result_kind(&source) {
                            datum_gui_protocol::library_browser::acquisition::ComponentPickerResultKind::CompletePart => datum_gui_protocol::library_browser::acquisition::AcquisitionSource::NativeParts,
                            datum_gui_protocol::library_browser::acquisition::ComponentPickerResultKind::Symbol => datum_gui_protocol::library_browser::acquisition::AcquisitionSource::BundledSymbols,
                        };
                    } else if let Some(sql) = &a.sql
                        && let Some(row) = sql.row(&source)
                    {
                        a.source = match row.kind.as_str() {
                            "part" => datum_gui_protocol::library_browser::acquisition::AcquisitionSource::NativeParts,
                            "footprint" => datum_gui_protocol::library_browser::acquisition::AcquisitionSource::KiCadFootprints,
                            _ => datum_gui_protocol::library_browser::acquisition::AcquisitionSource::BundledSymbols,
                        };
                    }
                    Some(source)
                } else {
                    a.source_changed();
                    if let Some(sql) = &mut a.sql {
                        sql.path = std::path::PathBuf::from(&a.path);
                        sql.store_id = None;
                        sql.generation = None;
                        sql.offset = 0;
                        sql.query = a.search.clone();
                    }
                    None
                };
                a.session = eda_engine::substrate::ObjectId::new_v4();
                a.preview_scroll_offset = 0;
                a.placement_confirmation =
                    (a.placement_pane.is_some() && source.is_some() && !a.component_picker)
                        .then_some(a.session);
                a.selected = source.as_ref().map(|s| s.name.clone());
                a.selected_source = source.as_ref().map(|s| s.path.clone());
                a.preview = None;
                a.refusal = None;
                a.loading = true;
                self.library_acquisition_work.start(a, source);
            }
            C::AcquirePage(next) => {
                if let Some(a) = &mut self.session.workspace_mut().library.acquisition {
                    let visible = a.results().len();
                    if let Some(sql) = &mut a.sql {
                        if *next && (a.component_picker || a.offset + 4 >= visible) {
                            if let Some(offset) = sql.next_offset {
                                sql.offset = offset;
                                a.offset = 0;
                                a.loading = true;
                                a.preview = None;
                                a.selected = None;
                                a.selected_source = None;
                                a.placement_confirmation = None;
                                a.session = eda_engine::substrate::ObjectId::new_v4();
                                self.library_acquisition_work.start(a, None);
                            }
                            return true;
                        }
                        if !*next && (a.component_picker || a.offset == 0) && sql.offset > 0 {
                            sql.offset = sql.offset.saturating_sub(32);
                            a.loading = true;
                            a.preview = None;
                            a.selected = None;
                            a.selected_source = None;
                            a.placement_confirmation = None;
                            a.session = eda_engine::substrate::ObjectId::new_v4();
                            self.library_acquisition_work.start(a, None);
                            return true;
                        }
                    }
                    a.offset = if *next {
                        (a.offset + 4).min(a.results().len().saturating_sub(1))
                    } else {
                        a.offset.saturating_sub(4)
                    };
                }
            }
            C::AcquireShowUnavailable => {
                if let Some(a) = &mut self.session.workspace_mut().library.acquisition {
                    a.include_unavailable = !a.include_unavailable;
                    a.search_changed();
                }
            }
            C::AcquireImport => {
                if self.begin_sql_component_review_if_needed() {
                    return true;
                }
                if self
                    .workspace()
                    .library
                    .acquisition
                    .as_ref()
                    .is_some_and(|a| a.sql_needs_adoption(&self.workspace().library))
                {
                    if self
                        .workspace()
                        .library
                        .basis
                        .as_ref()
                        .is_some_and(|model| model.project.schema_version != Some(2))
                    {
                        self.start_sql_profile_review();
                        return true;
                    }
                    self.queue_native_edit(NativeEditAction::LibraryAcquire);
                    return true;
                }
                if self.component_picker_open() {
                    self.sync_component_configuration();
                    if self.workspace().library.configuration.is_none() {
                        self.session.workspace_mut().library.acquisition.as_mut().unwrap().refusal=Some("Preview and configure a complete component with its value and footprint before Place".into());
                        self.invalidate_frame();
                        return true;
                    }
                    if let Err(reason) = self.apply_component_configuration() {
                        self.session
                            .workspace_mut()
                            .library
                            .configuration
                            .as_mut()
                            .unwrap()
                            .refusal = Some(reason);
                    }
                    self.invalidate_frame();
                    return true;
                }
                if self.component_picker_open()
                    && self
                        .workspace()
                        .library
                        .acquisition
                        .as_ref()
                        .is_some_and(|a| a.is_native_part())
                {
                    return self.confirm_component_picker();
                }
                if self
                    .workspace()
                    .library
                    .acquisition
                    .as_ref()
                    .is_some_and(|a| a.placement_pane.is_some())
                {
                    return self.acquire_symbol_for_placement();
                }
                return self.queue_native_edit(
                    datum_gui_protocol::native_edit_client::NativeEditAction::LibraryAcquire,
                );
            }
            _ => return false,
        }
        self.invalidate_frame();
        true
    }
}

fn read_native_parts(
    path: &std::path::Path,
    source: Option<LibrarySourceSymbol>,
) -> Result<ReadResult, String> {
    use eda_engine::api::native_write::library_acquisition::native_part;
    match source {
        None => Ok(ReadResult::Names(LibraryAcquisition::native_part_catalog(
            path,
            native_part::catalog(path).map_err(|e| e.to_string())?,
        ))),
        Some(source) => {
            let id = source
                .name
                .parse()
                .map_err(|_| "Native Part identity unavailable")?;
            let snapshot = native_part::preview(&source.path, id).map_err(|e| e.to_string())?;
            Ok(ReadResult::Preview(
                LibraryAcquisition::native_part_preview(&snapshot)?,
            ))
        }
    }
}
