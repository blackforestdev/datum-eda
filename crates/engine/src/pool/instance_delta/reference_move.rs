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

pub(crate) fn build(
    model: &DesignModel,
    provenance: WriteProvenance,
    component: Uuid,
    element: Uuid,
    local: Point,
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
                options, position, ..
            } if options.uuid == Some(element)
                && options.placement_field == Some(PlacementTextField::Reference) =>
            {
                Some(*position)
            }
            _ => None,
        });
    let (original, edit) = if let Some(point) = matched.next() {
        if matched.next().is_some() {
            return Err(invalid("Ambiguous reference text occurrence"));
        }
        let mut point = point;
        if let Some(ElementDelta {
            edit:
                ElementEdit::Text {
                    visible,
                    local_position,
                    element_offset,
                    ..
                },
            ..
        }) = prior
        {
            if *visible == Some(false) {
                return Err(invalid("This reference is hidden"));
            }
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
        (
            point,
            ElementEdit::Text {
                local_position: Some(local),
                element_offset: None,
                height_nm: None,
                rotation: None,
                visible: None,
            }
            .overlay(prior),
        )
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
        let point = match prior {
            Some(ElementDelta {
                edit: ElementEdit::RecoveredReferencePosition { local_position },
                ..
            }) => *local_position,
            _ => binding.position,
        };
        (
            point,
            ElementEdit::RecoveredReferencePosition {
                local_position: local,
            },
        )
    };
    if local == original {
        return Err(invalid("Reference anchor is unchanged"));
    }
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
