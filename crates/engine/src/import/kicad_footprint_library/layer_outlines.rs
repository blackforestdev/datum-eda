//! Stroked source artwork whose layer is defined relative to the package face.
use super::{Node, Result, point, refusal};
use crate::{ir::geometry::Point, pool::FootprintCurve};

pub(super) fn convert(
    node: &Node,
    tag: &str,
    layer: &str,
    filled: bool,
    edges: &mut Vec<(Point, Point)>,
) -> Result<FootprintCurve> {
    let courtyard = matches!(layer, "F.CrtYd" | "B.CrtYd");
    if filled && courtyard {
        return Err(refusal(
            "filled courtyard artwork requires an explicit boundary interpretation",
        ));
    }
    let start = |tag| point(node.required_child(tag)?);
    let curve = match tag {
        "fp_line" => {
            let (from, to) = (start("start")?, start("end")?);
            if courtyard {
                edges.push((from, to));
            }
            FootprintCurve::Line { from, to }
        }
        "fp_rect" => {
            let (from, to) = (start("start")?, start("end")?);
            let corners = [from, Point::new(to.x, from.y), to, Point::new(from.x, to.y)];
            if filled {
                return Ok(FootprintCurve::FilledRegion {
                    vertices: corners.to_vec(),
                });
            }
            if courtyard {
                edges.extend(corners.into_iter().zip(corners.into_iter().cycle().skip(1)));
            }
            FootprintCurve::Rectangle { from, to }
        }
        "fp_poly" => {
            let mut vertices = node
                .required_child("pts")?
                .items()
                .iter()
                .skip(1)
                .map(|xy| {
                    if xy.tag() != Some("xy") || xy.items().len() != 3 {
                        return Err(refusal("unsupported polygon vertex"));
                    }
                    point(xy)
                })
                .collect::<Result<Vec<_>>>()?;
            if vertices.first() == vertices.last() {
                vertices.pop();
            }
            if courtyard {
                edges.extend(
                    vertices
                        .iter()
                        .copied()
                        .zip(vertices.iter().copied().cycle().skip(1)),
                );
            }
            if filled {
                FootprintCurve::FilledRegion { vertices }
            } else {
                FootprintCurve::Outline { vertices }
            }
        }
        "fp_circle" => {
            let (center, end) = (start("center")?, start("end")?);
            let dx = u128::from(center.x.abs_diff(end.x));
            let dy = u128::from(center.y.abs_diff(end.y));
            let squared = dx
                .checked_mul(dx)
                .and_then(|a| dy.checked_mul(dy)?.checked_add(a))
                .ok_or_else(|| refusal("circle range"))?;
            let r = squared.isqrt();
            if r == 0 {
                return Err(refusal("zero radius circle"));
            }
            if r * r != squared {
                if filled {
                    return Err(refusal(
                        "filled circle radius is not exact integer nanometres",
                    ));
                }
                FootprintCurve::CircleThrough { center, rim: end }
            } else {
                let radius = i64::try_from(r).map_err(|_| refusal("circle radius range"))?;
                if filled {
                    FootprintCurve::FilledCircle { center, radius }
                } else {
                    FootprintCurve::Circle { center, radius }
                }
            }
        }
        _ => return Err(refusal("unsupported stroked geometry")),
    };
    Ok(curve)
}
