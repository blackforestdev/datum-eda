//! Native pin marks are schematic graphics, independent of the electrical terminal.
use super::*;
use eda_engine::pool::{
    SymbolPinAnchor, SymbolPinDecoration as Mark, SymbolPinOrientation as Face,
};

pub(super) fn append(
    graphics: &mut Vec<BoardGraphicPrimitive>,
    id: &str,
    placed: &PlacedSymbol,
    pin: Uuid,
    anchor: &SymbolPinAnchor,
) -> Result<Option<PointNm>> {
    if anchor.style.decoration == Mark::None {
        return Ok(None);
    }
    let (_, end) = pin_stub_points(anchor).context("Missing pin stub for native decoration")?;
    let (dx, dy): (i128, i128) = match anchor.style.orientation {
        Face::Right => (1, 0),
        Face::Left => (-1, 0),
        Face::Up => (0, -1),
        Face::Down => (0, 1),
    };
    let local = |along: i64, across: i64| -> Result<Point> {
        let a = i128::from(along);
        let b = i128::from(across);
        Ok(Point::new(
            (i128::from(end.x) + a * dx - b * dy).try_into()?,
            (i128::from(end.y) + a * dy + b * dx).try_into()?,
        ))
    };
    let transform = |p: Point| display_point(p, placed.position, placed.rotation, placed.mirrored);
    let mut add = |kind: &str, path: Vec<PointNm>| {
        graphics.push(BoardGraphicPrimitive {
            object_id: format!("{id}:{kind}"),
            object_kind: "schematic_pin".into(),
            primitive_kind: "polyline".into(),
            source_object_uuid: pin.to_string(),
            layer_id: SCHEMATIC_SYMBOL_LAYER.into(),
            path,
            holes: Vec::new(),
            width_nm: Some(PIN_STROKE_NM),
        });
    };
    let inverted = matches!(
        anchor.style.decoration,
        Mark::Inverted | Mark::InvertedClock | Mark::ActiveLow
    );
    let mut stop = None;
    if inverted {
        let length = anchor.style.length_nm.unwrap_or_default();
        let radius = if length == 0 {
            2 * PIN_STROKE_NM
        } else {
            (length / 2).clamp(1, 2 * PIN_STROKE_NM)
        };
        let center = local(-radius, 0)?;
        let path = arc_path_points(eda_engine::ir::geometry::Arc {
            center,
            radius,
            start_angle: 0,
            end_angle: 3600,
        })
        .into_iter()
        .map(|p| transform(Point::new(p.x, p.y)))
        .collect::<Result<Vec<_>>>()?;
        add("inversion", path);
        stop = Some(transform(local(-2 * radius, 0)?)?);
    }
    if matches!(
        anchor.style.decoration,
        Mark::Clock | Mark::InvertedClock | Mark::EdgeTriggered
    ) {
        let side = 3 * PIN_STROKE_NM;
        let path = [local(0, -side)?, local(side, 0)?, local(0, side)?]
            .into_iter()
            .map(transform)
            .collect::<Result<Vec<_>>>()?;
        add("clock", path);
    }
    if anchor.style.decoration == Mark::Differential {
        let step = PIN_STROKE_NM;
        for (kind, along) in [("differential-first", 0), ("differential-second", 3 * step)] {
            let path = [local(along, step)?, local(along + 2 * step, -step)?]
                .into_iter()
                .map(transform)
                .collect::<Result<Vec<_>>>()?;
            add(kind, path);
        }
    }
    Ok(stop)
}
