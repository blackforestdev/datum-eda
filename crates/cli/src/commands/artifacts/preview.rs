use std::path::Path;

use anyhow::{Result, anyhow};
use serde::Serialize;

use crate::{
    ParsedGerberAperture, ParsedGerberGeometry, inspect_excellon_contents, inspect_gerber,
    parse_rs274x_subset,
};

pub(crate) const MAX_PREVIEW_PRIMITIVES: usize = 64;
const MAX_PREVIEW_POINTS_PER_PRIMITIVE: usize = 64;
const MAX_PREVIEW_CSV_ROWS: usize = 6;
const MAX_PREVIEW_CSV_COLUMNS: usize = 8;

#[derive(Debug, Clone, Serialize)]
pub(crate) struct NativeProjectArtifactPreviewPrimitive {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) exact_geometry: Option<serde_json::Value>,
    pub(crate) kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) aperture_diameter_nm: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) aperture_width_nm: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) aperture_height_nm: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) tool: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) diameter_mm: Option<String>,
    pub(crate) points: Vec<NativeProjectArtifactPreviewPoint>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct NativeProjectArtifactPreviewPoint {
    pub(crate) x_nm: i64,
    pub(crate) y_nm: i64,
}

#[derive(Debug, Clone, Serialize)]
struct CsvArtifactPreview {
    family: &'static str,
    header: String,
    row_count: usize,
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
}

pub(crate) fn inspect_artifact_preview_file(
    path: &Path,
    bytes: &[u8],
) -> Result<(
    String,
    bool,
    serde_json::Value,
    Vec<NativeProjectArtifactPreviewPrimitive>,
)> {
    let file_name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if matches!(extension.as_str(), "gbr" | "ger" | "gtl") {
        let gerber = std::str::from_utf8(bytes)
            .map_err(|error| anyhow!("failed to decode Gerber preview as UTF-8: {error}"))?;
        let parsed = parse_rs274x_subset(gerber)?;
        return Ok((
            "gerber_rs274x".to_string(),
            true,
            serde_json::to_value(inspect_gerber(path)?)?,
            gerber_preview_primitives(&parsed.geometries),
        ));
    }
    if extension == "drl" {
        let inspection = inspect_excellon_contents(path, std::str::from_utf8(bytes)?)?;
        let primitives = excellon_preview_primitives(&inspection);
        return Ok((
            "excellon_drill".to_string(),
            true,
            serde_json::to_value(inspection)?,
            primitives,
        ));
    }
    if extension == "csv" {
        return Ok(csv_artifact_preview(&file_name, bytes));
    }
    Ok((
        "unsupported".to_string(),
        false,
        serde_json::Value::Null,
        Vec::new(),
    ))
}

fn csv_artifact_preview(
    file_name: &str,
    bytes: &[u8],
) -> (
    String,
    bool,
    serde_json::Value,
    Vec<NativeProjectArtifactPreviewPrimitive>,
) {
    let text = String::from_utf8_lossy(bytes);
    let mut lines = text.lines();
    let header = lines.next().unwrap_or_default().to_string();
    let rows = lines
        .filter(|line| !line.trim().is_empty())
        .map(csv_preview_cells)
        .collect::<Vec<_>>();
    let row_count = rows.len();
    let columns = csv_preview_cells(&header);
    let rows = rows.into_iter().take(MAX_PREVIEW_CSV_ROWS).collect();
    let family = if file_name.contains("bom") {
        "bom"
    } else if file_name.contains("pnp") || file_name.contains("pick") {
        "pick_and_place"
    } else if file_name.contains("drill") {
        "drill_table"
    } else {
        "csv"
    };
    (
        format!("{family}_csv"),
        true,
        serde_json::to_value(CsvArtifactPreview {
            family,
            header,
            row_count,
            columns,
            rows,
        })
        .expect("CSV preview serialization must succeed"),
        Vec::new(),
    )
}

fn csv_preview_cells(line: &str) -> Vec<String> {
    line.split(',')
        .take(MAX_PREVIEW_CSV_COLUMNS)
        .map(|cell| cell.trim().trim_matches('"').to_string())
        .collect()
}

fn gerber_preview_primitives(
    geometries: &[ParsedGerberGeometry],
) -> Vec<NativeProjectArtifactPreviewPrimitive> {
    geometries
        .iter()
        .take(MAX_PREVIEW_PRIMITIVES)
        .map(|geometry| match geometry {
            ParsedGerberGeometry::Stroke {
                aperture_diameter_nm,
                points,
            } => NativeProjectArtifactPreviewPrimitive {
                exact_geometry: None,
                kind: "stroke",
                aperture_diameter_nm: Some(*aperture_diameter_nm),
                aperture_width_nm: None,
                aperture_height_nm: None,
                tool: None,
                diameter_mm: None,
                points: preview_points(points),
            },
            ParsedGerberGeometry::Flash { aperture, position } => {
                let mut exact_geometry = None;
                let (diameter, width, height) = match aperture {
                    ParsedGerberAperture::Circle { diameter_nm } => {
                        (Some(*diameter_nm), None, None)
                    }
                    ParsedGerberAperture::Ring { diameter_nm, hole_nm } => {
                        exact_geometry = Some(serde_json::json!({"kind":"ring", "hole_nm":hole_nm}));
                        (Some(*diameter_nm), None, None)
                    }
                    ParsedGerberAperture::Polygon { outer, holes } => {
                        exact_geometry = Some(serde_json::json!({"kind":"polygon", "outer":outer, "holes":holes}));
                        (None, None, None)
                    }
                    ParsedGerberAperture::Process(process) => {
                        use eda_engine::export::ProcessFlashAperture::*;
                        match process {
                            Circle(d) => (Some(*d), None, None),
                            Rect(w, h) => (None, Some(*w), Some(*h)),
                            Obround(w, h) => {
                                exact_geometry = Some(serde_json::json!({"kind":"obround"}));
                                (None, Some(*w), Some(*h))
                            }
                            Chamfered(w,h,r,c,mask) => {
                                exact_geometry=Some(serde_json::json!({"kind":"chamfered_round_rect","radius_mm":r.mm(),"setback_mm":c.mm(),"corner_mask":mask}));
                                (None,Some(*w),Some(*h))
                            }
                            RoundRect(w, h, r) => {
                                exact_geometry = Some(match r.integer_nm() {
                                    Some(nm) => serde_json::json!({"kind":"round_rect","radius_nm":nm}),
                                    None => serde_json::json!({"kind":"round_rect","radius_mm":r.mm()}),
                                });
                                (None, Some(*w), Some(*h))
                            }
                        }
                    }
                    ParsedGerberAperture::Rect {
                        width_nm,
                        height_nm,
                    } => (None, Some(*width_nm), Some(*height_nm)),
                };
                NativeProjectArtifactPreviewPrimitive {
                    exact_geometry,
                    kind: "flash",
                    aperture_diameter_nm: diameter,
                    aperture_width_nm: width,
                    aperture_height_nm: height,
                    tool: None,
                    diameter_mm: None,
                    points: vec![NativeProjectArtifactPreviewPoint {
                        x_nm: position.x,
                        y_nm: position.y,
                    }],
                }
            }
            ParsedGerberGeometry::Arc { width_nm, from, to, center_offset, counterclockwise } => NativeProjectArtifactPreviewPrimitive {
                exact_geometry: Some(serde_json::json!({"kind":"arc", "center_offset":center_offset,"counterclockwise":counterclockwise})),
                kind: "arc", aperture_diameter_nm: Some(*width_nm), aperture_width_nm: None, aperture_height_nm: None, tool: None, diameter_mm: None, points: preview_points(&[*from,*to]),
            },
            ParsedGerberGeometry::Region { points } => NativeProjectArtifactPreviewPrimitive {
                exact_geometry: None,
                kind: "region",
                aperture_diameter_nm: None,
                aperture_width_nm: None,
                aperture_height_nm: None,
                tool: None,
                diameter_mm: None,
                points: preview_points(points),
            },
        })
        .collect()
}

fn excellon_preview_primitives(
    inspection: &crate::NativeProjectExcellonDrillInspectionView,
) -> Vec<NativeProjectArtifactPreviewPrimitive> {
    let diameters: std::collections::BTreeMap<_, _> = inspection
        .tools
        .iter()
        .map(|t| (&t.tool, &t.diameter_mm))
        .collect();
    inspection
        .operations
        .iter()
        .take(MAX_PREVIEW_PRIMITIVES)
        .map(|(tool, path)| NativeProjectArtifactPreviewPrimitive {
            exact_geometry: None,
            kind: if path.end.is_some() {
                "drill_slot"
            } else {
                "drill_hit"
            },
            aperture_diameter_nm: None,
            aperture_width_nm: None,
            aperture_height_nm: None,
            tool: Some(tool.clone()),
            diameter_mm: Some(diameters[tool].to_string()),
            points: std::iter::once(path.start)
                .chain(path.end)
                .map(|(x_nm, y_nm)| NativeProjectArtifactPreviewPoint { x_nm, y_nm })
                .collect(),
        })
        .collect()
}

fn preview_points(
    points: &[eda_engine::ir::geometry::Point],
) -> Vec<NativeProjectArtifactPreviewPoint> {
    points
        .iter()
        .take(MAX_PREVIEW_POINTS_PER_PRIMITIVE)
        .map(|point| NativeProjectArtifactPreviewPoint {
            x_nm: point.x,
            y_nm: point.y,
        })
        .collect()
}

#[cfg(test)]
mod graphic_tests {
    use super::*;
    use eda_engine::ir::geometry::Point;
    #[test]
    fn exact_graphic_preview_retains_holes_and_arc_direction() {
        let geometries = vec![
            ParsedGerberGeometry::Flash {
                aperture: ParsedGerberAperture::Ring {
                    diameter_nm: 10_100_001,
                    hole_nm: 9_899_999,
                },
                position: Point::new(0, 0),
            },
            ParsedGerberGeometry::Flash {
                aperture: ParsedGerberAperture::Polygon {
                    outer: vec![Point::new(0, 0), Point::new(10, 0), Point::new(10, 10)],
                    holes: vec![vec![Point::new(2, 2), Point::new(4, 2), Point::new(4, 4)]],
                },
                position: Point::new(50, 50),
            },
            ParsedGerberGeometry::Arc {
                width_nm: 100001,
                from: Point::new(0, 0),
                to: Point::new(2_000_000, 0),
                center_offset: Point::new(1_000_000, 0),
                counterclockwise: false,
            },
        ];
        let preview = gerber_preview_primitives(&geometries);
        assert_eq!(
            preview[0].exact_geometry.as_ref().unwrap()["hole_nm"],
            9_899_999
        );
        assert_eq!(
            preview[1].exact_geometry.as_ref().unwrap()["holes"][0][0]["x"],
            2
        );
        assert_eq!(preview[1].points[0].x_nm, 50);
        assert_eq!(
            preview[2].exact_geometry.as_ref().unwrap()["center_offset"]["x"],
            1_000_000
        );
        assert_eq!(
            preview[2].exact_geometry.as_ref().unwrap()["counterclockwise"],
            false
        );
        assert_eq!(preview[2].points.len(), 2);
    }
}
