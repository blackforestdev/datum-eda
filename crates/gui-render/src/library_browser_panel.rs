//! Browser navigation, source acquisition and named results in the shared Library pane.
use super::*;

pub(super) fn render(p: &mut Painter<'_>) {
    super::revision_panel::actions(p);
    let state = p.state;
    let rect = p.rect;
    if let Some(database) = &state.library.database {
        p.line("Library database");
        p.line("Undo / Redo applies to this library");
        super::acquisition_panel::field(p, &database.path, database.path_editor, C::DatabasePath);
        p.button("Open / refresh library", C::DatabaseOpen);
        p.button("Project pool", C::ProjectPool);
        if let Some(draft) = &database.dependency_draft {
            let label = database
                .dependency_field
                .and_then(|i| draft.fields.get(i))
                .map_or("library dependency", |field| field.label);
            p.line(&format!("Choose {label}"));
            p.button("Return to draft", C::Cancel);
        }
        if let Some(kind) = &database.creation_kind {
            p.line(if kind == "symbols" {
                "Choose a Unit for the new Symbol"
            } else {
                "Choose a Package for the new Footprint"
            });
            p.button("Cancel creation", C::Cancel);
        }
        if database.loading {
            p.line("Loading library…");
        }
    } else {
        p.line("Project pool · source identity / revision remain separate");
        p.button("Library database…", C::Database);
    }
    p.button("Browse shipped symbols", C::BrowseBundled);
    p.button(
        if KINDS
            .get(state.library.kind)
            .is_some_and(|(kind, _)| *kind == "parts")
        {
            "Acquire reusable native Part"
        } else if KINDS
            .get(state.library.kind)
            .is_some_and(|(kind, _)| matches!(*kind, "footprints" | "packages" | "padstacks"))
        {
            "Acquire local KiCad footprint"
        } else {
            "Acquire local KiCad symbol"
        },
        C::Acquire,
    );
    let cell = (rect.width - 12.) / 4.;
    let row_height = KINDS
        .iter()
        .map(|(_, label)| {
            crate::text_metrics::measured_text_run_height_px(
                label,
                (cell - 9.).max(1.),
                11.,
                TextFace::Ui,
            )
            .unwrap_or(16.)
                + 12.
        })
        .fold(25., f32::max)
        + 4.;
    for (i, (_, label)) in KINDS.iter().enumerate() {
        let r = RectPx {
            x: rect.x + 6. + (i % 4) as f32 * cell,
            y: p.y + (i / 4) as f32 * row_height,
            width: (cell - 3.).max(0.),
            height: row_height - 4.,
        };
        p.quads.push(Quad::from_rect(
            r,
            if state.library.kind == i {
                design_tokens::chrome::SURFACE_03
            } else {
                design_tokens::chrome::SURFACE_02
            },
        ));
        if state.library.focus == Some(C::Kind(i)) {
            push_rect_border(p.quads, r, TEXT_ACCENT, 1.);
        }
        draw_text_clipped(
            label,
            r.x + 3.,
            r.y + 6.,
            11.,
            TEXT_PRIMARY,
            TextFace::Ui,
            r,
            p.text,
        );
        p.text.last_mut().unwrap().layout_size = Some(((r.width - 6.).max(1.), r.height - 12.));
        p.hits.push(HitRegion {
            target: HitTarget::Library(C::Kind(i)),
            rect: r,
        });
    }
    p.y += row_height * KINDS.len().div_ceil(4) as f32;
    p.line("Search");
    acquisition_panel::field(
        p,
        &state.library.search,
        state.library.search_editor,
        C::Search,
    );
    let results = state.library.results();
    p.line(&format!(
        "{} named {} results",
        results.len(),
        KINDS[state.library.kind].1
    ));
    for &i in results.iter().skip(state.library.result_offset).take(3) {
        let e = &state.library.entries[i];
        p.button(
            &format!(
                "{}{}",
                e.name,
                if e.warning.is_some() {
                    " · inspection only"
                } else {
                    ""
                }
            ),
            C::Result(i),
        );
    }
    if results.len() > 3
        || state
            .library
            .database
            .as_ref()
            .is_some_and(|d| d.offset > 0 || d.next_offset.is_some())
    {
        p.button("Previous results", C::ResultsPage(false));
        p.button("Next results", C::ResultsPage(true));
    }
    if LibraryDraft::can_create(KINDS[state.library.kind].0) {
        p.button(
            &format!(
                "Create {} · {}",
                KINDS[state.library.kind].1,
                if state.library.database.is_some() {
                    "library"
                } else {
                    "target pool"
                }
            ),
            C::New,
        );
    }
    if let Some(database) = &state.library.database
        && state.library.selected(&state.selection).is_some()
    {
        p.button("Library revision history", C::DatabaseHistory);
        if let Some(history) = &database.history {
            if let Some(revisions) = history["revisions"].as_array() {
                for revision in revisions {
                    if let Some(summary) = revision["purpose"].as_str() {
                        p.line(summary);
                    }
                    if let Some(changed_at) = revision["changed_at"].as_str() {
                        p.line(changed_at);
                    }
                    if let Some(note) = revision["revision_note"].as_str() {
                        p.line(note);
                    }
                    let label = revision["revision_label"].as_str().unwrap_or("Revision");
                    let digest = revision["revision_id"].as_str().unwrap_or("Unavailable");
                    p.line(&format!("{label} {digest}"));
                }
            }
            if database.history_offset > 0 {
                p.button("Previous revisions", C::DatabaseHistoryPage(false));
            }
            if history["next_offset"].as_u64().is_some() {
                p.button("Next revisions", C::DatabaseHistoryPage(true));
            }
        }
    }
    if let Some(refusal) = &state.library.refusal {
        p.line(refusal);
    }
}
