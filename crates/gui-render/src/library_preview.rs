//! Read-only configured geometry preview using shared projection and primitives.
use crate::*;
use datum_gui_protocol::LibraryJsonValue as Value;
use datum_gui_protocol::{ReviewWorkspaceState, SceneBounds};

#[path = "library_electrical_preview.rs"]
pub(crate) mod electrical;
#[path = "library_footprint_outlines.rs"]
mod outlines;
#[path = "library_package_preview.rs"]
mod package;

pub(crate) fn render(
    state: &ReviewWorkspaceState,
    kind: &str,
    raw: &Value,
    rect: RectPx,
    quads: &mut Vec<Quad>,
    text: &mut Vec<TextRun>,
) {
    if rect.height < 25. || rect.width < 10. {
        return;
    }
    if matches!(kind, "units" | "symbols") {
        electrical::render(state, kind, raw, rect, quads, text);
        return;
    }
    if kind == "packages" {
        package::render(raw, rect, quads, text);
        return;
    }
    if !matches!(kind, "footprints" | "padstacks" | "packages") {
        draw_text_clipped(
            "Visual geometry unavailable · inspect stored metadata / attachments",
            rect.x,
            rect.y,
            11.,
            TEXT_MUTED,
            TextFace::Ui,
            rect,
            text,
        );
        return;
    }
    render_geometry(&state.library, kind, raw, rect, quads, text, None, false);
}

pub(crate) fn render_footprint(
    library: &datum_gui_protocol::library_browser::LibraryBrowser,
    raw: &Value,
    rect: RectPx,
    quads: &mut Vec<Quad>,
    text: &mut Vec<TextRun>,
) {
    render_geometry(library, "footprints", raw, rect, quads, text, None, false);
}

pub(crate) fn view_camera(
    bounds: &SceneBounds,
    view: Option<
        datum_gui_protocol::library_browser::component_resolution::configuration::PreviewCamera,
    >,
    fit_zoom: f32,
) -> CameraState {
    let mut camera = CameraState::fit_to_bounds(bounds);
    camera.zoom = fit_zoom;
    if let Some(view) = view {
        if let Some((x, y)) = view.center {
            camera.center_x_nm = x;
            camera.center_y_nm = y;
        }
        if let Some(zoom) = view.zoom {
            camera.zoom = zoom;
        }
    }
    camera
}

pub(crate) fn render_footprint_view(
    library: &datum_gui_protocol::library_browser::LibraryBrowser,
    raw: &Value,
    rect: RectPx,
    quads: &mut Vec<Quad>,
    text: &mut Vec<TextRun>,
    view: datum_gui_protocol::library_browser::component_resolution::configuration::PreviewCamera,
) -> Option<(RectPx, SceneBounds)> {
    render_geometry(
        library,
        "footprints",
        raw,
        rect,
        quads,
        text,
        Some(view),
        true,
    )
}

pub(crate) fn process_messages(
    library: &datum_gui_protocol::library_browser::LibraryBrowser,
    kind: &str,
    raw: &Value,
) -> Vec<String> {
    let mut messages = Vec::new();
    let pad = raw
        .get("pads")
        .and_then(Value::as_object)
        .and_then(|p| p.values().nth(library.preview_pad));
    let name = pad
        .and_then(|p| p.get("name"))
        .or_else(|| raw.get("name"))
        .and_then(Value::as_str)
        .unwrap_or("Unavailable");
    if kind == "packages" {
        messages
            .push("Package geometry · process inspection belongs to Footprint / Padstack".into());
    } else {
        match library.process_inspection(kind, raw, library.preview_pad) {
            Ok(e) => {
                messages.push(format!("{name} · Mask {}", aperture_label(&e.mask)));
                messages.push(format!("Paste {}", aperture_label(&e.paste)));
                messages.push(format!(
                    "Basis: {}",
                    e.resolved_basis.as_ref().map_or(
                        "Explicit authored policies".into(),
                        |b| format!(
                            "{} · paste ratio {} ppm",
                            b.declared_basis, b.paste_ratio_ppm
                        )
                    )
                ));
                messages.push(format!(
                    "Standards basis: {}",
                    e.standards_basis.as_deref().unwrap_or("Unavailable")
                ));
            }
            Err(reason) => {
                messages.push(format!("{name} · Mask/paste unresolved"));
                messages.push(reason);
                messages.push("Complete reason: Inspect reason → Console".into());
            }
        }
    }
    if let Some(windows) = raw
        .get("stencil_windows")
        .and_then(Value::as_array)
        .filter(|w| !w.is_empty())
    {
        messages.push(format!("Independent stencil windows · {}", windows.len()));
    }
    messages
}

fn render_geometry(
    library: &datum_gui_protocol::library_browser::LibraryBrowser,
    kind: &str,
    raw: &Value,
    rect: RectPx,
    quads: &mut Vec<Quad>,
    text: &mut Vec<TextRun>,
    view: Option<
        datum_gui_protocol::library_browser::component_resolution::configuration::PreviewCamera,
    >,
    inspect: bool,
) -> Option<(RectPx, SceneBounds)> {
    let starts = (quads.len(), text.len());
    let mut pads = Vec::new();
    if kind == "padstacks" {
        pads.push((0, 0, raw.clone(), String::new()));
    } else if matches!(kind, "footprints" | "packages") {
        for pad in raw
            .get("pads")
            .and_then(Value::as_object)
            .into_iter()
            .flat_map(|p| p.values())
        {
            let id = pad
                .get("padstack")
                .and_then(Value::as_str)
                .and_then(|s| uuid::Uuid::parse_str(s).ok());
            let choices = library
                .entries
                .iter()
                .filter(|e| Some(e.id) == id && e.kind == "padstacks")
                .collect::<Vec<_>>();
            if choices.len() == 1
                && choices[0].warning.is_none()
                && let (Some(x), Some(y)) = (
                    pad.pointer("/position/x").and_then(Value::as_i64),
                    pad.pointer("/position/y").and_then(Value::as_i64),
                )
            {
                pads.push((
                    x,
                    y,
                    choices[0].raw.clone(),
                    pad.get("name")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_owned(),
                ));
            }
        }
    }
    if pads.is_empty() {
        draw_text_clipped(
            if kind == "packages" {
                "Package geometry unavailable · inspect stored body metadata"
            } else {
                "Geometry unavailable · no resolved copper"
            },
            rect.x,
            rect.y + 4.,
            11.,
            TEXT_MUTED,
            TextFace::Ui,
            rect,
            text,
        );
    }
    let mut shapes = Vec::new();
    for (x, y, stack, name) in pads {
        let aperture = stack.get("aperture").unwrap_or(&Value::Null);
        let copper = if stack["layer_span"] == "back_surface" {
            design_tokens::content::COPPER_BACK
        } else {
            design_tokens::content::COPPER_FRONT
        };
        if let Some(points) = FootprintAcquisitionPreview::polygon_pad_outline(aperture, x, y) {
            if let Some(p) = points.first() {
                let bounds = points.iter().fold(
                    datum_gui_protocol::RectNm {
                        min_x: p.x,
                        min_y: p.y,
                        max_x: p.x,
                        max_y: p.y,
                    },
                    |mut r, p| {
                        r.min_x = r.min_x.min(p.x);
                        r.min_y = r.min_y.min(p.y);
                        r.max_x = r.max_x.max(p.x);
                        r.max_y = r.max_y.max(p.y);
                        r
                    },
                );
                shapes.push((bounds, false, None, 0.0, name, copper, Some(points)));
            }
            continue;
        }
        let shape = if let Some(d) = aperture
            .pointer("/circle/diameter_nm")
            .and_then(Value::as_i64)
        {
            Some((d, d, true, 0.0))
        } else if let Some(source) = aperture.get("source_round_rect") {
            source
                .get("width_nm")
                .and_then(Value::as_i64)
                .zip(source.get("height_nm").and_then(Value::as_i64))
                .zip(
                    source
                        .pointer("/corner/copper_radius_nm")
                        .and_then(Value::as_i64),
                )
                .map(|((w, h), radius)| (w, h, false, radius as f64 / w.min(h) as f64))
        } else if let (Some(w), Some(h), Some(ratio)) = (
            aperture
                .pointer("/round_rect/width_nm")
                .and_then(Value::as_i64),
            aperture
                .pointer("/round_rect/height_nm")
                .and_then(Value::as_i64),
            aperture
                .pointer("/round_rect/rratio_ppm")
                .and_then(Value::as_i64),
        ) {
            (0..=500_000)
                .contains(&ratio)
                .then_some((w, h, false, ratio as f64 / 1_000_000.0))
        } else {
            aperture
                .pointer("/rect/width_nm")
                .and_then(Value::as_i64)
                .zip(aperture.pointer("/rect/height_nm").and_then(Value::as_i64))
                .map(|(w, h)| (w, h, false, 0.0))
        };
        if let Some((w, h, circle, ratio)) = shape.filter(|(w, h, _, _)| *w > 0 && *h > 0)
            && let (Some(min_x), Some(min_y), Some(max_x), Some(max_y)) = (
                x.checked_sub(w / 2),
                y.checked_sub(h / 2),
                x.checked_add(w / 2),
                y.checked_add(h / 2),
            )
        {
            shapes.push((
                datum_gui_protocol::RectNm {
                    min_x,
                    min_y,
                    max_x,
                    max_y,
                },
                circle,
                stack.get("drill_nm").and_then(Value::as_i64),
                ratio,
                name,
                copper,
                None,
            ));
        }
    }
    use datum_gui_protocol::library_browser::acquisition::FootprintAcquisitionPreview;
    let package = raw
        .get("package")
        .and_then(Value::as_str)
        .and_then(|v| uuid::Uuid::parse_str(v).ok())
        .and_then(|id| {
            library
                .entries
                .iter()
                .find(|e| e.kind == "packages" && e.id == id && e.warning.is_none())
        })
        .map(|e| &e.raw)
        .unwrap_or(&Value::Null);
    let outlines = FootprintAcquisitionPreview::outline_paths(raw, package);
    let mut messages = if inspect {
        Vec::new()
    } else {
        process_messages(library, kind, raw)
    };
    messages.extend(FootprintAcquisitionPreview::courtyard_findings(
        raw, package,
    ));
    let windows = FootprintAcquisitionPreview::process_outlines(raw, true);
    let masks = FootprintAcquisitionPreview::process_outlines(raw, false);
    if kind == "footprints" && !(outlines.is_empty() && windows.is_empty() && masks.is_empty()) {
        let roles: std::collections::BTreeSet<_> = outlines
            .iter()
            .chain(&windows)
            .chain(&masks)
            .map(|p| match p.layer {
                "PlacementBoundary,Top" => "Front courtyard (dashed)",
                "PlacementBoundary,Bot" => "Back courtyard (dashed)",
                other => other,
            })
            .collect();
        messages.insert(0, roles.into_iter().collect::<Vec<_>>().join("  ·  "));
    }
    let heights: Vec<f32> = messages
        .iter()
        .map(|m| {
            crate::text_metrics::measured_text_run_height_px(
                m,
                rect.width.max(1.),
                10.,
                TextFace::Ui,
            )
            .unwrap_or(14.)
                + 4.
        })
        .collect();
    let geometry = RectPx {
        height: (rect.height - heights.iter().sum::<f32>() - 4.).max(0.),
        ..rect
    };
    let mut presented = None;
    if !shapes.is_empty() && geometry.height > 10. {
        let mut bounds = SceneBounds {
            min_x: shapes.iter().map(|s| s.0.min_x).min().unwrap(),
            min_y: shapes.iter().map(|s| s.0.min_y).min().unwrap(),
            max_x: shapes.iter().map(|s| s.0.max_x).max().unwrap(),
            max_y: shapes.iter().map(|s| s.0.max_y).max().unwrap(),
        };
        for (path, width) in outlines
            .iter()
            .chain(&windows)
            .chain(&masks)
            .map(|p| (&p.points, p.width))
        {
            for p in path {
                let width = width.max(0);
                let margin = width / 2 + width % 2;
                bounds.min_x = bounds.min_x.min(p.x.saturating_sub(margin));
                bounds.min_y = bounds.min_y.min(p.y.saturating_sub(margin));
                bounds.max_x = bounds.max_x.max(p.x.saturating_add(margin));
                bounds.max_y = bounds.max_y.max(p.y.saturating_add(margin));
            }
        }
        let camera = view_camera(&bounds, view, 0.75);
        let projection = Projection::new(geometry, &bounds, camera);
        outlines::render(&outlines, &projection, quads);
        presented = Some((geometry, bounds.clone()));
        for (bounds, circle, drill, ratio, name, copper, polygon) in shapes {
            let r = projection.project_rect(bounds);
            if let Some(points) = polygon {
                push_polygon_fill(quads, &points, &projection, copper);
            } else if circle {
                push_projected_ellipse(quads, r, copper, 48);
            } else if ratio > 0.0 {
                let radius = r.width.min(r.height) * ratio as f32;
                let points = rounded_rect_points(
                    (r.x + r.width / 2., r.y + r.height / 2.),
                    r.width,
                    r.height,
                    0.,
                    radius,
                );
                world_primitives::push_convex_polygon_fill(quads, &points, copper);
            } else {
                quads.push(Quad::from_rect(r, copper));
            }
            if inspect && !name.is_empty() && r.height >= 15. && r.width >= 14. {
                draw_text_clipped(
                    &name,
                    r.x + r.width / 2. - name.len() as f32 * 4.,
                    r.y + r.height / 2. - 8.,
                    14.,
                    TEXT_PRIMARY,
                    TextFace::Ui,
                    geometry,
                    text,
                );
            }
            if let Some(d) = drill.filter(|d| *d > 0) {
                let diameter = projection.world_length_to_px(d);
                push_projected_ellipse(
                    quads,
                    RectPx {
                        x: r.x + r.width / 2. - diameter / 2.,
                        y: r.y + r.height / 2. - diameter / 2.,
                        width: diameter,
                        height: diameter,
                    },
                    design_tokens::chrome::SURFACE_01,
                    48,
                );
            }
        }
        for path in &masks {
            push_polyline_segments(
                quads,
                &path.points,
                &projection,
                design_tokens::content::MASK,
                3.,
            );
        }
        for path in &windows {
            push_polyline_segments(
                quads,
                &path.points,
                &projection,
                design_tokens::content::PASTE,
                1.5,
            );
        }
    }
    let mut y = geometry.y + geometry.height + 4.;
    for (message, height) in messages.iter().zip(heights) {
        draw_text_clipped(
            message,
            rect.x,
            y,
            10.,
            TEXT_MUTED,
            TextFace::Ui,
            RectPx { y, height, ..rect },
            text,
        );
        text.last_mut().unwrap().layout_size = Some((rect.width.max(1.), height - 4.));
        y += height;
    }
    let mut hits = Vec::new();
    crate::hit_clipping::clip_content(quads, text, &mut hits, starts.0, starts.1, 0, rect);
    presented
}

fn aperture_label(aperture: &eda_engine::pool::process::EffectiveProcessAperture) -> String {
    use eda_engine::pool::process::EffectiveProcessAperture as A;
    fn exact(q: eda_engine::board::quadratic3::Quadratic3) -> String {
        if let Ok(nm) = q.integer_nm() {
            format!("{nm} nm")
        } else {
            format!(
                "({}/{} + {}/{}√3) nm",
                q.a.numerator, q.a.denominator, q.b.numerator, q.b.denominator
            )
        }
    }
    match aperture {
        A::Suppressed => "suppressed".into(),
        A::Polygon { boundary } => format!("Polygon · {} vertices", boundary.vertices.len()),
        A::Circle { diameter_nm } => format!("Circle Ø {}", exact(*diameter_nm)),
        A::Rect {
            width_nm,
            height_nm,
        } => format!("Rect {} × {}", exact(*width_nm), exact(*height_nm)),
        A::RoundRect {
            width_nm,
            height_nm,
            radius_nm,
        } => format!(
            "RoundRect {} × {} · radius {}",
            exact(*width_nm),
            exact(*height_nm),
            exact(*radius_nm)
        ),
    }
}
