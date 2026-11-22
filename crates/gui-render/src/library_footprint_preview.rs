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

pub(super) fn summary(
    preview: &FootprintAcquisitionPreview,
    browser: &LibraryBrowser,
    selected_pad: Option<uuid::Uuid>,
) -> Vec<String> {
    let mut library = closure(preview);
    library.basis = browser.basis.clone();
    if let Some(id) = selected_pad {
        let id = id.to_string();
        let Some(index) = preview.footprint["pads"]
            .as_object()
            .and_then(|pads| pads.keys().position(|key| key == &id))
        else {
            return vec!["Selected pad is missing from this footprint".into()];
        };
        library.preview_pad = index;
    }
    super::super::super::library_preview::process_messages(
        &library,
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

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn source_preview_resolves_selected_pad_without_a_project_profile() {
        let first = Uuid::from_u128(1);
        let second = Uuid::from_u128(2);
        let stack = Uuid::from_u128(3);
        let mut footprint = Value::Null;
        footprint["pads"][first.to_string()]["name"] = "1".into();
        footprint["pads"][second.to_string()]["name"] = "2".into();
        footprint["pads"][second.to_string()]["padstack"] = stack.to_string().into();
        let mut padstack = Value::Null;
        padstack["uuid"] = stack.to_string().into();
        padstack["name"] = "process test".into();
        padstack["aperture"]["rect"]["width_nm"] = 1_000_000.into();
        padstack["aperture"]["rect"]["height_nm"] = 500_000.into();
        padstack["mask_policy"]["expansion_nm"] = 50_000.into();
        padstack["paste_policy"]["expansion_nm"] = (-25_000).into();
        let preview = FootprintAcquisitionPreview {
            package: Value::Null,
            footprint,
            padstacks: vec![padstack],
        };
        let messages = summary(&preview, &LibraryBrowser::default(), Some(second));
        assert_eq!(messages[0], "2 · Mask Rect 1100000 nm × 600000 nm");
        assert_eq!(messages[1], "Paste Rect 950000 nm × 450000 nm");
    }
}
