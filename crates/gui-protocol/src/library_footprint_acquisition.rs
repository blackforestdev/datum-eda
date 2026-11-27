//! Physical acquisition intent stays separate from schematic placement intent.
use super::{LibraryAcquisition, LibraryAcquisitionPreview};
use crate::single_line_editor::SingleLineEditor;
use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub struct FootprintAcquisitionPreview {
    pub package: Value,
    pub footprint: Value,
    pub padstacks: Vec<Value>,
}

pub struct FootprintOutline {
    pub layer: &'static str,
    pub points: Vec<crate::PointNm>,
    pub width: i64,
    pub filled: bool,
}

impl FootprintAcquisitionPreview {
    pub fn polygon_pad_outline(aperture: &Value, x: i64, y: i64) -> Option<Vec<crate::PointNm>> {
        let land = serde_json::from_value(aperture.get("polygon")?.clone()).ok()?;
        crate::placed_pad_projection::polygon_outline(&land, x, y, 0).ok()
    }

    pub fn process_openings(
        raw: &Value,
        paste: bool,
    ) -> impl Iterator<Item = eda_engine::pool::StencilWindow> + '_ {
        raw.get(if paste {
            "stencil_windows"
        } else {
            "mask_openings"
        })
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|window| serde_json::from_value(window.clone()).ok())
    }

    pub fn courtyard_findings(raw: &Value) -> Vec<String> {
        let Some(drawings) = raw.get("drawings") else {
            return Vec::new();
        };
        let Ok(drawings) =
            serde_json::from_value::<Vec<eda_engine::pool::FootprintDrawing>>(drawings.clone())
        else {
            return Vec::new();
        };
        use eda_engine::pool::FootprintDrawingLayer::{BackCourtyard, FrontCourtyard};
        [FrontCourtyard, BackCourtyard]
            .into_iter()
            .filter_map(|side| {
                eda_engine::pool::open_source_courtyard(&drawings, side)
                    .map(|boundary| boundary.message())
            })
            .chain(
                drawings
                    .iter()
                    .filter_map(|d| d.range_finding(false))
                    .map(|f| f.message()),
            )
            .collect()
    }

    pub fn process_outlines(raw: &Value, paste: bool) -> Vec<FootprintOutline> {
        Self::process_openings(raw, paste)
            .map(|opening| {
                use eda_engine::pool::FootprintFace::*;
                let layer = match (opening.face, paste) {
                    (Front, true) => "F.Paste",
                    (Back, true) => "B.Paste",
                    (Front, false) => "F.Mask",
                    (Back, false) => "B.Mask",
                };
                FootprintOutline {
                    layer,
                    points: crate::native_board_graphics::opening_path(&opening, None),
                    width: 0,
                    filled: false,
                }
            })
            .collect()
    }

    fn drawing_paths(raw: &Value) -> Vec<FootprintOutline> {
        let mut raw = raw.clone();
        if eda_engine::pool::legacy_footprint::decode(&mut raw).is_err() {
            return vec![];
        }
        let bodies: Vec<eda_engine::pool::footprint_process::BodyFeature> = raw
            .get("body_features")
            .cloned()
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();
        raw.get("drawings")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|v| {
                serde_json::from_value::<eda_engine::pool::FootprintDrawing>(v.clone()).ok()
            })
            .chain(bodies.iter().map(|b| b.drawing()))
            .filter(|drawing| drawing.range_finding(false).is_none())
            .flat_map(|drawing| {
                use eda_engine::pool::FootprintDrawingLayer as L;
                let layer = match drawing.layer {
                    L::FrontSilkscreen => "F.SilkS",
                    L::BackSilkscreen => "B.SilkS",
                    L::BackCourtyard => "B.CrtYd",
                    L::BackFabrication => "B.Fab",
                    L::UserDrawings => "Dwgs.User",
                    L::UserComments => "Cmts.User",
                    L::FrontCourtyard => "F.CrtYd",
                    L::FrontFabrication => "F.Fab",
                };
                let width = drawing.width;
                drawing
                    .curve
                    .projected_geometry(Ok)
                    .into_iter()
                    .flatten()
                    .filter_map(move |geometry| {
                        let (_, path, _) =
                            crate::native_board_graphics::display_geometry(&geometry).ok()?;
                        Some(FootprintOutline {
                            layer,
                            points: path,
                            width,
                            filled: geometry.filled(),
                        })
                    })
            })
            .collect()
    }

    /// Shared native outlines for authored and source-library footprint previews.
    pub fn outline_paths(raw: &Value) -> Vec<FootprintOutline> {
        use eda_engine::pool::Primitive;
        let point = |p: eda_engine::ir::geometry::Point| crate::PointNm { x: p.x, y: p.y };
        let mut paths = Self::drawing_paths(raw);
        if !paths.iter().any(|path| path.layer == "F.CrtYd") {
            for raw in raw.get("courtyard").into_iter().chain(
                raw["additional_courtyards"]
                    .as_array()
                    .into_iter()
                    .flatten(),
            ) {
                if let Ok(poly) =
                    serde_json::from_value::<eda_engine::ir::geometry::Polygon>(raw.clone())
                    && poly.closed
                    && poly.vertices.len() >= 3
                {
                    let mut points: Vec<_> = poly.vertices.into_iter().map(point).collect();
                    if points.first() != points.last() {
                        points.push(points[0]);
                    }
                    paths.push(FootprintOutline {
                        layer: "F.CrtYd",
                        points,
                        width: 0,
                        filled: false,
                    });
                }
            }
        }
        for value in raw["pour_keepouts"].as_array().into_iter().flatten() {
            if let Ok(area) =
                serde_json::from_value::<eda_engine::pool::CopperPourKeepout>(value.clone())
                && area.validate().is_ok()
            {
                let mut points: Vec<_> = area.boundary.vertices.into_iter().map(point).collect();
                points.push(points[0]);
                paths.push(FootprintOutline {
                    layer: match area.face {
                        eda_engine::pool::FootprintFace::Front => "F.Cu pour keepout",
                        eda_engine::pool::FootprintFace::Back => "B.Cu pour keepout",
                    },
                    points,
                    width: 0,
                    filled: false,
                });
            }
        }
        for value in raw["mounting_holes"].as_array().into_iter().flatten() {
            if let Ok(hole) =
                serde_json::from_value::<eda_engine::pool::MountingHole>(value.clone())
            {
                if let Ok(aperture) = hole.aperture(hole.diameter_nm) {
                    let path = crate::native_board_graphics::aperture_path(
                        &aperture,
                        hole.center,
                        0,
                        None,
                    );
                    paths.push(FootprintOutline {
                        layer: "Drill",
                        points: path,
                        width: 0,
                        filled: false,
                    });
                }
            }
        }
        for (section, layer) in [
            ("mechanical", "Mechanical"),
            ("fab", "F.Fab"),
            ("silkscreen", "F.SilkS"),
        ] {
            for raw in raw
                .get(section)
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let Ok(p) = serde_json::from_value::<Primitive>(raw.clone()) else {
                    continue;
                };
                let (path, width) = match p {
                    Primitive::Arc { arc, width } => {
                        (crate::schematic_scene_import::arc_path_points(arc), width)
                    }
                    Primitive::Line { from, to, width } => (vec![point(from), point(to)], width),
                    Primitive::Rect { min, max, width } => (
                        vec![
                            point(min),
                            crate::PointNm { x: max.x, y: min.y },
                            point(max),
                            crate::PointNm { x: min.x, y: max.y },
                            point(min),
                        ],
                        width,
                    ),
                    Primitive::Polygon { polygon, width } => {
                        let mut points =
                            polygon.vertices.into_iter().map(point).collect::<Vec<_>>();
                        if polygon.closed
                            && points.first() != points.last()
                            && let Some(first) = points.first().copied()
                        {
                            points.push(first);
                        }
                        (points, width)
                    }
                    Primitive::Circle {
                        center,
                        radius,
                        width,
                    } => (
                        (0..=64)
                            .map(|i| {
                                let a = i as f64 * std::f64::consts::TAU / 64.;
                                crate::PointNm {
                                    x: (center.x as f64 + radius as f64 * a.cos()).round() as i64,
                                    y: (center.y as f64 + radius as f64 * a.sin()).round() as i64,
                                }
                            })
                            .collect(),
                        width,
                    ),
                    _ => continue,
                };
                paths.push(FootprintOutline {
                    layer,
                    points: path,
                    width,
                    filled: false,
                });
            }
        }
        paths
    }
}

impl LibraryAcquisition {
    pub fn use_footprint_source(&mut self) {
        self.source_changed();
        self.source = crate::library_browser::acquisition::AcquisitionSource::KiCadFootprints;
        self.path = "/usr/share/kicad/footprints".into();
        self.path_editor = SingleLineEditor::at_end(&self.path);
    }

    pub fn object_label(&self) -> &'static str {
        if self.native_parts() {
            "Part"
        } else if self.footprints() {
            "footprint"
        } else {
            "symbol"
        }
    }

    pub(super) fn validate_preview_kind(
        &self,
        preview: &LibraryAcquisitionPreview,
    ) -> Result<(), String> {
        if self.native_parts() {
            return if preview.native_part.is_some() && preview.footprint.is_none() {
                Ok(())
            } else {
                Err("Native Part preview belongs to a different acquisition workflow".into())
            };
        }
        if preview.native_part.is_some() {
            return Err(
                "Native Part preview cannot be acquired as a bare symbol or footprint".into(),
            );
        }
        if self.footprints() != preview.footprint.is_some()
            || (self.footprints() && (self.bundled() || self.placement_pane.is_some()))
        {
            return Err("Library preview belongs to a different acquisition workflow".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn physical_source_cannot_be_acquired_as_a_schematic_symbol() {
        let mut acquisition = LibraryAcquisition::begin("rev".into(), None);
        acquisition.use_footprint_source();
        acquisition.selected = Some("R_0603".into());
        acquisition.selected_source = Some("/library/R_0603.kicad_mod".into());
        acquisition.preview = Some(LibraryAcquisitionPreview {
            native_part: None,
            name: "R_0603".into(),
            source_digest: "hash".into(),
            source_path: "/library/R_0603.kicad_mod".into(),
            unit: Value::Null,
            symbol: Value::Null,
            footprint: Some(FootprintAcquisitionPreview {
                package: Value::Null,
                footprint: Value::Null,
                padstacks: Vec::new(),
            }),
            notices: Vec::new(),
        });
        let request = acquisition.request().unwrap();
        assert_eq!(request.source_format, "kicad_footprint");
        assert_eq!(request.symbol_name, "R_0603");
        acquisition.placement_pane = Some(crate::PaneId(1));
        assert!(acquisition.request().is_err());
        acquisition.placement_pane = None;
        acquisition.source = crate::library_browser::acquisition::AcquisitionSource::KiCadSymbols;
        assert!(acquisition.request().is_err());
    }
}
