//! Renderer projection checks using the shipped resistor, not a fabricated Part.
//! Ordinary entry, canonical placement and history require the real GUI workflow.
use super::*;
use datum_gui_protocol::library_browser::acquisition::{
    AcquisitionSource, ComponentPickerResultKind, LibraryAcquisition, LibraryAcquisitionPreview,
    catalog,
};

fn selected_shipped_resistor() -> ReviewWorkspaceState {
    let mut state = ReviewWorkspaceState::unopened();
    let mut a = LibraryAcquisition::begin(String::new(), None);
    a.source = AcquisitionSource::BundledSymbols;
    a.component_picker = true;
    a.loaded = true;
    a.sources = catalog::bundled().unwrap().symbols;
    a.names = a
        .sources
        .iter()
        .map(|source| source.label.clone())
        .collect();
    a.search = "resistor".into();
    a.search_editor = datum_gui_protocol::single_line_editor::SingleLineEditor::at_end(&a.search);
    let source = &a.sources[a.results()[0]];
    assert_eq!(source.label, "Device:R");
    assert_eq!(
        a.picker_result_kind(source),
        ComponentPickerResultKind::Symbol
    );
    let real = eda_engine::import::library_bundle::preview(&source.path, &source.name).unwrap();
    assert_eq!(
        real.symbol.uuid.to_string(),
        "24b67160-a450-51f1-971e-a1499e1fca69"
    );
    assert_eq!(
        real.unit.uuid.to_string(),
        "0920a831-9ab8-5249-b627-47f55cae198b"
    );
    a.selected = Some(source.name.clone());
    a.selected_source = Some(source.path.clone());
    a.preview = Some(LibraryAcquisitionPreview::from_converted_symbol(real).unwrap());
    assert_eq!(a.request().unwrap().source_format, "datum_bundle");
    state.library.focus = Some(C::AcquireSearch);
    state.library.acquisition = Some(a);
    state
}

fn component_profile_review() -> ReviewWorkspaceState {
    use datum_gui_protocol::library_browser::{
        LibraryBrowser, revision_workflow::LibraryRevisionWorkflow,
    };
    use eda_engine::api::native_write::genesis::{GenesisSpec, bootstrap_native_project};
    use eda_engine::substrate::ProjectResolver;
    let root =
        std::env::temp_dir().join(format!("datum-component-review-{}", uuid::Uuid::new_v4()));
    bootstrap_native_project(
        &root,
        GenesisSpec {
            project_name: "Component review".into(),
            existing_ids: None,
        },
    )
    .unwrap();
    let model = ProjectResolver::new(&root).resolve().unwrap();
    use datum_gui_protocol::LibraryJsonValue as Value;
    let object = |fields: Vec<(&str, Value)>| {
        Value::Object(fields.into_iter().map(|(k, v)| (k.into(), v)).collect())
    };
    let project = Value::from(model.project.project_id.to_string());
    let revision = Value::from(model.model_revision.0.clone());
    let description = object(vec![
        ("project_id", project.clone()),
        ("model_revision", revision.clone()),
        (
            "transaction_tip",
            eda_engine::revision::transaction_tip(&model.journal)
                .map_or(Value::Null, |tip| Value::from(tip.to_string())),
        ),
        (
            "library",
            object(vec![
                ("project_id", project),
                ("model_revision", revision),
                ("managed", Value::Bool(false)),
                ("available_assets", Value::Array(vec![])),
            ]),
        ),
    ]);
    let mut browser = LibraryBrowser::capture(std::sync::Arc::new(model));
    browser.set_revision_inspection(description).unwrap();
    browser.revision_workflow =
        Some(LibraryRevisionWorkflow::adopt_profile(&browser, &root).unwrap());
    let mut state = selected_shipped_resistor();
    browser.sql_acquisition_after_review = state.library.acquisition.take();
    state.library = browser;
    std::fs::remove_dir_all(root).unwrap();
    state
}

#[test]
fn component_review_keeps_existing_qualified_actions_inside_the_shared_form() {
    use datum_gui_protocol::library_browser::revision_workflow::RevisionControl as R;
    let state = component_profile_review();
    for (width, height) in [(900, 700), (560, 600)] {
        let layout = PreparedScene::native_dialog_layout(width, height, 1.);
        let (mut quads, mut text, mut hits) = (vec![], vec![], vec![]);
        crate::side_panels::library_surface::render_component_picker(
            &state, &layout, &mut quads, &mut text, &mut hits,
        );
        let review = state.library.revision_workflow.as_ref().unwrap();
        for control in review.review_controls() {
            let hit = hits
                .iter()
                .find(|hit| hit.target == HitTarget::Library(C::Revision(control)))
                .unwrap();
            assert!(hit.rect.x >= 0. && hit.rect.x + hit.rect.width <= width as f32);
            assert!(hit.rect.y >= 0. && hit.rect.y + hit.rect.height <= height as f32);
        }
        assert!(hits.iter().any(|hit| matches!(
            hit.target,
            HitTarget::Library(C::Revision(R::Preview { .. }))
        )));
        assert!(
            hits.iter()
                .any(|hit| matches!(hit.target, HitTarget::Library(C::Revision(R::Cancel(_)))))
        );
        assert!(
            !hits
                .iter()
                .any(|hit| hit.target == HitTarget::Library(C::AcquireImport))
        );
        assert!(
            text.iter()
                .any(|run| run.text == "Review project library format")
        );
    }
}

#[test]
fn unrelated_or_retired_revision_review_cannot_claim_the_component_form() {
    use datum_gui_protocol::library_browser::acquisition::sql::SqlAcquisition;
    use datum_gui_protocol::library_browser::component_resolution::configuration::ComponentConfiguration;
    let mut state = component_profile_review();
    assert!(state.library.component_review_acquisition().is_some());
    let mut picker = state.library.sql_acquisition_after_review.take().unwrap();
    let mut configuration = ComponentConfiguration::begin(
        picker.preview.clone().unwrap(),
        None,
        "R1".into(),
        "10k".into(),
    )
    .unwrap();
    configuration.picker = Some(picker.clone());
    picker.component_picker = false;
    state.library.sql_acquisition_after_review = Some(picker.clone());
    assert!(state.library.component_review_acquisition().is_none());
    let mut sql = SqlAcquisition::new("library.sqlite".into(), vec!["Footprint".into()]);
    sql.configuration = Some(Box::new(configuration));
    picker.sql = Some(sql);
    state.library.sql_acquisition_after_review = Some(picker);
    assert!(state.library.component_review_acquisition().is_some());
    state.library.revision_workflow = None;
    assert!(state.library.component_review_acquisition().is_none());
}

#[test]
fn real_symbol_preview_discloses_kind_and_keeps_search_and_footer_reachable() {
    let mut state = selected_shipped_resistor();
    for (width, height) in [(1344, 806), (560, 720)] {
        state.library.acquisition.as_mut().unwrap().loading = false;
        let layout = PreparedScene::native_dialog_layout(width, height, 1.);
        let mut quads = vec![];
        let mut text = vec![];
        let mut hits = vec![];
        render(&state, &layout, &mut quads, &mut text, &mut hits);
        for control in [C::Cancel, C::AcquireSearch] {
            let hit = hits
                .iter()
                .find(|h| h.target == HitTarget::Library(control.clone()))
                .unwrap();
            assert!(hit.rect.y >= 0. && hit.rect.y + hit.rect.height <= height as f32);
            assert!(hit.rect.x >= 0. && hit.rect.x + hit.rect.width <= width as f32);
        }
        assert!(!hits.iter().any(|h| matches!(
            h.target,
            HitTarget::Library(C::AcquirePath | C::AcquireLoad | C::AcquirePage(_))
        )));
        // An unconfigured Symbol cannot place a complete physical component.
        assert!(
            !hits
                .iter()
                .any(|h| h.target == HitTarget::Library(C::AcquireImport))
        );
        assert!(text.iter().any(|run| (run.text.contains("SCHEMATIC ONLY")
            || run.text.contains("Symbol · schematic only"))
            && run.size == 16.));
        let kind = text
            .iter()
            .find(|run| run.text == "Symbol — SCHEMATIC ONLY")
            .unwrap();
        let visible = kind.clip_bounds.unwrap();
        assert!(kind.y >= visible.y && kind.y + kind.size <= visible.y + visible.height);
        let list = hits
            .iter()
            .find(|h| matches!(h.target, HitTarget::Library(C::Scroll { .. })))
            .unwrap()
            .rect;
        let row_runs: Vec<_> = text
            .iter()
            .filter(|run| {
                run.x >= list.x
                    && run.x < list.x + list.width
                    && run.y >= list.y
                    && run.y < list.y + list.height
            })
            .collect();
        for run in row_runs {
            let available = run.layout_size.unwrap().0;
            assert!(
                measured_text_run_width_px(&run.text, run.size, run.face).unwrap() <= available
            );
        }
        if width == 1344 {
            assert!(kind.x >= list.x + list.width);
            assert!(
                hits.iter()
                    .filter(|h| matches!(h.target, HitTarget::Library(C::AcquireResult(_))))
                    .count()
                    > 4
            );
        } else {
            assert!(kind.y >= list.y + list.height);
        }
        assert!(
            !text
                .iter()
                .any(|run| run.text.contains("Adopt into project library"))
        );
        if width == 560 {
            assert!(
                hits.iter()
                    .any(|h| matches!(h.target, HitTarget::Library(C::Scroll { content, height, .. }) if content > height))
            );
        }
        state.library.acquisition.as_mut().unwrap().loading = true;
        hits.clear();
        quads.clear();
        text.clear();
        render(&state, &layout, &mut quads, &mut text, &mut hits);
        assert!(
            !hits
                .iter()
                .any(|h| h.target == HitTarget::Library(C::AcquireImport))
        );
        assert!(
            hits.iter()
                .any(|h| h.target == HitTarget::Library(C::Cancel))
        );
        state.library.acquisition.as_mut().unwrap().loading = false;
    }
}

#[test]
fn real_filtered_list_reaches_its_last_row_without_moving_selected_preview() {
    let mut state = selected_shipped_resistor();
    let last = *state
        .library
        .acquisition
        .as_ref()
        .unwrap()
        .results()
        .last()
        .unwrap();
    state.library.scroll_offset = usize::MAX;
    state.library.reveal_focus = false;
    let layout = PreparedScene::native_dialog_layout(1344, 806, 1.);
    let (mut quads, mut text, mut hits) = (vec![], vec![], vec![]);
    render(&state, &layout, &mut quads, &mut text, &mut hits);
    assert!(
        hits.iter()
            .any(|h| h.target == HitTarget::Library(C::AcquireResult(last)))
    );
    assert!(text.iter().any(|t| t.text == "Symbol — SCHEMATIC ONLY"));
    assert!(
        !hits
            .iter()
            .any(|h| h.target == HitTarget::Library(C::AcquireImport))
    );
    assert!(
        hits.iter()
            .any(|h| h.target == HitTarget::Library(C::Cancel))
    );
}

/// A focused preview control's ring must stay inside its own cell.
///
/// The seven preview controls ABUT - each cell's right edge is the next
/// cell's left edge - and the shared focus ring stands 2px clear of the box
/// and is 2px wide, so it needs 4px outside the box on each flank. Painted at
/// full cell width the ring would reach into the neighbouring cells, and
/// because a box fills its whole rect opaquely before insetting, the next
/// control's box would overpaint the previous ring's right flank: the focused
/// control would show a three-sided mark plus a stray band inside its
/// left-hand neighbour. This measures the emitted quads rather than the
/// layout arithmetic, so the assertion fails if the clearance is ever removed.
#[test]
fn a_focused_preview_button_rings_inside_its_own_cell() {
    use datum_gui_protocol::library_browser::component_resolution::configuration::{
        ComponentConfiguration, ConfigurationControl as F, PreviewAction as A,
    };
    let mut state = selected_shipped_resistor();
    let configuration = ComponentConfiguration::begin(
        state
            .library
            .acquisition
            .as_ref()
            .unwrap()
            .preview
            .clone()
            .unwrap(),
        None,
        "R1".into(),
        "10k".into(),
    )
    .unwrap();
    state.library.configuration = Some(configuration);
    state.library.focus = Some(C::Configure(F::Preview(false, A::Fit)));

    let layout = PreparedScene::native_dialog_layout(1344, 806, 1.);
    let (mut quads, mut text, mut hits) = (vec![], vec![], vec![]);
    render(&state, &layout, &mut quads, &mut text, &mut hits);

    let cell = hits
        .iter()
        .find(|h| h.target == HitTarget::Library(C::Configure(F::Preview(false, A::Fit))))
        .expect("the focused preview control is reachable")
        .rect;
    let neighbours: Vec<_> = hits
        .iter()
        .filter(|h| {
            matches!(
                h.target,
                HitTarget::Library(C::Configure(F::Preview(false, _)))
            )
        })
        .map(|h| h.rect)
        .filter(|r| r.x != cell.x)
        .collect();
    assert!(
        !neighbours.is_empty(),
        "the row has more than one control, so occlusion is possible"
    );

    let ring: Vec<_> = quads
        .iter()
        .filter(|q| q.color == design_tokens::chrome::STATUS_INFO)
        .map(|q| {
            let xs = q.points.iter().map(|p| p.0);
            let ys = q.points.iter().map(|p| p.1);
            (
                xs.clone().fold(f32::MAX, f32::min),
                ys.clone().fold(f32::MAX, f32::min),
                xs.fold(f32::MIN, f32::max),
                ys.fold(f32::MIN, f32::max),
            )
        })
        .filter(|(x0, y0, x1, y1)| {
            *x1 >= cell.x - 8.
                && *x0 <= cell.x + cell.width + 8.
                && *y1 >= cell.y - 8.
                && *y0 <= cell.y + cell.height + 8.
        })
        .collect();
    // BOTH FLANKS. `A::Fit` is the third of seven controls, so it has a
    // neighbour on each side and the right flank - the one a later box would
    // have overpainted - is exercised as well as the left. Requiring a band
    // on each side proves the ring was not merely clipped away to satisfy
    // containment.
    let centre_row = cell.y + cell.height / 2.;
    let on_row = |(_, y0, _, y1): &(f32, f32, f32, f32)| *y0 <= centre_row && *y1 >= centre_row;
    let left = ring
        .iter()
        .any(|q| on_row(q) && q.2 <= cell.x + cell.width / 2.);
    let right = ring
        .iter()
        .any(|q| on_row(q) && q.0 >= cell.x + cell.width / 2.);
    assert!(
        left && right,
        "the focused control rings down BOTH flanks of its centre line \
         (left={left}, right={right}); the right flank is the one a \
         neighbouring box would overpaint without the clearance"
    );
    for (x0, _, x1, _) in &ring {
        assert!(
            *x0 >= cell.x - 0.5 && *x1 <= cell.x + cell.width + 0.5,
            "the ring stays inside its own cell (x{x0}..{x1}) rather than \
             reaching into a neighbour; cell spans x{}..{}",
            cell.x,
            cell.x + cell.width
        );
    }
}

#[test]
fn real_symbol_details_scroll_independently_of_list_and_fixed_identity() {
    let mut state = selected_shipped_resistor();
    let first = state.library.acquisition.as_ref().unwrap().results()[0];
    let layout = PreparedScene::native_dialog_layout(560, 540, 1.);
    let (mut quads, mut text, mut hits) = (vec![], vec![], vec![]);
    render(&state, &layout, &mut quads, &mut text, &mut hits);
    let identity = text.iter().rfind(|t| t.text == "Device:R").unwrap();
    let fixed = (identity.x, identity.y);
    let kind_y = text
        .iter()
        .find(|t| t.text == "Symbol — SCHEMATIC ONLY")
        .unwrap()
        .y;
    state
        .library
        .acquisition
        .as_mut()
        .unwrap()
        .preview_scroll_offset = usize::MAX;
    quads.clear();
    text.clear();
    hits.clear();
    render(&state, &layout, &mut quads, &mut text, &mut hits);
    let identity = text.iter().rfind(|t| t.text == "Device:R").unwrap();
    assert_eq!(fixed, (identity.x, identity.y));
    assert_eq!(
        kind_y,
        text.iter()
            .find(|t| t.text == "Symbol — SCHEMATIC ONLY")
            .unwrap()
            .y
    );
    assert!(
        hits.iter()
            .any(|h| h.target == HitTarget::Library(C::AcquireResult(first)))
    );
    assert!(hits.iter().any(|h| matches!(h.target,
        HitTarget::Library(C::AcquirePreviewScroll { offset, .. }) if offset > 0)));
    assert!(
        hits.iter()
            .any(|h| matches!(h.target, HitTarget::Library(C::Scroll { offset: 0, .. })))
    );
}

#[test]
fn configured_previews_keep_inspection_visible_while_fields_scroll() {
    use datum_gui_protocol::library_browser::component_resolution::configuration::{
        ComponentConfiguration, ConfigurationControl as F,
    };
    let mut state = selected_shipped_resistor();
    let mut configuration = ComponentConfiguration::begin(
        state
            .library
            .acquisition
            .as_ref()
            .unwrap()
            .preview
            .clone()
            .unwrap(),
        None,
        "R1".into(),
        "10k".into(),
    )
    .unwrap();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../test-harness/testdata/library/native_authored_baseline_v1");
    let model = eda_engine::substrate::ProjectResolver::new(&root)
        .resolve()
        .unwrap();
    let browser =
        datum_gui_protocol::library_browser::LibraryBrowser::capture(std::sync::Arc::new(model));
    let entry = |kind: &str| {
        browser
            .entries
            .iter()
            .find(|e| e.kind == kind)
            .unwrap()
            .raw
            .clone()
    };
    let mut preview = configuration.symbol_preview.clone();
    preview.footprint = Some(
        datum_gui_protocol::library_browser::acquisition::FootprintAcquisitionPreview {
            package: entry("packages"),
            footprint: entry("footprints"),
            padstacks: browser
                .entries
                .iter()
                .filter(|e| e.kind == "padstacks")
                .map(|e| e.raw.clone())
                .collect(),
        },
    );
    configuration.footprint_preview = Some(preview);
    state.library.configuration = Some(configuration);
    state.library.reveal_focus = false;
    for (width, height) in [(1000, 760), (520, 540)] {
        let layout = PreparedScene::native_dialog_layout(width, height, 1.);
        let mut areas = Vec::new();
        for offset in [0, usize::MAX] {
            state
                .library
                .acquisition
                .as_mut()
                .unwrap()
                .preview_scroll_offset = offset;
            let (mut quads, mut text, mut hits) = (vec![], vec![], vec![]);
            render(&state, &layout, &mut quads, &mut text, &mut hits);
            let surfaces: Vec<_> = hits
                .iter()
                .filter_map(|h| match h.target {
                    HitTarget::Library(C::Configure(F::PreviewSurface(physical, _))) => {
                        Some((physical, h.rect))
                    }
                    _ => None,
                })
                .collect();
            assert_eq!(surfaces.len(), 2);
            for (_, rect) in &surfaces {
                assert!(rect.height > 20. && rect.width > 100.);
            }
            assert!(text.iter().any(|t| t.text == "Fit"));
            assert!(
                hits.iter()
                    .any(|h| h.target == HitTarget::Library(C::Cancel))
            );
            areas.push(surfaces);
        }
        assert_eq!(
            areas[0], areas[1],
            "Inspection must not move with mapping fields"
        );
    }
}

#[test]
fn real_npn_mapping_labels_keep_both_electrical_names_and_source_numbers() {
    use datum_gui_protocol::library_browser::component_resolution::configuration::ComponentConfiguration;
    let source = catalog::bundled()
        .unwrap()
        .symbols
        .into_iter()
        .find(|s| s.label.ends_with(":NPN"))
        .unwrap();
    let real = eda_engine::import::library_bundle::preview(&source.path, &source.name).unwrap();
    let configuration = ComponentConfiguration::begin(
        LibraryAcquisitionPreview::from_converted_symbol(real).unwrap(),
        None,
        "Q1".into(),
        "NPN".into(),
    )
    .unwrap();
    let unit = configuration.unit().unwrap();
    for pin in unit.pins.values() {
        let label = configuration.pin_label(pin.uuid);
        assert!(
            label.contains(&pin.name),
            "actual electrical name must remain visible: {label}"
        );
        let symbol = configuration.symbol().unwrap();
        for anchor in symbol.pin_anchors.iter().filter(|a| a.pin == pin.uuid) {
            if let Some(number) = &anchor.number {
                assert!(label.contains(number));
            }
        }
    }
}

/// The picker's buttons are the SHARED box, so the keyboard-focus mark is the
/// ring that stands clear of the edge — not the flush 1px magenta border the
/// local copies drew. Measured against the Cancel button's own hit rect, which
/// is the designer's target, so the geometry asserted here is the geometry a
/// pointer and the eye both address.
#[test]
fn real_picker_buttons_take_the_shared_focus_ring_and_drop_the_flush_magenta_mark() {
    fn bbox(quad: &Quad) -> (f32, f32, f32, f32) {
        let xs = quad.points.iter().map(|p| p.0);
        let ys = quad.points.iter().map(|p| p.1);
        (
            xs.clone().fold(f32::MAX, f32::min),
            ys.clone().fold(f32::MAX, f32::min),
            xs.fold(f32::MIN, f32::max),
            ys.fold(f32::MIN, f32::max),
        )
    }
    fn overlaps(quad: &Quad, rect: RectPx, grow: f32) -> bool {
        let (x0, y0, x1, y1) = bbox(quad);
        x1 > rect.x - grow
            && x0 < rect.x + rect.width + grow
            && y1 > rect.y - grow
            && y0 < rect.y + rect.height + grow
    }
    fn within(quad: &Quad, rect: RectPx, grow: f32) -> bool {
        let (x0, y0, x1, y1) = bbox(quad);
        x0 >= rect.x - grow
            && y0 >= rect.y - grow
            && x1 <= rect.x + rect.width + grow
            && y1 <= rect.y + rect.height + grow
    }

    let mut state = selected_shipped_resistor();
    state.library.focus = Some(C::Cancel);
    let layout = PreparedScene::native_dialog_layout(1344, 806, 1.);
    let (mut quads, mut text, mut hits) = (vec![], vec![], vec![]);
    render(&state, &layout, &mut quads, &mut text, &mut hits);
    let cancel = hits
        .iter()
        .find(|h| h.target == HitTarget::Library(C::Cancel))
        .expect("Cancel is reachable")
        .rect;

    // The gap is measured on a SCANLINE through the control's vertical centre,
    // which is how the landed focus-ring evidence was measured, and it is the
    // only place the measurement is meaningful. The 2px gap is a perpendicular
    // offset from the control's OUTLINE, not from its bounding rect, and at a
    // rounded corner those are different things: the ring's inner contour is a
    // radius-7 arc centred 5px inside the corner, so it passes within about
    // 0.05px of the bounding rect's corner POINT while still holding a true
    // 2px offset from the rounded edge beside it. A whole-rect assertion
    // therefore fails on correct geometry - as this test's first version did.
    let row = cancel.y + cancel.height / 2.;
    let on_row = |q: &Quad| {
        let (_, y0, _, y1) = bbox(q);
        y0 <= row && y1 >= row
    };
    let ring: Vec<_> = quads
        .iter()
        .filter(|q| {
            q.color == design_tokens::chrome::STATUS_INFO && overlaps(q, cancel, 8.) && on_row(q)
        })
        .collect();
    assert!(
        ring.len() >= 2,
        "a focused shared button paints the ring down both flanks of its centre line"
    );
    for quad in &ring {
        let (x0, _, x1, _) = bbox(quad);
        let left = x1 <= cancel.x - 1.9;
        let right = x0 >= cancel.x + cancel.width + 1.9;
        assert!(
            left || right,
            "the annular gap stays unpainted: ring spans x{x0}..{x1} but the \
             control's edges are at x{} and x{}",
            cancel.x,
            cancel.x + cancel.width
        );
    }
    assert!(
        ring.iter().all(|q| within(q, cancel, 4.5)),
        "the ring stays inside the 2px gap plus 2px weight it declares"
    );

    // The retired local mark: a flush 1px ACCENT border hugging the rect.
    assert!(
        !quads
            .iter()
            .any(|q| q.color == design_tokens::chrome::ACCENT && overlaps(q, cancel, 1.)),
        "no flush magenta focus border survives on a picker button"
    );

    // Unfocused, the same button carries no ring at all — the no-change control.
    state.library.focus = Some(C::AcquireSearch);
    quads.clear();
    text.clear();
    hits.clear();
    render(&state, &layout, &mut quads, &mut text, &mut hits);
    assert!(
        !quads
            .iter()
            .any(|q| q.color == design_tokens::chrome::STATUS_INFO && overlaps(q, cancel, 8.)),
        "an unfocused button paints no ring"
    );
}
