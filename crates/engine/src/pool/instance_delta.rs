//! Design-owned changes to identified occurrences of an exact library footprint.
mod admission;
pub mod copper;
mod legacy_reference;
mod reference_move;
use super::{Footprint, FootprintDrawing, Primitive};
use crate::{
    board::{PlacedPackage, Stackup, StackupLayerType, graphics::BoardGraphic},
    error::EngineError,
    ir::geometry::Point,
};
pub(crate) use admission::retain_non_element_changes;
pub(crate) use reference_move::{ReferenceEdit, build as edit_reference};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ElementEdit {
    /// Reference proved from an exact historical import whose native row lost its UUID.
    RecoveredReferencePosition {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        local_position: Option<Point>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rotation: Option<i32>,
    },
    ReassignLayer {
        layer: i32,
    },
    Text {
        /// Explicit local anchor, independent of the element's position.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        local_position: Option<Point>,
        /// Explicit displacement relative to this element on the pinned revision.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        element_offset: Option<Point>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height_nm: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rotation: Option<i32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        visible: Option<bool>,
    },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ElementDelta {
    pub footprint: Uuid,
    pub edit: ElementEdit,
}
pub type ElementDeltas = BTreeMap<Uuid, ElementDelta>;

fn invalid(msg: &str) -> EngineError {
    EngineError::Validation(msg.to_owned())
}

impl ElementEdit {
    pub fn overlay(self, prior: Option<&ElementDelta>) -> Self {
        if let (
            Self::Text {
                local_position: new_local,
                element_offset: new_offset,
                height_nm: new_height,
                rotation: new_rotation,
                visible: new_visible,
            },
            Some(ElementDelta {
                edit:
                    Self::Text {
                        local_position,
                        element_offset,
                        height_nm,
                        rotation,
                        visible,
                    },
                ..
            }),
        ) = (&self, prior)
        {
            let replace_anchor = new_local.is_some() || new_offset.is_some();
            return Self::Text {
                local_position: if replace_anchor {
                    *new_local
                } else {
                    *local_position
                },
                element_offset: if replace_anchor {
                    *new_offset
                } else {
                    *element_offset
                },
                height_nm: new_height.or(*height_nm),
                rotation: new_rotation.or(*rotation),
                visible: new_visible.or(*visible),
            };
        }
        self
    }
    pub fn matches(&self, fp: &Footprint, element: Uuid) -> bool {
        match self {
            Self::RecoveredReferencePosition { .. } => false, // requires placement receipt evidence
            Self::ReassignLayer { .. } => fp.drawings.iter().any(|d| d.uuid == element),
            Self::Text { .. } => fp
                .silkscreen
                .iter()
                .chain(&fp.fab)
                .chain(&fp.assembly)
                .chain(&fp.mechanical)
                .any(|p| matches!(p,Primitive::Text{options,..} if options.uuid==Some(element))),
        }
    }
    pub fn validate(&self, stack: &Stackup) -> Result<(), EngineError> {
        match self {
            Self::RecoveredReferencePosition {
                local_position: None,
                rotation: None,
            } => return Err(invalid("Reference edit requires a position or rotation")),
            Self::RecoveredReferencePosition { .. } => (),
            Self::ReassignLayer { layer } => {
                let selected = stack
                    .layers
                    .iter()
                    .filter(|l| l.id == *layer)
                    .collect::<Vec<_>>();
                if !matches!(selected.as_slice(),[l] if l.layer_type!=StackupLayerType::Dielectric)
                {
                    return Err(invalid("Select a declared artwork layer"));
                }
            }
            Self::Text {
                local_position,
                element_offset,
                height_nm,
                rotation,
                visible,
            } => {
                if local_position.is_some() && element_offset.is_some() {
                    return Err(invalid("Select one position anchor for this text"));
                }
                if [
                    local_position.is_some(),
                    element_offset.is_some(),
                    height_nm.is_some(),
                    rotation.is_some(),
                    visible.is_some(),
                ]
                .into_iter()
                .all(|v| !v)
                {
                    return Err(invalid("Choose at least one text property"));
                }
                if height_nm.is_some_and(|h| h <= 0) {
                    return Err(invalid("Text height must be positive"));
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Serialize)]
pub struct ElementStatus {
    pub component: Uuid,
    pub element: Uuid,
    pub delta: ElementDelta,
    pub status: &'static str,
}

pub fn selected(package: &Value) -> Result<ElementDeltas, EngineError> {
    match package.get("footprint_overrides") {
        Some(raw) => Ok(serde_json::from_value(raw.clone())?),
        None => Ok(ElementDeltas::new()),
    }
}

pub fn resolve_drawing(
    footprint: Uuid,
    drawing: &FootprintDrawing,
    part: &PlacedPackage,
    stack: &Stackup,
    process: Option<&super::process::ProcessSourceCapability>,
    delta: &ElementDelta,
) -> Result<Vec<BoardGraphic>, EngineError> {
    let ElementEdit::ReassignLayer { layer } = delta.edit else {
        return Err(invalid("Incompatible drawing override"));
    };
    if footprint != delta.footprint {
        return Err(invalid("Override belongs to another footprint"));
    }
    delta.edit.validate(stack)?;
    let first = stack
        .layers
        .iter()
        .find(|l| l.layer_type == StackupLayerType::Copper)
        .ok_or_else(|| invalid("Missing exterior copper"))?;
    let placement_back = part.layer != first.id;
    let mut layers = vec![layer];
    if stack
        .layers
        .iter()
        .any(|l| l.id == layer && l.layer_type == StackupLayerType::Copper)
    {
        let cap = process
            .ok_or_else(|| invalid("Copper mark requires its face's solder mask association"))?;
        cap.validate(stack)?;
        let face = [&cap.front, &cap.back]
            .into_iter()
            .find(|f| f.copper_layer == layer)
            .ok_or_else(|| invalid("Exposed copper mark requires an exterior copper face"))?;
        layers.push(face.mask_layer.ok_or_else(|| {
            invalid("Exposed copper mark requires a mask opening on the same face")
        })?);
    }
    let geometry = drawing.curve.projected_geometry(|p| {
        crate::substrate::component_pad_source::place_cardinal_point(p, part, placement_back)
    })?;
    let base = Uuid::new_v5(&part.uuid, drawing.uuid.as_bytes());
    let mut result = Vec::new();
    for (n, layer) in layers.into_iter().enumerate() {
        let root = if n == 0 {
            base
        } else {
            Uuid::new_v5(&base, b"mask-opening")
        };
        for (ordinal, g) in geometry.iter().enumerate() {
            let uuid = if ordinal == 0 {
                root
            } else {
                Uuid::new_v5(&root, b"second-semicircle")
            };
            let graphic = BoardGraphic {
                uuid,
                layer,
                width: drawing.width,
                geometry: g.clone(),
                artwork_origin: None,
                import_key: None,
            };
            graphic
                .validate()
                .map_err(|e| invalid(&format!("Invalid reassigned artwork: {e:?}")))?;
            result.push(graphic)
        }
    }
    Ok(result)
}

pub(crate) fn apply(
    board: &mut Value,
    package: Uuid,
    element: Uuid,
    previous: &Option<ElementDelta>,
    value: &Option<ElementDelta>,
) -> Result<(), EngineError> {
    if element.is_nil() || previous == value {
        return Err(invalid(
            "Element override needs a distinct preimage and value",
        ));
    }
    let key = package.to_string();
    let mut changes = selected(&board["packages"][&key])?;
    if changes.get(&element) != previous.as_ref() {
        return Err(invalid("Placed element override preimage changed"));
    }
    if let Some(new) = value {
        // Admission on the actual board checked the layer and footprint. History
        // replay has only this package and its accepted, reversible operations.
        changes.insert(element, new.clone());
    } else {
        changes.remove(&element);
    }
    let placed = board["packages"]
        .get_mut(&key)
        .and_then(Value::as_object_mut)
        .ok_or_else(|| invalid("Missing placed package"))?;
    if changes.is_empty() {
        placed.remove("footprint_overrides");
    } else {
        placed.insert("footprint_overrides".into(), serde_json::to_value(changes)?);
    }
    Ok(())
}

/// Resolve artwork against the placed source. Missing identities stay in the
/// design's override map, so a later adoption can restore the correspondence.
pub fn placed_drawings(
    footprint: &Footprint,
    raw_package: &Value,
    stack: &Stackup,
    process: Option<&super::process::ProcessSourceCapability>,
) -> Result<super::FootprintDrawingProjection, EngineError> {
    let part: PlacedPackage = serde_json::from_value(raw_package.clone())?;
    let changes = selected(raw_package)?;
    let drawings = footprint.fabrication_drawings();
    if changes.is_empty() && footprint.fabrication.copper.copper_shapes.is_empty() {
        return super::placed_footprint_drawings(&drawings, &part, stack);
    }
    let mut unchanged = Vec::new();
    let mut modified = Vec::new();
    for drawing in drawings.iter() {
        if let Some(delta) = changes.get(&drawing.uuid).filter(|d| {
            d.footprint == footprint.uuid && matches!(d.edit, ElementEdit::ReassignLayer { .. })
        }) {
            modified.extend(resolve_drawing(
                footprint.uuid,
                drawing,
                &part,
                stack,
                process,
                delta,
            )?);
        } else {
            unchanged.push(drawing.clone());
        }
    }
    let mut result = super::placed_footprint_drawings(&unchanged, &part, stack)?;
    result.graphics.extend(modified);
    result
        .graphics
        .extend(footprint.fabrication.copper.placed(&part, stack)?);
    Ok(result)
}

/// Apply presentation changes to a disposable snapshot. Positions are local to
/// the package, so the normal placement transform still runs exactly once.
pub fn project_text(
    model: &crate::substrate::DesignModel,
    board: &mut Value,
) -> Result<(), EngineError> {
    // Projection markers from a persisted row cannot supply source identity.
    for name in ["component_silkscreen_texts", "component_mechanical_texts"] {
        if let Some(sets) = board.get_mut(name).and_then(Value::as_object_mut) {
            for row in sets
                .values_mut()
                .filter_map(Value::as_array_mut)
                .flatten()
                .filter_map(Value::as_object_mut)
            {
                row.remove("placed_reference_element");
            }
        }
    }
    let legacy = legacy_reference::overlays(model, board)?;
    let Some(packages) = board.get("packages").and_then(Value::as_object) else {
        return Ok(());
    };
    let mut selected_packages = Vec::new();
    for (key, raw) in packages {
        let existing_texts = board["component_silkscreen_texts"]
            .get(key)
            .and_then(Value::as_array);
        let raw_fp = board["component_footprint_sources"].get(key);
        let stable_texts = existing_texts.is_some_and(|rows| {
            rows.iter()
                .any(|r| r.pointer("/source_style/uuid").is_some())
        }) || raw_fp.is_some_and(|fp| {
            ["silkscreen", "fab", "assembly", "mechanical"]
                .iter()
                .any(|k| {
                    fp[*k]
                        .as_array()
                        .is_some_and(|rows| rows.iter().any(|r| r.pointer("/Text/uuid").is_some()))
                })
        });
        let changes = selected(raw)?;
        if !stable_texts
            && changes
                .values()
                .all(|d| matches!(d.edit, ElementEdit::RecoveredReferencePosition { .. }))
        {
            continue;
        }
        let component = Uuid::parse_str(key).map_err(|_| invalid("Invalid placement identity"))?;
        if changes.is_empty()
            && raw_fp.is_none()
            && crate::substrate::component_pad_source::placement_producer(model, component)?
                .is_none()
        {
            continue;
        }
        let fp = source(model, board, component)?;
        let placement: PlacedPackage = serde_json::from_value(raw.clone())?;
        selected_packages.push((key.clone(), fp, placement, changes));
    }
    if !selected_packages.is_empty() {
        let stack: Stackup = serde_json::from_value(board["stackup"].clone())?;
        for (key, fp, part, changes) in selected_packages {
            let footprint = fp.uuid;
            let texts = super::footprint_annotation::silkscreen_text_entries(
                &fp,
                &stack.layers,
                part.layer,
            )?;
            if !texts.is_empty() || board["component_silkscreen_texts"].get(&key).is_some() {
                board["component_silkscreen_texts"][&key] = Value::Array(texts);
            }
            let mechanical = super::footprint_annotation::mechanical_text_entries(
                &fp,
                &stack.layers,
                part.layer,
            )?;
            if !mechanical.is_empty() || board["component_mechanical_texts"].get(&key).is_some() {
                let mut rows = board["component_mechanical_texts"][&key]
                    .as_array()
                    .cloned()
                    .unwrap_or_default();
                rows.retain(|r| r.pointer("/source_style/uuid").is_none());
                rows.extend(mechanical);
                board["component_mechanical_texts"][&key] = Value::Array(rows);
            }
            for field in ["component_silkscreen_texts", "component_mechanical_texts"] {
                let Some(rows) = board
                    .get_mut(field)
                    .and_then(|m| m.get_mut(&key))
                    .and_then(Value::as_array_mut)
                else {
                    continue;
                };
                let mut visible_rows = Vec::with_capacity(rows.len());
                for mut row in std::mem::take(rows) {
                    if let Some(binding) = row.pointer("/source_style/placement_field") {
                        let field: super::footprint_annotation::PlacementTextField =
                            serde_json::from_value(binding.clone())?;
                        row["text"] = Value::String(match field {
                            super::footprint_annotation::PlacementTextField::Reference => {
                                part.reference.clone()
                            }
                            super::footprint_annotation::PlacementTextField::Value => {
                                part.value.clone()
                            }
                        });
                    }
                    let delta = row
                        .pointer("/source_style/uuid")
                        .and_then(Value::as_str)
                        .and_then(|s| Uuid::parse_str(s).ok())
                        .and_then(|id| changes.get(&id))
                        .filter(|d| d.footprint == footprint);
                    if let Some(ElementEdit::Text {
                        local_position,
                        element_offset,
                        height_nm,
                        rotation,
                        visible,
                    }) = delta.map(|d| &d.edit)
                    {
                        if *visible == Some(false) {
                            continue;
                        }
                        if let Some(local) = local_position {
                            row["position"] = serde_json::to_value(local)?;
                        }
                        if let Some(offset) = element_offset {
                            let p: Point = serde_json::from_value(row["position"].clone())?;
                            let checked = |a: i64, b: i64| {
                                a.checked_add(b)
                                    .ok_or_else(|| invalid("Text position exceeds design range"))
                            };
                            row["position"] = serde_json::to_value(Point::new(
                                checked(p.x, offset.x)?,
                                checked(p.y, offset.y)?,
                            ))?;
                        }
                        if let Some(h) = height_nm {
                            row["height_nm"] = Value::from(*h);
                        }
                        if let Some(r) = rotation {
                            row["rotation"] = Value::from(*r);
                        }
                    }
                    if row
                        .pointer("/source_style/placement_field")
                        .and_then(Value::as_str)
                        == Some("reference")
                        && let Some(element) = row
                            .pointer("/source_style/uuid")
                            .and_then(Value::as_str)
                            .and_then(|s| Uuid::parse_str(s).ok())
                    {
                        row["placed_reference_element"] = serde_json::to_value(element)?;
                    }
                    visible_rows.push(row)
                }
                *rows = visible_rows;
            }
        }
    }
    for (key, before, after) in legacy {
        if let Some(rows) = board["component_silkscreen_texts"][key].as_array_mut()
            && let Some(row) = rows.iter_mut().find(|r| **r == before)
        {
            *row = after;
        }
    }
    Ok(())
}

pub fn source(
    model: &crate::substrate::DesignModel,
    board: &Value,
    placement: Uuid,
) -> Result<Footprint, EngineError> {
    let key = placement.to_string();
    if let Some(raw) = board["component_footprint_sources"].get(&key) {
        return crate::substrate::component_pad_source::frozen_footprint(board, &key, raw);
    }
    use crate::substrate::component_pad_source::{
        PinnedPadLibrarySource, placement_producer, source_value,
    };
    let transition = placement_producer(model, placement)?
        .and_then(|v| v.get("pad_source_transition"))
        .ok_or_else(|| invalid("Unbound placement has no footprint source"))?;
    let pin: PinnedPadLibrarySource =
        serde_json::from_value(transition["target_land_pattern"].clone())?;
    if transition["target_land_pattern"]["object_id"] == transition["target_package"]["object_id"] {
        return Err(invalid("Package-only placement has no footprint elements"));
    }
    Footprint::from_persisted(source_value(model, &pin)?)
}

pub fn placement_statuses(
    model: &crate::substrate::DesignModel,
    board: &Value,
    component: Uuid,
) -> Result<Vec<ElementStatus>, EngineError> {
    placement_statuses_from(
        model,
        &mut super::FrozenFootprints::for_model(model, board),
        component,
    )
}

fn placement_statuses_from(
    model: &crate::substrate::DesignModel,
    sources: &mut super::FrozenFootprints<'_>,
    component: Uuid,
) -> Result<Vec<ElementStatus>, EngineError> {
    let board = sources.board();
    let changes = selected(&board["packages"][component.to_string()])?;
    if changes.is_empty() {
        return Ok(Vec::new());
    }
    let fp = match sources.get(&component.to_string())? {
        Some(fp) => fp,
        None => source(model, board, component)?,
    };
    let mut statuses = Vec::new();
    for (element, delta) in changes {
        let mut matched = fp.uuid == delta.footprint && delta.edit.matches(&fp, element);
        if fp.uuid == delta.footprint
            && matches!(delta.edit, ElementEdit::RecoveredReferencePosition { .. })
        {
            let part = serde_json::from_value(board["packages"][component.to_string()].clone())?;
            let stack = serde_json::from_value(board["stackup"].clone())?;
            matched =
                reference_move::historical_match(model, board, &part, &stack, fp.uuid, element)?;
        }
        statuses.push(ElementStatus {
            component,
            element,
            delta,
            status: if matched { "resolved" } else { "orphaned" },
        });
    }
    Ok(statuses)
}
pub fn statuses(
    model: &crate::substrate::DesignModel,
    board: &Value,
) -> Result<Vec<ElementStatus>, EngineError> {
    statuses_from(model, &mut super::FrozenFootprints::for_model(model, board))
}

pub fn statuses_from(
    model: &crate::substrate::DesignModel,
    sources: &mut super::FrozenFootprints<'_>,
) -> Result<Vec<ElementStatus>, EngineError> {
    let board = sources.board();
    let mut result = Vec::new();
    if let Some(packages) = board["packages"].as_object() {
        for (id, pkg) in packages {
            if pkg.get("footprint_overrides").is_some() {
                let component =
                    Uuid::parse_str(id).map_err(|_| invalid("Invalid placed identity"))?;
                result.extend(placement_statuses_from(model, sources, component)?);
            }
        }
    }
    Ok(result)
}

pub(crate) fn validate_target(
    model: &crate::substrate::DesignModel,
    board: &Value,
    component: Uuid,
    element: Uuid,
    delta: &ElementDelta,
) -> Result<(), EngineError> {
    let fp = source(model, board, component)?;
    if matches!(delta.edit, ElementEdit::RecoveredReferencePosition { .. }) {
        let part: PlacedPackage =
            serde_json::from_value(board["packages"][component.to_string()].clone())?;
        let stack = serde_json::from_value(board["stackup"].clone())?;
        delta.edit.validate(&stack)?;
        if part.locked
            || delta.footprint != fp.uuid
            || !reference_move::historical_match(model, board, &part, &stack, fp.uuid, element)?
        {
            return Err(invalid(
                "Unverified historical reference or locked footprint",
            ));
        }
        return Ok(());
    }
    if delta.footprint != fp.uuid || !delta.edit.matches(&fp, element) {
        return Err(invalid("Unknown or incompatible footprint source element"));
    }
    let stack = serde_json::from_value(board["stackup"].clone())?;
    delta.edit.validate(&stack)?;
    if let Some(d) = fp.drawings.iter().find(|d| d.uuid == element) {
        let part = serde_json::from_value(board["packages"][component.to_string()].clone())?;
        let process = crate::substrate::process_operations::capability_from_board(board)?;
        resolve_drawing(fp.uuid, d, &part, &stack, process.as_ref(), delta)?;
    }
    Ok(())
}
