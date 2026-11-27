//! Library persona over shared pane ownership, selection, and native edit worker.
use super::*;
use datum_gui_protocol::{
    library_authoring::LibraryDraft,
    library_browser::{KINDS, LibraryControl as C},
};
#[path = "runtime_library_acquisition.rs"]
pub(crate) mod acquisition;
#[path = "runtime_library_electrical.rs"]
mod electrical;
#[path = "runtime_library_scroll.rs"]
mod scrolling;
#[path = "runtime_library_text.rs"]
mod text_input;
impl Runtime {
    pub(super) fn open_library(&mut self) {
        let layout = &self.workspace().ui.layout;
        let existing = layout
            .leaves()
            .into_iter()
            .find(|id| layout.content_for(*id) == Some(PaneContent::Library));
        let id = if let Some(id) = existing {
            let layout = &mut self.session.workspace_mut().ui.layout;
            layout.focused = id;
            layout.zoomed = None;
            id
        } else if let Some(id) = unbound_schematic_pane(self.workspace()) {
            let layout = &mut self.session.workspace_mut().ui.layout;
            layout.focused = id;
            layout.zoomed = None;
            self.pane_set_focused_content(PaneContent::Library);
            id
        } else {
            self.session.workspace_mut().ui.layout.open_beside_root(
                PaneContent::Library,
                datum_gui_protocol::SplitOrientation::Vertical,
                0.5,
                true,
            )
        };
        self.set_application_focus(datum_gui_protocol::ApplicationFocus::Editor(id));
        self.open_default_library_database();
        self.invalidate_frame();
    }
    pub(super) fn activate_library_pointer(&mut self, control: C) -> bool {
        let field = matches!(control, C::Field(_) | C::DatabasePath | C::Search)
            || matches!(control, C::Revision(r) if r.is_text_field());
        let pending = self.native_edit.pending();
        let handled = self.activate_library(control.clone());
        if field
            && !pending
            && let Some(region) = self
                .presented_hits
                .regions()
                .iter()
                .find(|region| region.target == HitTarget::Library(control.clone()))
                .cloned()
            && let Some((x, y)) = self.last_cursor_pos
            && region.rect.contains(x, y)
        {
            self.start_dialog_editor_pointer(region, x, self.scale_factor);
            self.finish_dialog_editor_pointer();
        }
        handled
    }
    pub(super) fn activate_library(&mut self, control: C) -> bool {
        if self.native_edit.pending() || self.configuration_library_control(&control) {
            return true;
        }
        self.session.workspace_mut().library.focus = Some(control.clone());
        self.session.workspace_mut().library.reveal_focus = true;
        if self.database_library_control(&control) {
            self.invalidate_frame();
            return true;
        }
        if self.activate_acquisition(&control) {
            return true;
        }
        match control {
            C::Database
            | C::DatabasePath
            | C::DatabaseOpen
            | C::DatabaseHistory
            | C::DatabaseHistoryPage(_)
            | C::ChooseDependency(_)
            | C::ProjectPool => unreachable!(),
            C::Revision(control) => return self.activate_library_revision(control),
            C::Configure(_)
            | C::Acquire
            | C::BrowseBundled
            | C::ProjectSymbols
            | C::AcquirePath
            | C::AcquireLoad
            | C::AcquireSearch
            | C::AcquireShowUnavailable
            | C::AcquireResult(_)
            | C::AcquirePage(_)
            | C::AcquireImport => unreachable!(),
            C::Scroll { .. } | C::AcquirePreviewScroll { .. } => {}
            C::Relationship(i) => {
                let s = self.workspace();
                let target = s.library.selected(&s.selection).and_then(|e| {
                    s.library
                        .links(e)
                        .get(i)
                        .filter(|l| l.targets.len() == 1)
                        .map(|l| l.targets[0])
                });
                if let Some(target) = target {
                    return self.activate_library(C::Result(target));
                }
            }
            C::PreviewPad(i) => self.session.workspace_mut().library.preview_pad = i,
            C::Notice => {
                let s = self.workspace();
                let source = s
                    .library
                    .draft
                    .as_ref()
                    .and_then(|d| d.preview.as_ref().map(|raw| (d.kind.as_str(), raw)))
                    .or_else(|| {
                        s.library
                            .selected(&s.selection)
                            .map(|e| (e.kind.as_str(), &e.raw))
                    });
                let reason = s
                    .library
                    .draft
                    .as_ref()
                    .and_then(|d| d.refusal.clone())
                    .or_else(|| s.library.refusal.clone())
                    .or_else(|| {
                        source
                            .filter(|(kind, _)| matches!(*kind, "footprints" | "padstacks"))
                            .and_then(|(kind, raw)| {
                                s.library
                                    .process_inspection(kind, raw, s.library.preview_pad)
                                    .err()
                            })
                    });
                if let Some(reason) = reason {
                    self.log_console_refusal(ConsoleFeedbackSource::Tool, reason);
                }
            }
            C::Kind(index) => {
                let state = self.session.workspace_mut();
                let browser = &mut state.library;
                if browser.draft.is_none() {
                    browser.kind = index.min(KINDS.len() - 1);
                    browser.result_offset = 0;
                    browser.detail_offset = 0;
                    browser.replace_search(String::new());
                    Self::reset_library_inspector_scroll(state);
                }
                self.refresh_database_search();
            }
            C::Search => self.session.workspace_mut().library.search_focus = true,
            C::Result(index) => {
                let state = self.session.workspace_mut();
                if state.library.draft.is_none()
                    && let Some(e) = state.library.entries.get(index)
                {
                    state.selection = datum_gui_protocol::SelectionTarget::AuthoredObject(e.key());
                    state.library.detail_offset = 0;
                    Self::reset_library_inspector_scroll(state);
                    state.library.preview_pad = 0;
                    state.library.scroll_offset = 0;
                }
            }
            C::ResultsPage(next) => {
                let b = &mut self.session.workspace_mut().library;
                let count = b.results().len();
                b.result_offset = if next {
                    (b.result_offset + 4).min(count.saturating_sub(1))
                } else {
                    b.result_offset.saturating_sub(4)
                };
            }
            C::DetailPage(next) => {
                if datum_gui_protocol::inspector_context::selected_library_entry(self.workspace())
                    .is_some()
                {
                    self.step_inspector_context_rows(if next { 1.0 } else { -1.0 });
                }
            }
            C::New | C::Edit => {
                if self.check_work.pending() {
                    self.log_console_refusal(
                        ConsoleFeedbackSource::Tool,
                        "Wait for the Project check job before starting library authoring",
                    );
                    return true;
                }
                if !self.native_edit_available() && self.workspace().library.database.is_none() {
                    self.log_console_refusal(
                        ConsoleFeedbackSource::Tool,
                        "Library authoring requires a persistent native Project",
                    );
                    return true;
                }
                let s = self.workspace();
                let entry = if control == C::Edit {
                    s.library.selected(&s.selection)
                } else {
                    None
                };
                if control == C::Edit && entry.is_none() {
                    return true;
                }
                let kind = entry.map_or(KINDS[s.library.kind].0, |e| e.kind.as_str());
                let draft = LibraryDraft::begin(
                    &s.library,
                    entry,
                    kind,
                    s.scene.source_revision.clone(),
                    s.supervision
                        .journal
                        .accepted_transaction_tip
                        .as_ref()
                        .and_then(|s| s.parse().ok()),
                );
                match draft {
                    Ok(d) => {
                        let b = &mut self.session.workspace_mut().library;
                        if let Some(database) = &mut b.database
                            && let Err(reason) = database.capture_draft_basis(d.id)
                        {
                            b.refusal = Some(reason);
                            return true;
                        }
                        b.draft = Some(d);
                        b.refusal = None;
                        b.focus = Some(C::Field(0));
                    }
                    Err(e) => self.session.workspace_mut().library.refusal = Some(e),
                }
            }
            C::MappingPad(_) | C::UnmapPad => {
                let browser = &mut self.session.workspace_mut().library;
                if let Some(d) = &mut browser.draft {
                    let index = if let C::MappingPad(i) = control {
                        Some(i)
                    } else {
                        None
                    };
                    match d.select_mapping_pad(index, control == C::UnmapPad) {
                        Ok(()) => {
                            if let Some(i) = d.fields.iter().position(|f| f.key == "map_gate") {
                                d.focused = i;
                                d.offset = i;
                                browser.focus = Some(C::Field(i));
                            }
                        }
                        Err(error) => d.refusal = Some(error),
                    }
                }
            }
            C::Gate(_) | C::AddGate | C::RemoveGate => {
                let browser = &mut self.session.workspace_mut().library;
                if let Some(d) = &mut browser.draft {
                    let index = if let C::Gate(i) = control {
                        Some(i)
                    } else {
                        None
                    };
                    match d.switch_gate(index, control == C::RemoveGate) {
                        Ok(()) => {
                            if let Some(i) = d.fields.iter().position(|f| {
                                f.key
                                    == if d.create || control == C::AddGate {
                                        "gate_name"
                                    } else {
                                        "gate_symbol"
                                    }
                            }) {
                                d.focused = i;
                                d.offset = i;
                                browser.focus = Some(C::Field(i));
                            }
                        }
                        Err(e) => d.refusal = Some(e),
                    }
                }
            }
            C::Field(index) => {
                if let Some(d) = &mut self.session.workspace_mut().library.draft {
                    d.focused = index.min(d.fields.len().saturating_sub(1));
                    d.offset = d.focused;
                }
            }
            C::Preview => self.preview_library_draft(),
            C::Commit => return self.commit_library_draft(),
            C::Cancel => {
                let origin = self.acquisition_placement_origin();
                let b = &mut self.session.workspace_mut().library;
                b.acquisition = None;
                self.library_acquisition_work.cancel();
                let b = &mut self.session.workspace_mut().library;
                b.draft = None;
                if let Some(database) = &mut b.database {
                    if let Some(kind) = database.creation_kind.take()
                        && let Some(index) =
                            KINDS.iter().position(|(candidate, _)| *candidate == kind)
                    {
                        b.kind = index;
                    }
                    database.draft_basis = None;
                    database.definition_preview = None;
                    database.dependency_roots.clear();
                }
                b.refusal = None;
                b.search_focus = false;
                if let Some(origin) = origin {
                    self.resume_library_placement(origin, None);
                }
                self.refresh_database_search();
            }
            C::Pad(_) | C::AddPad | C::RemovePad => {
                let index = if let C::Pad(i) = control {
                    self.session.workspace_mut().library.preview_pad = i;
                    Some(i)
                } else {
                    None
                };
                if let Some(d) = &mut self.session.workspace_mut().library.draft
                    && let Err(e) = d.switch_pad(index, control == C::RemovePad)
                {
                    d.refusal = Some(e);
                }
            }
            C::Terminal(_) | C::AddTerminal | C::RemoveTerminal => {
                let index = if let C::Terminal(i) = control {
                    Some(i)
                } else {
                    None
                };
                if let Some(d) = &mut self.session.workspace_mut().library.draft
                    && let Err(e) = d.switch_terminal(index, control == C::RemoveTerminal)
                {
                    d.refusal = Some(e);
                }
            }
            C::Pin(_)
            | C::AddPin
            | C::RemovePin
            | C::PinAlternate(_)
            | C::AddPinAlternate
            | C::RemovePinAlternate
            | C::Anchor(_)
            | C::AddAnchor
            | C::RemoveAnchor
            | C::ClearAnchorDesignator
            | C::Line(_)
            | C::AddLine
            | C::RemoveLine
            | C::Rect(_)
            | C::AddRect
            | C::RemoveRect
            | C::Text(_)
            | C::AddText
            | C::RemoveText
            | C::Circle(_)
            | C::Polygon(_)
            | C::AddCircle
            | C::RemoveCircle
            | C::Arc(_)
            | C::AddArc
            | C::RemoveArc
            | C::SymbolField(_)
            | C::AddSymbolField
            | C::RemoveSymbolField
            | C::ClearSymbolPrefix => self.activate_electrical(control),
        }
        self.invalidate_frame();
        true
    }
    pub(super) fn handle_library_key(&mut self, event: &winit::event::KeyEvent) -> bool {
        if self.library_configuration_input_available()
            && matches!(
                self.application_focus(),
                datum_gui_protocol::ApplicationFocus::Editor(_)
            )
        {
            if event.state == ElementState::Pressed && !self.component_configuration_field_focused()
            {
                let modifiers = self.modifiers;
                if text_input::focus_acquisition_search(
                    &mut self.session.workspace_mut().library,
                    &event.logical_key,
                    modifiers,
                ) {
                    self.invalidate_frame();
                    return true;
                }
            }
            if self.handle_shared_editor_key(event) {
                return true;
            }
        }
        self.handle_library_input(&event.logical_key, event.state)
    }
    /// Shared logical-key consumer, also exercised by programmatic App proof.
    pub(super) fn handle_library_input(&mut self, key: &Key, state: ElementState) -> bool {
        if !self.library_configuration_input_available()
            || !matches!(
                self.application_focus(),
                datum_gui_protocol::ApplicationFocus::Editor(_)
            )
            || state != ElementState::Pressed
            || self.modifiers.control_key()
            || self.modifiers.super_key()
        {
            return false;
        }
        if self.native_edit.pending() && !self.database_search_accepts_text() {
            return true;
        }
        if self.handle_component_picker_navigation(key) {
            return true;
        }
        if self.handle_shared_editor_input(key, state) {
            return true;
        }
        if self.handle_library_revision_navigation(key) {
            return true;
        }
        let focus = self.workspace().library.focus.clone();
        match key {
            Key::Named(NamedKey::Escape) => return self.activate_library(C::Cancel),
            Key::Named(NamedKey::Tab) => {
                let s = self.workspace();
                let mut controls = Vec::new();
                if let Some(a) = &s.library.acquisition {
                    if !a.component_picker && !a.bundled() {
                        controls.extend([C::AcquirePath, C::AcquireLoad]);
                    }
                    controls.push(C::AcquireSearch);
                    if !a.component_picker && a.placement_pane.is_some() && !a.is_native_part() {
                        controls.push(C::ProjectSymbols);
                    }
                    if a.preview.is_some()
                        && (!a.component_picker || a.picker_can_place(&s.library))
                    {
                        controls.push(C::AcquireImport);
                    }
                    controls.extend(
                        a.results()
                            .into_iter()
                            .skip(a.offset)
                            .take(4)
                            .map(C::AcquireResult),
                    );
                    if a.results().len() > 4 {
                        controls.extend([C::AcquirePage(false), C::AcquirePage(true)]);
                    }
                    if if a.component_picker {
                        a.unavailable_count() > 0
                    } else {
                        a.bundled() || a.is_native_part()
                    } {
                        controls.push(C::AcquireShowUnavailable);
                    }
                    controls.push(C::Cancel);
                } else if let Some(d) = &s.library.draft {
                    if d.kind == "footprints" {
                        controls.extend((0..d.pads.len()).map(C::Pad));
                        controls.extend([C::AddPad, C::RemovePad]);
                    }
                    if d.kind == "packages" && d.create {
                        controls.extend((0..d.terminals.len()).map(C::Terminal));
                        controls.extend([C::AddTerminal, C::RemoveTerminal]);
                    }
                    if d.kind == "units" {
                        controls.extend((0..d.electrical.pins.len()).map(C::Pin));
                        controls.push(C::AddPin);
                        if d.create || d.electrical.pin_id.is_some() {
                            controls.push(C::RemovePin);
                        }
                        if let Some(metadata) = d.selected_pin_metadata() {
                            controls.extend(metadata.controls());
                        }
                    }
                    if d.kind == "symbols" {
                        controls.extend((0..d.electrical.anchors.len()).map(C::Anchor));
                        controls.push(C::AddAnchor);
                        if d.create || d.electrical.new_anchor || d.electrical.anchor_id.is_some() {
                            controls.push(C::RemoveAnchor);
                        }
                        if d.has_anchor_designator_control() {
                            controls.push(C::ClearAnchorDesignator);
                        }
                    }
                    if d.kind == "symbols" && !d.create {
                        controls.extend(d.electrical.graphics.controls());
                        controls.extend(d.electrical.symbol_fields.controls());
                    }
                    if d.kind == "entities" {
                        controls.extend((0..d.entity.gates.len()).map(C::Gate));
                        controls.push(C::AddGate);
                        controls.push(C::RemoveGate);
                    }
                    if d.kind == "pin_pad_maps" {
                        controls.extend((0..d.pin_pad_map.pads.len()).map(C::MappingPad));
                        controls.push(C::UnmapPad);
                    }
                    controls.extend((0..d.fields.len()).map(C::Field));
                    if let Some(raw) = &d.preview {
                        controls.extend(
                            (0..raw
                                .get("pads")
                                .and_then(|p| p.as_object())
                                .map_or(0, |p| p.len()))
                                .map(C::PreviewPad),
                        );
                    }
                    if matches!(d.kind.as_str(), "footprints" | "padstacks")
                        || d.refusal.as_ref().or(s.library.refusal.as_ref()).is_some()
                    {
                        controls.push(C::Notice);
                    }
                    controls.extend([C::Preview, C::Commit, C::Cancel]);
                    if s.library.database.is_some() {
                        controls.extend(
                            (0..d.fields.len())
                                .filter(|i| d.dependency_kind(*i).is_some())
                                .map(C::ChooseDependency),
                        );
                    }
                } else {
                    if s.library.database.is_some() {
                        controls.extend([
                            C::DatabasePath,
                            C::DatabaseOpen,
                            C::ProjectPool,
                            C::DatabaseHistory,
                            C::DatabaseHistoryPage(false),
                            C::DatabaseHistoryPage(true),
                        ]);
                        if s.library
                            .database
                            .as_ref()
                            .is_some_and(|database| database.creation_kind.is_some())
                        {
                            controls.push(C::Cancel);
                        }
                    } else {
                        controls.push(C::Database);
                    }
                    controls.extend(
                        s.library
                            .revision_entry_controls(&s.selection)
                            .into_iter()
                            .map(|(_, control)| C::Revision(control)),
                    );
                    controls.extend([C::BrowseBundled, C::Acquire]);
                    if s.library.resolution.is_some() {
                        controls.push(C::Cancel);
                    }
                    controls.extend((0..KINDS.len()).map(C::Kind));
                    controls.push(C::Search);
                    controls.extend(s.library.results().into_iter().map(C::Result));
                    if LibraryDraft::can_create(KINDS[s.library.kind].0) {
                        controls.push(C::New);
                    }
                    if s.library
                        .selected(&s.selection)
                        .is_some_and(|e| e.editable())
                    {
                        controls.push(C::Edit);
                    }
                    if let Some(entry) = s.library.selected(&s.selection) {
                        for (i, link) in s.library.links(entry).into_iter().enumerate() {
                            if link.targets.len() == 1 {
                                let control = C::Relationship(i);
                                if !controls.contains(&control) {
                                    controls.push(control);
                                }
                            }
                        }
                    }
                    if let Some(e) = s
                        .library
                        .selected(&s.selection)
                        .filter(|e| matches!(e.kind.as_str(), "footprints" | "padstacks"))
                    {
                        controls.extend(
                            (0..e
                                .raw
                                .get("pads")
                                .and_then(|p| p.as_object())
                                .map_or(0, |p| p.len()))
                                .map(C::PreviewPad),
                        );
                    }
                    if s.library
                        .selected(&s.selection)
                        .is_some_and(|e| matches!(e.kind.as_str(), "footprints" | "padstacks"))
                    {
                        controls.push(C::Notice);
                    }
                    controls.extend([C::DetailPage(false), C::DetailPage(true)]);
                }
                let n = controls.len();
                if n == 0 {
                    return true;
                }
                let index = focus
                    .as_ref()
                    .and_then(|f| controls.iter().position(|c| c == f));
                let next = index.map_or(0, |i| {
                    if self.modifiers.shift_key() {
                        (i + n - 1) % n
                    } else {
                        (i + 1) % n
                    }
                });
                let control = controls[next].clone();
                let selection = self.workspace().selection.clone();
                let b = &mut self.session.workspace_mut().library;
                if let C::Field(i) = control
                    && let Some(d) = &mut b.draft
                {
                    d.focused = i;
                    d.offset = i;
                }
                if let C::Result(i) = control {
                    if let Some(p) = b.results().iter().position(|j| *j == i) {
                        b.result_offset = p.saturating_sub(2);
                    }
                    if let Some(entry) = b.selected(&selection)
                        && let Some(position) = b
                            .links(entry)
                            .iter()
                            .position(|link| link.targets.as_slice() == [i])
                    {
                        b.detail_offset = position;
                    }
                }
                b.search_focus = control == C::Search;
                b.focus = Some(control);
                b.reveal_focus = true;
            }
            Key::Named(NamedKey::Enter) => {
                if matches!(focus, Some(C::AcquireSearch))
                    && self
                        .workspace()
                        .library
                        .acquisition
                        .as_ref()
                        .is_some_and(|a| a.placement_pane.is_some())
                {
                    return self.confirm_acquisition_search();
                }
                if let Some(control) = focus {
                    return self.activate_library(control);
                }
            }
            Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowRight) => {
                if matches!(focus, Some(C::Field(_)))
                    && let Some(d) = &mut self.session.workspace_mut().library.draft
                {
                    d.cycle(matches!(key, Key::Named(NamedKey::ArrowRight)));
                }
            }
            Key::Named(NamedKey::Backspace | NamedKey::Space) | Key::Character(_) => {
                if !text_input::apply(&mut self.session.workspace_mut().library, key) {
                    return false;
                }
                if matches!(focus, Some(C::Search)) {
                    self.refresh_database_search();
                }
            }
            _ => return false,
        }
        self.invalidate_frame();
        true
    }
}

// Compatibility scenes have no document bindings; absence is not vacancy there.
fn unbound_schematic_pane(
    state: &datum_gui_protocol::ReviewWorkspaceState,
) -> Option<datum_gui_protocol::PaneId> {
    state.schematic_documents.project?;
    state.ui.layout.leaves().into_iter().find(|id| {
        state.ui.layout.content_for(*id) == Some(PaneContent::Schematic)
            && !state.schematic_documents.panes.contains_key(id)
    })
}

#[cfg(test)]
#[path = "runtime_library_layout_tests.rs"]
mod layout_tests;
