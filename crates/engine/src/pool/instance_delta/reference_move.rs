//! Direct manipulation of one proved, visible package-owned Reference.
use super::*;
use crate::{
    api::native_write::context::{BatchComposer, PreparedWrite, WriteProvenance},
    pool::footprint_annotation::PlacementTextField,
    substrate::{DesignModel, SourceShardKind, library_asset_resolver::placement_text::References},
};

pub(super) fn historical_match(
    model: &DesignModel,
    board: &Value,
    part: &PlacedPackage,
    stack: &Stackup,
    footprint: Uuid,
    element: Uuid,
) -> Result<bool, EngineError> {
    let mut cache = References::new(model).ok();
    Ok(
        legacy_reference::bindings(model, board, part, stack, &mut cache)?
            .iter()
            .any(|b| b.footprint == footprint && b.element == element),
    )
}

pub(crate) enum ReferenceEdit {
    Position(Point),
    RotateClockwise,
}

pub(crate) fn build(
    model: &DesignModel,
    provenance: WriteProvenance,
    component: Uuid,
    element: Uuid,
    change: ReferenceEdit,
) -> Result<PreparedWrite, EngineError> {
    let board = model.materialized_source_shard_value(SourceShardKind::BoardRoot)?;
    let key = component.to_string();
    let raw = &board["packages"][&key];
    let part: PlacedPackage = serde_json::from_value(raw.clone())?;
    if part.uuid != component || part.locked {
        return Err(invalid("The selected footprint is missing or locked"));
    }
    let stack: Stackup = serde_json::from_value(board["stackup"].clone())?;
    let fp = source(model, &board, component)?;
    fp.validate_annotations()?;
    let previous = selected(raw)?.remove(&element);
    let prior = previous.as_ref().filter(|d| d.footprint == fp.uuid);
    let mut matched = fp
        .silkscreen
        .iter()
        .chain(&fp.fab)
        .chain(&fp.assembly)
        .chain(&fp.mechanical)
        .filter_map(|p| match p {
            Primitive::Text {
                options,
                position,
                rotation,
                ..
            } if options.uuid == Some(element)
                && options.placement_field == Some(PlacementTextField::Reference) =>
            {
                Some((*position, *rotation))
            }
            _ => None,
        });
    let edit = if let Some((mut point, mut angle)) = matched.next() {
        if matched.next().is_some() {
            return Err(invalid("Ambiguous reference text occurrence"));
        }

        if let Some(ElementDelta {
            edit:
                ElementEdit::Text {
                    visible,
                    local_position,
                    element_offset,
                    rotation,
                    ..
                },
            ..
        }) = prior
        {
            if *visible == Some(false) {
                return Err(invalid("This reference is hidden"));
            }
            angle = rotation.unwrap_or(angle);
            if let Some(anchor) = local_position {
                point = *anchor;
            }
            if let Some(offset) = element_offset {
                point = Point::new(
                    point
                        .x
                        .checked_add(offset.x)
                        .ok_or_else(|| invalid("Reference offset overflow"))?,
                    point
                        .y
                        .checked_add(offset.y)
                        .ok_or_else(|| invalid("Reference offset overflow"))?,
                );
            }
        }
        let (local_position, rotation) = change.apply(point, angle)?;
        ElementEdit::Text {
            local_position,
            rotation,
            element_offset: None,
            height_nm: None,
            visible: None,
        }
        .overlay(prior)
    } else {
        let mut cache = References::new(model).ok();
        let bindings = legacy_reference::bindings(model, &board, &part, &stack, &mut cache)?;
        let mut matching = bindings
            .iter()
            .filter(|b| b.footprint == fp.uuid && b.element == element);
        let binding = matching
            .next()
            .ok_or_else(|| invalid("The selected text has no proved Reference binding"))?;
        if matching.next().is_some() {
            return Err(invalid("Ambiguous historical reference occurrence"));
        }
        let (anchor, angle) = match prior.map(|delta| &delta.edit) {
            Some(ElementEdit::RecoveredReferencePosition {
                local_position,
                rotation,
            }) => (*local_position, *rotation),
            _ => (None, None),
        };
        let (local_position, rotation) = change.apply(
            anchor.unwrap_or(binding.position),
            angle.unwrap_or(binding.rotation),
        )?;
        ElementEdit::RecoveredReferencePosition {
            local_position: local_position.or(anchor),
            rotation: rotation.or(angle),
        }
    };
    let value = Some(ElementDelta {
        footprint: fp.uuid,
        edit,
    });
    BatchComposer::compose(model, provenance)
        .push_op(crate::substrate::Operation::SetFootprintElementOverride {
            package_id: component,
            element_id: element,
            previous,
            value,
        })
        .primary_object(component)
        .finish()
}

impl ReferenceEdit {
    fn apply(
        &self,
        position: Point,
        angle: i32,
    ) -> Result<(Option<Point>, Option<i32>), EngineError> {
        match *self {
            Self::Position(local) if local == position => {
                Err(invalid("Reference anchor is unchanged"))
            }
            Self::Position(local) => Ok((Some(local), None)),
            // Text uses Cartesian Y-up, with positive angles counterclockwise.
            Self::RotateClockwise => Ok((None, Some((angle.rem_euclid(360) + 270) % 360))),
        }
    }
}
