//! Read-only library source and draft inspection; never Project action authority.
use super::*;

pub(crate) fn render(
    state: &ReviewWorkspaceState,
    rect: RectPx,
    quads: &mut Vec<Quad>,
    text: &mut Vec<TextRun>,
) {
    let mut hits = Vec::new();
    let mut p = Painter {
        rect,
        y: rect.y + UI_CARD_DIVIDER_Y + 8.,
        unbounded: false,
        state,
        quads,
        text,
        hits: &mut hits,
    };
    p.line("Library source");
    if state.library.acquisition.is_some() {
        acquisition_panel::inspector(&mut p);
        return;
    }
    if let Some(d) = &state.library.draft {
        let scope = match state.library.database.as_ref() {
            None => "Project pool",
            Some(database) if database.draft_basis.is_some() => "Library",
            Some(_) => "Library · basis unavailable",
        };
        p.line(&format!("Draft · {scope} · not approved"));
        if let Some(reason) = d.refusal.as_ref().or(state.library.refusal.as_ref()) {
            p.line("Preview refused");
            p.line(reason);
            p.line("Complete reason: Inspect refusal → Console");
        }
        if let Some(raw) = &d.preview {
            p.line("Validated preview · no source / journal writes");
            if definition_review::inspector(&mut p, d) {
                return;
            }
            p.line(
                raw.get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("Name unavailable"),
            );
            if d.kind == "footprints" {
                let package = raw.get("package").and_then(Value::as_str);
                let named = state
                    .library
                    .entries
                    .iter()
                    .filter(|e| e.kind == "packages" && Some(e.id.to_string().as_str()) == package)
                    .collect::<Vec<_>>();
                p.line(&format!(
                    "Package: {}",
                    if named.len() == 1 {
                        named[0].name.as_str()
                    } else {
                        "Missing / ambiguous"
                    }
                ));
                for pad in raw
                    .get("pads")
                    .and_then(Value::as_object)
                    .into_iter()
                    .flat_map(|p| p.values())
                    .take(4)
                {
                    let stack = pad.get("padstack").and_then(Value::as_str);
                    let names = state
                        .library
                        .entries
                        .iter()
                        .filter(|e| {
                            e.kind == "padstacks" && Some(e.id.to_string().as_str()) == stack
                        })
                        .collect::<Vec<_>>();
                    p.line(&format!(
                        "Pad {} → {}",
                        pad.get("name")
                            .and_then(Value::as_str)
                            .unwrap_or("Unavailable"),
                        if names.len() == 1 {
                            names[0].name.as_str()
                        } else {
                            "Missing / ambiguous"
                        }
                    ));
                }
            } else if d.kind == "packages" {
                p.line("Physical body · terminals have names / roles, no stored positions");
                p.line("Footprint lands are authored separately");
            } else if d.kind == "padstacks" {
                p.line(&format!(
                    "Drill: {}",
                    raw.get("drill_nm")
                        .filter(|value| !value.is_null())
                        .map_or("Absent".into(), |v| format!("{v} nm"))
                ));
            }
            let preview = RectPx {
                x: rect.x + 8.,
                y: p.y,
                width: (rect.width - 16.).max(0.),
                height: (rect.y + rect.height - p.y - 4.).max(0.),
            };
            super::super::library_preview::render(state, &d.kind, raw, preview, p.quads, p.text);
        } else {
            p.line("Preview unavailable · enter explicit fields");
        }
        return;
    }
    if let Some(entry) = state.library.selected(&state.selection) {
        p.line(&entry.name);
        p.line(&entry.source_path);
        let database = state.library.database.as_ref();
        let reference = database.and_then(|db| db.references.get(&entry.id));
        if entry.raw.is_null()
            || database.is_some() && (reference.is_none() || entry.warning.is_some())
        {
            p.line(if reference.is_some() {
                "Exact definition not loaded"
            } else {
                "Unavailable library entry · no engineering revision"
            });
            if let Some(reason) = &entry.warning {
                p.line(reason);
            }
            return;
        }
        p.line("Authoring does not approve this source");
        for (label, value) in [
            (
                "Approval",
                entry
                    .raw
                    .get("approval_status")
                    .or_else(|| entry.raw.pointer("/approval/status")),
            ),
            ("Lifecycle", entry.raw.get("lifecycle")),
            (
                "Basis",
                entry
                    .raw
                    .get("process_basis")
                    .or_else(|| entry.raw.get("ipc_basis"))
                    .or_else(|| entry.raw.get("standards_basis")),
            ),
            ("Provenance", entry.raw.get("provenance")),
        ] {
            p.line(&format!(
                "{label}: {}",
                value
                    .filter(|v| !v.is_null())
                    .map_or("Unavailable".into(), |v| v.to_string())
            ));
        }
        p.line("Library checks: no authoritative object result / freshness unavailable");
        if let Some(check) = entry.raw.get("check_state") {
            p.line(&format!("Declared check metadata: {check}"));
            p.line("Declared status does not establish fresh checks or approval");
        }
        let rows = ((rect.y + rect.height - p.y - 160.) / 24.).max(1.) as usize;
        for line in state
            .library
            .detail_lines(entry)
            .iter()
            .skip(state.library.detail_offset)
            .take(rows)
        {
            p.line(line);
        }
        let preview = RectPx {
            x: rect.x + 8.,
            y: p.y,
            width: (rect.width - 16.).max(0.),
            height: (rect.y + rect.height - p.y - 4.).max(0.),
        };
        super::super::library_preview::render(
            state,
            &entry.kind,
            &entry.raw,
            preview,
            p.quads,
            p.text,
        );
    } else {
        p.line("Choose a named library source");
    }
}

pub(super) fn revision_caption(
    state: &ReviewWorkspaceState,
    entry: &datum_gui_protocol::library_browser::LibraryEntry,
) -> String {
    if let Some(database) = &state.library.database {
        return database
            .references
            .get(&entry.id)
            .and_then(|reference| reference["revision_id"].as_str())
            .map_or_else(
                || "Unavailable source · no engineering revision".into(),
                |revision| format!("Library revision {revision}"),
            );
    }
    format!(
        "UUID {} · revision {}",
        entry.id,
        entry
            .revision
            .map_or("Unavailable".into(), |revision| revision.to_string())
    )
}
