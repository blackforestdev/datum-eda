//! Project process review on the ordinary PCB Inspector.
use super::*;
use datum_gui_protocol::board_process_form::{ProcessControl as C, ProcessField as F};

pub(super) fn process_rows(
    state: &ReviewWorkspaceState,
    rect: RectPx,
    quads: &mut Vec<Quad>,
    text: &mut Vec<TextRun>,
    hits: &mut Vec<HitRegion>,
) -> anyhow::Result<bool> {
    let Some(form) = state.authoring.board_process.as_ref() else {
        return Ok(false);
    };
    if state.ui.layout.focused != form.basis.pane {
        return Ok(false);
    }
    inspector_chrome::push_inspector_title_band(
        rect,
        "Solder mask & paste",
        "Placed board pads",
        false,
        quads,
        text,
    )?;
    let mut rows = Vec::new();
    let current = form.current(state) && !form.pending && form.inspection.is_some();
    let action =
        |label: &str, c: C, enabled| FormRow::Action(label.into(), Control::Process(c), enabled);
    if let Some(review) = form.preview.as_ref().or(form.inspection.as_ref()) {
        let affected = review.pads.iter().filter(|p| p.reason.is_some()).count();
        paragraph(
            &mut rows,
            &format!("{} placed pads · {affected} unresolved", review.pads.len()),
            rect.width,
        )?;
        if let Some(reason) = review.pads.iter().find_map(|p| p.reason.as_deref()) {
            paragraph(&mut rows, reason, rect.width)?;
        }
    }
    rows.extend([
        FormRow::ProcessField(F::Basis, "Rule / source"),
        FormRow::ProcessField(F::Mask, "Mask + (µm)"),
        FormRow::ProcessField(F::Paste, "Paste − (µm)"),
    ]);
    paragraph(
        &mut rows,
        "Margins apply per edge. Record the fabrication or assembly rule and revision.",
        rect.width,
    )?;
    if let (Some(cap), Some(inspect)) = (&form.capability, &form.inspection) {
        let layer = |id: i32| {
            inspect
                .layers
                .iter()
                .find(|l| l.id == id)
                .map_or_else(|| format!("L{id}"), |l| format!("{} (L{id})", l.name))
        };
        for (front, face) in [(true, &cap.front), (false, &cap.back)] {
            let side = if front { "Front" } else { "Back" };
            for (mask, id) in [(true, face.mask_layer), (false, face.paste_layer)] {
                let label = format!(
                    "{side} {} · {}",
                    if mask { "mask" } else { "paste" },
                    id.map(layer).unwrap_or_else(|| "Unassigned".into())
                );
                if inspect.needs_adoption {
                    rows.push(action(&label, C::Face { front, mask }, current));
                } else {
                    paragraph(&mut rows, &label, rect.width)?;
                }
            }
        }
    }
    if !form.current(state) {
        paragraph(
            &mut rows,
            "Board changed. Close this review and open it again.",
            rect.width,
        )?;
    }
    if let Some(reason) = &form.refusal {
        paragraph(&mut rows, reason, rect.width)?;
    }
    if form.pending {
        paragraph(&mut rows, "Waiting for the project service…", rect.width)?;
    }
    rows.push(action("Preview openings", C::Preview, current));
    if form.inspection.is_none() && !form.pending {
        rows.push(action("Retry inspection", C::Open, true));
    }
    if let Some(review) = &form.preview {
        if review.review_hash.is_none() {
            paragraph(
                &mut rows,
                "No applicable opening changes. See the individual pad results below.",
                rect.width,
            )?;
        } else if review.needs_adoption {
            paragraph(
                &mut rows,
                "Adopting permanently records the reviewed layer associations. Apply openings separately after adoption.",
                rect.width,
            )?;
        }
        rows.push(action(
            if review.needs_adoption {
                "Adopt board process format"
            } else {
                "Apply openings"
            },
            if review.needs_adoption {
                C::Adopt
            } else {
                C::Apply
            },
            current && review.review_hash.is_some(),
        ));
    }
    rows.push(action("Cancel", C::Cancel, !form.pending));
    if let Some(result) = form.preview.as_ref().or(form.inspection.as_ref()) {
        paragraph(
            &mut rows,
            if form.preview.is_some() {
                "Proposed openings"
            } else {
                "Current openings"
            },
            rect.width,
        )?;
        for pad in &result.pads {
            let layers = |ids: &[i32]| {
                ids.iter()
                    .map(|id| format!("L{id}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            paragraph(
                &mut rows,
                &format!("{} · pad {}", pad.reference, pad.pad_name),
                rect.width,
            )?;
            paragraph(
                &mut rows,
                &format!("Mask {} {}", pad.mask, layers(&pad.mask_layers)),
                rect.width,
            )?;
            paragraph(
                &mut rows,
                &format!("Paste {} {}", pad.paste, layers(&pad.paste_layers)),
                rect.width,
            )?;
            if let Some(reason) = &pad.reason {
                paragraph(&mut rows, reason, rect.width)?;
            }
        }
    }
    paint_rows(state, None, rect, rows, quads, text, hits)?;
    Ok(true)
}
