//! Replace only declared native pin stubs; electrical terminals stay immutable.
use super::*;
use crate::library_browser::symbol_geometry::pin_stub_points;

#[path = "native_pin_decoration.rs"]
mod decoration;

pub(super) fn project(
    graphics: &mut Vec<BoardGraphicPrimitive>,
    placed: &PlacedSymbol,
    symbol: &Symbol,
) -> Result<super::super::symbol_text::BodyBounds> {
    let mut bounds = super::super::symbol_text::BodyBounds::at(point_nm(placed.position));
    let prefix = format!("schematic-symbol-pin:{}:", placed.uuid);
    graphics.retain(|graphic| {
        !graphic
            .object_id
            .strip_prefix(&prefix)
            .and_then(|suffix| suffix.split_once(':'))
            .is_some_and(|(_, kind)| {
                matches!(
                    kind,
                    "inversion" | "clock" | "differential-first" | "differential-second"
                )
            })
    });
    for (index, pin) in placed.pins.iter().enumerate() {
        let Some((from, to, _, anchor)) = declared_stub(placed, pin, symbol)? else {
            continue;
        };
        let id = format!("schematic-symbol-pin:{}:{index}", placed.uuid);
        let decoration_start = graphics.len();
        let stop = decoration::append(graphics, &id, placed, pin.uuid, anchor)?.unwrap_or(to);
        bounds.include_graphics(&graphics[decoration_start..], schematic_stroke::PIN_LINE_NM);
        if from != to && from != stop {
            let radius = schematic_stroke::PIN_LINE_NM / 2;
            bounds.include(from, radius);
            bounds.include(stop, radius);
        }
        if from == to || from == stop {
            graphics.retain(|g| g.object_id != id);
        } else if let Some(graphic) = graphics.iter_mut().find(|g| g.object_id == id) {
            graphic.path = vec![from, stop];
        } else {
            graphics.push(BoardGraphicPrimitive {
                object_id: id,
                object_kind: "schematic_pin".into(),
                primitive_kind: "line".into(),
                source_object_uuid: pin.uuid.to_string(),
                layer_id: SCHEMATIC_SYMBOL_LAYER.into(),
                path: vec![from, stop],
                holes: Vec::new(),
                width_nm: Some(PIN_STROKE_NM),
            });
        }
    }
    Ok(bounds)
}

fn declared_stub<'a>(
    placed: &PlacedSymbol,
    pin: &eda_engine::schematic::SymbolPin,
    symbol: &'a Symbol,
) -> Result<
    Option<(
        PointNm,
        PointNm,
        [i128; 2],
        &'a eda_engine::pool::SymbolPinAnchor,
    )>,
> {
    let Some(identity) = pin.library_pin else {
        return Ok(None);
    };
    let mut matched = None;
    for anchor in symbol.pin_anchors.iter().filter(|a| a.pin == identity) {
        let terminal = display_point(
            anchor.position,
            placed.position,
            placed.rotation,
            placed.mirrored,
        )?;
        if terminal == point_nm(pin.position) {
            if matched.is_some() {
                return Ok(None);
            }
            matched = Some(anchor);
        }
    }
    let Some(anchor) = matched else {
        return Ok(None);
    };
    let Some((from, to)) = pin_stub_points(anchor) else {
        return Ok(None);
    };
    let transform = |p: PointNm| {
        display_point(
            Point { x: p.x, y: p.y },
            placed.position,
            placed.rotation,
            placed.mirrored,
        )
    };
    let from = transform(from)?;
    // A newer definition must never relocate a placed electrical connection.
    if from != point_nm(pin.position) {
        return Ok(None);
    }
    let to = transform(to)?;
    let direction = if from == to {
        use eda_engine::pool::SymbolPinOrientation::*;
        let vector = match anchor.style.orientation {
            Left => Point::new(-1_000_000, 0),
            Right => Point::new(1_000_000, 0),
            Up => Point::new(0, -1_000_000),
            Down => Point::new(0, 1_000_000),
        };
        let vector = display_point(vector, Point::new(0, 0), placed.rotation, placed.mirrored)?;
        [vector.x.into(), vector.y.into()]
    } else {
        [
            i128::from(to.x) - i128::from(from.x),
            i128::from(to.y) - i128::from(from.y),
        ]
    };
    Ok(Some((from, to, direction, anchor)))
}

pub(super) fn project_labels(
    scene: &mut BoardReviewSceneV1,
    body_start: usize,
    placed: &PlacedSymbol,
    symbol: &Symbol,
    style: super::native_pin_label_layout::LabelStyle,
) -> Result<()> {
    for (index, pin) in placed.pins.iter().enumerate() {
        if let Some((from, to, direction, _)) = declared_stub(placed, pin, symbol)? {
            super::native_pin_label_layout::project(
                scene,
                body_start,
                placed.uuid,
                index,
                pin,
                from,
                to,
                direction,
                style,
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "native_symbol_pins_tests.rs"]
mod tests;
