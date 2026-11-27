//! Footprint-local artwork with exact source anchors and a physical layer role.
use crate::{board::graphics::GraphicGeometry, ir::geometry::Point};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FootprintDrawingLayer {
    FrontSilkscreen,
    FrontFabrication,
    FrontAdhesive,
    BackAdhesive,
    BackSilkscreen,
    FrontCourtyard,
    BackCourtyard,
    BackFabrication,
    UserDrawings,
    UserComments,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FootprintCurve {
    Line {
        from: Point,
        to: Point,
    },
    Rectangle {
        from: Point,
        to: Point,
    },
    Circle {
        center: Point,
        radius: i64,
    },
    CircleThrough {
        center: Point,
        rim: Point,
    },
    Outline {
        vertices: Vec<Point>,
    },
    FilledRegion {
        vertices: Vec<Point>,
    },
    Arc {
        from: Point,
        midpoint: Point,
        to: Point,
    },
    FilledCircle {
        center: Point,
        radius: i64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FootprintDrawing {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub render_intent: Option<crate::text::TextRenderIntent>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emit_to_fabrication: Option<bool>,
    pub uuid: Uuid,
    pub layer: FootprintDrawingLayer,
    pub width: i64,
    pub curve: FootprintCurve,
}

impl FootprintCurve {
    pub fn projected_geometry(
        &self,
        mut transform: impl FnMut(Point) -> Result<Point, crate::error::EngineError>,
    ) -> Result<Vec<GraphicGeometry>, crate::error::EngineError> {
        Ok(vec![match *self {
            Self::CircleThrough { center, rim } => {
                // Rotate the exact integer radius vector in quarter turns. Two
                // semicircles share the authored centre even when its radius
                // has no integer-nanometre representation.
                let dx = i128::from(rim.x) - i128::from(center.x);
                let dy = i128::from(rim.y) - i128::from(center.y);
                if dx == 0 && dy == 0 {
                    return Err(crate::error::EngineError::Validation(
                        "zero radius circle".into(),
                    ));
                }
                let mut points = Vec::with_capacity(4);
                let coord = |base: i64, offset| {
                    i64::try_from(i128::from(base) + offset).map_err(|_| {
                        crate::error::EngineError::Validation("circle extent overflow".into())
                    })
                };
                for (x, y) in [(dx, dy), (-dy, dx), (-dx, -dy), (dy, -dx)] {
                    points.push(transform(Point::new(
                        coord(center.x, x)?,
                        coord(center.y, y)?,
                    ))?);
                }
                return Ok(vec![
                    GraphicGeometry::Arc {
                        from: points[0],
                        midpoint: points[1],
                        to: points[2],
                    },
                    GraphicGeometry::Arc {
                        from: points[2],
                        midpoint: points[3],
                        to: points[0],
                    },
                ]);
            }
            Self::Line { from, to } => GraphicGeometry::Line {
                from: transform(from)?,
                to: transform(to)?,
            },
            Self::Rectangle { from, to } => GraphicGeometry::Rectangle {
                from: transform(from)?,
                to: transform(to)?,
                filled: false,
            },
            Self::Circle { center, radius } => GraphicGeometry::Circle {
                center: transform(center)?,
                radius,
                filled: false,
            },
            Self::Outline { ref vertices } | Self::FilledRegion { ref vertices } => {
                GraphicGeometry::Polygon {
                    outer: vertices
                        .iter()
                        .copied()
                        .map(&mut transform)
                        .collect::<Result<_, _>>()?,
                    holes: Vec::new(),
                    filled: matches!(self, Self::FilledRegion { .. }),
                }
            }
            Self::Arc { from, midpoint, to } => GraphicGeometry::Arc {
                from: transform(from)?,
                midpoint: transform(midpoint)?,
                to: transform(to)?,
            },
            Self::FilledCircle { center, radius } => GraphicGeometry::Circle {
                center: transform(center)?,
                radius,
                filled: true,
            },
        }])
    }
}

#[derive(Default)]
pub struct FootprintDrawingProjection {
    pub graphics: Vec<crate::board::graphics::BoardGraphic>,
    pub unavailable: Vec<super::ArtworkRangeFinding>,
    pub unassigned_mechanical: Vec<Uuid>,
}

/// Project the retained local anchors for this placement. Fabrication drawings
/// are visible on a declared fabrication layer and never enter silkscreen CAM.
pub fn placed_footprint_drawings(
    drawings: &[FootprintDrawing],
    package: &crate::board::PlacedPackage,
    stackup: &crate::board::Stackup,
) -> Result<FootprintDrawingProjection, crate::error::EngineError> {
    use crate::board::{StackupLayerType as T, graphics::BoardGraphic};
    use crate::error::EngineError::Validation;
    if drawings.is_empty() {
        return Ok(FootprintDrawingProjection::default());
    }
    let mut copper = stackup.layers.iter().filter(|l| l.layer_type == T::Copper);
    let front = copper
        .next()
        .ok_or_else(|| Validation("footprint drawing lacks an exterior copper layer".into()))?;
    let back = front.id != package.layer;
    if back && copper.last().is_none_or(|layer| layer.id != package.layer) {
        return Err(Validation(
            "footprint drawing placement is outside the exterior faces".into(),
        ));
    }
    let mut result = FootprintDrawingProjection::default();
    let mut ids = std::collections::HashSet::new();
    for drawing in drawings {
        if drawing.uuid.is_nil() || !ids.insert(drawing.uuid) {
            return Err(Validation(
                "invalid or duplicate footprint drawing UUID".into(),
            ));
        }
        if let Some(mut finding) = drawing.range_finding(back) {
            for point in &mut finding.anchors {
                *point = crate::substrate::component_pad_source::place_cardinal_point(
                    *point, package, back,
                )?;
            }
            result.unavailable.push(finding);
            continue;
        }
        let geometries = drawing.curve.projected_geometry(|p| {
            crate::substrate::component_pad_source::place_cardinal_point(p, package, back)
        })?;
        for geometry in &geometries {
            geometry.validate().map_err(|e| {
                Validation(format!("invalid footprint drawing {}: {e:?}", drawing.uuid))
            })?;
            if drawing.width < 0 || (drawing.width == 0 && !geometry.filled()) {
                return Err(Validation(format!(
                    "invalid footprint drawing {} stroke",
                    drawing.uuid
                )));
            }
        }
        let mut candidates = stackup
            .layers
            .iter()
            .filter(|l| drawing.layer.matches_board_layer(back, l));
        let layer = match (candidates.next(), candidates.next()) {
            (Some(l), None) => l.id,
            (None, None)
                if matches!(
                    drawing.layer,
                    FootprintDrawingLayer::FrontFabrication
                        | FootprintDrawingLayer::BackFabrication
                        | FootprintDrawingLayer::FrontCourtyard
                        | FootprintDrawingLayer::BackCourtyard
                        | FootprintDrawingLayer::UserDrawings
                        | FootprintDrawingLayer::FrontAdhesive
                        | FootprintDrawingLayer::BackAdhesive
                        | FootprintDrawingLayer::UserComments
                ) =>
            {
                result.unassigned_mechanical.push(drawing.uuid);
                continue;
            }
            _ => {
                return Err(Validation(format!(
                    "footprint drawing {} lacks an unambiguous {:?} layer on its placed face",
                    drawing.uuid, drawing.layer
                )));
            }
        };
        let first_id = Uuid::new_v5(&package.uuid, drawing.uuid.as_bytes());
        for (ordinal, geometry) in geometries.into_iter().enumerate() {
            let graphic = BoardGraphic {
                artwork_origin: None,
                uuid: if ordinal == 0 {
                    first_id
                } else {
                    Uuid::new_v5(&first_id, b"second-semicircle")
                },
                width: drawing.width,
                layer,
                import_key: None,
                geometry,
            };
            graphic.validate().map_err(|e| {
                Validation(format!(
                    "invalid placed footprint drawing {}: {e:?}",
                    drawing.uuid
                ))
            })?;
            result.graphics.push(graphic);
        }
    }
    Ok(result)
}

impl FootprintDrawingLayer {
    pub fn matches_board_layer(self, back: bool, l: &crate::board::StackupLayer) -> bool {
        use crate::board::StackupLayerType as T;
        let silk_names: &[&str] = if back ^ (self == FootprintDrawingLayer::BackSilkscreen) {
            &["B.SilkS", "Bottom Silk", "Bottom Silkscreen"]
        } else {
            &["F.SilkS", "Top Silk", "Top Silkscreen"]
        };
        match self {
            FootprintDrawingLayer::FrontSilkscreen | FootprintDrawingLayer::BackSilkscreen => {
                l.layer_type == T::Silkscreen
                    && silk_names
                        .iter()
                        .any(|name| name.eq_ignore_ascii_case(&l.name))
            }
            FootprintDrawingLayer::FrontCourtyard | FootprintDrawingLayer::BackCourtyard => {
                l.artwork_function()
                    == Some(crate::board::ArtworkFunction::boundary(
                        back ^ (self == FootprintDrawingLayer::BackCourtyard),
                    ))
            }
            FootprintDrawingLayer::FrontAdhesive | FootprintDrawingLayer::BackAdhesive => {
                let names = if back ^ (self == FootprintDrawingLayer::BackAdhesive) {
                    ["B.Adhes", "B.Adhesive"]
                } else {
                    ["F.Adhes", "F.Adhesive"]
                };
                l.layer_type == T::Mechanical
                    && names.iter().any(|name| l.name.eq_ignore_ascii_case(name))
            }
            FootprintDrawingLayer::UserComments | FootprintDrawingLayer::UserDrawings => {
                let names = if self == FootprintDrawingLayer::UserComments {
                    ["Cmts.User", "User.Comments"]
                } else {
                    ["Dwgs.User", "User.Drawings"]
                };
                l.layer_type == T::Mechanical
                    && names.iter().any(|name| l.name.eq_ignore_ascii_case(name))
            }
            FootprintDrawingLayer::FrontFabrication | FootprintDrawingLayer::BackFabrication => {
                l.artwork_function()
                    == Some(crate::board::ArtworkFunction::assembly(
                        back ^ (self == FootprintDrawingLayer::BackFabrication),
                    ))
            }
        }
    }
}
