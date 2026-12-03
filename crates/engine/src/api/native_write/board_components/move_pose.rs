//! Atomic footprint placement, including preserved board-coordinate pad records.
use super::*;
use crate::ir::geometry::Point;
use serde_json::Value;

pub(super) fn build(
    model: &DesignModel,
    provenance: WriteProvenance,
    package_id: Uuid,
    destination: Point,
    turns: u8,
) -> Result<PreparedWrite, EngineError> {
    if turns == 0 {
        return build_edit_board_package(
            model,
            provenance,
            package_id,
            BoardPackageEdit::Position {
                x: destination.x,
                y: destination.y,
            },
        );
    }
    if turns > 3 {
        return Err(EngineError::Validation(
            "Expected one to three clockwise quarter-turns".into(),
        ));
    }
    let board = model.materialized_source_shard_value(SourceShardKind::BoardRoot)?;
    let key = package_id.to_string();
    let package: PlacedPackage = serde_json::from_value(
        board["packages"]
            .get(&key)
            .ok_or(EngineError::NotFound {
                object_type: "board package",
                uuid: package_id,
            })?
            .clone(),
    )?;
    if package.locked {
        return Err(EngineError::Operation(
            "Cannot rotate a locked Footprint".into(),
        ));
    }
    let angle = i32::from(turns) * 90;
    let rotation = (package.rotation.rem_euclid(360) + angle).rem_euclid(360);
    let has_bound_pads = board["component_pads"][&key]
        .as_array()
        .is_some_and(|pads| {
            pads.iter().any(|pad| {
                pad.get("source_binding")
                    .is_some_and(|binding| !binding.is_null())
            })
        });
    if has_bound_pads && rotation % 90 != 0 && rotation != 30 {
        return Err(EngineError::Validation(
            "Exact placed pad geometry is unavailable at the requested footprint angle".into(),
        ));
    }

    let mut batch = BatchComposer::compose(model, provenance);
    if package.position != destination {
        batch = batch.push_op(Operation::SetBoardPackagePosition {
            package_id,
            x: destination.x,
            y: destination.y,
        });
    }
    batch = batch.push_op(Operation::SetBoardPackageRotation {
        package_id,
        rotation,
    });
    // Bound pad geometry is projected from its footprint-local source. Only the
    // older explicitly placed board pads need their own world-space postimage.
    if let Some(pads) = board["pads"].as_object() {
        for row in pads
            .values()
            .filter(|row| row["package"].as_str() == Some(&key))
        {
            let pad: crate::board::PlacedPad = serde_json::from_value(row.clone())?;
            let point = quarter_turn_point(pad.position, package.position, destination, turns)?;
            let mut raw = row.clone();
            raw["position"]["x"] = Value::from(point.x);
            raw["position"]["y"] = Value::from(point.y);
            raw["rotation"] = Value::from((pad.rotation.rem_euclid(360) + angle).rem_euclid(360));
            batch = batch.push_op(Operation::SetBoardPad {
                pad_id: pad.uuid,
                pad: raw,
            });
        }
    }
    batch.primary_object(package_id).finish()
}

fn quarter_turn_point(
    point: Point,
    origin: Point,
    destination: Point,
    turns: u8,
) -> Result<Point, EngineError> {
    let x = i128::from(point.x) - i128::from(origin.x);
    let y = i128::from(point.y) - i128::from(origin.y);
    let (x, y) = match turns {
        1 => (-y, x),
        2 => (-x, -y),
        3 => (y, -x),
        _ => unreachable!("validated quarter-turn"),
    };
    let coordinate = |delta: i128, origin: i64| {
        i64::try_from(delta + i128::from(origin))
            .map_err(|_| EngineError::Validation("Rotated pad exceeds native coordinates".into()))
    };
    Ok(Point::new(
        coordinate(x, destination.x)?,
        coordinate(y, destination.y)?,
    ))
}

#[cfg(test)]
mod tests;
