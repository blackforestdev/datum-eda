//! Reuse native Library geometry with the selected source's disposable closure.
use crate::*;
use datum_gui_protocol::LibraryJsonValue as Value;
use datum_gui_protocol::library_browser::acquisition::FootprintAcquisitionPreview;
use datum_gui_protocol::library_browser::{LibraryBrowser, LibraryEntry};

pub(super) fn render(
    preview: &FootprintAcquisitionPreview,
    rect: RectPx,
    quads: &mut Vec<Quad>,
    text: &mut Vec<TextRun>,
) {
    let library = closure(preview);
    super::super::super::library_preview::render_footprint(
        &library,
        &preview.footprint,
        rect,
        quads,
        text,
    );
}

pub(super) fn render_view(
    preview: &FootprintAcquisitionPreview,
    rect: RectPx,
    quads: &mut Vec<Quad>,
    text: &mut Vec<TextRun>,
    view: datum_gui_protocol::library_browser::component_resolution::configuration::PreviewCamera,
) -> Option<(RectPx, datum_gui_protocol::SceneBounds)> {
    super::super::super::library_preview::render_footprint_view(
        &closure(preview),
        &preview.footprint,
        rect,
        quads,
        text,
        view,
    )
}

pub(super) fn summary(preview: &FootprintAcquisitionPreview) -> Vec<String> {
    super::super::super::library_preview::process_messages(
        &closure(preview),
        "footprints",
        &preview.footprint,
    )
}

fn closure(preview: &FootprintAcquisitionPreview) -> LibraryBrowser {
    let mut library = LibraryBrowser::default();
    for (kind, raw) in std::iter::once(("packages", &preview.package))
        .chain(std::iter::once(("footprints", &preview.footprint)))
        .chain(preview.padstacks.iter().map(|raw| ("padstacks", raw)))
    {
        let Some(id) = raw
            .get("uuid")
            .and_then(Value::as_str)
            .and_then(|id| uuid::Uuid::parse_str(id).ok())
        else {
            continue;
        };
        library.entries.push(LibraryEntry {
            id,
            kind: kind.into(),
            name: raw
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("Unnamed source")
                .into(),
            source_path: format!("preview/{kind}/{id}"),
            revision: None,
            raw: raw.clone(),
            warning: None,
        });
    }
    library
}
