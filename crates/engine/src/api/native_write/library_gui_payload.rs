//! Shared source-neutral payload editing; native and SQL adapters qualify their
//! own sources, then call these same field/geometry builders. No writer here.
use super::*;
#[path = "library_gui_extensions.rs"]
mod extensions;

/// Source qualification belongs to the adapter; these are the native form builders.
pub(crate) fn definition(
    request: &LibraryDefinitionRequest,
    previous: Option<Value>,
    mut read: impl FnMut(Uuid, &str) -> Result<Value, EngineError>,
    mut occupied: impl FnMut(Uuid) -> Result<bool, EngineError>,
) -> Result<(Value, Vec<(&'static str, Value)>), EngineError> {
    if let Some(feature) = request.fields.get("declared_feature") {
        crate::pool::panel_intent::validate_feature(feature)?;
    }
    let create = previous.is_none();
    let mut auxiliary = Vec::new();
    let object = match request.kind.as_str() {
        "units" | "symbols" if create => electrical::creation(request, &mut read, &mut occupied)?,
        "units" | "symbols" => {
            let previous = previous.unwrap();
            let unit = if request.kind == "symbols" {
                let id = serde_json::from_value(previous["unit"].clone())?;
                Some(read(id, "units")?)
            } else {
                None
            };
            electrical::edit::sql_payload(request, previous, unit, &mut occupied)?
        }
        "padstacks" | "footprints" => {
            let object = if let Some(previous) = previous {
                previous
            } else if request.kind == "padstacks" {
                json!({"schema_version":1,"uuid":request.object_id,"name":""})
            } else {
                let package =
                    serde_json::from_value(request.fields.get("package").cloned().ok_or_else(
                        || refusal("Choose an existing named Package before creating a Footprint"),
                    )?)?;
                read(package, "packages")?;
                library_footprint::pool_footprint_payload(request.object_id, package, "")
            };
            physical(request, object, create)?
        }
        "packages" if create => package::creation(request)?,
        "packages" => metadata_edit::payload(
            request,
            previous.unwrap(),
            "packages",
            &[
                "name",
                "package_family",
                "package_code",
                "mounting_type",
                "stackup_requirement",
            ],
            &["name"],
        )?,
        "entities" if create => entity::creation(request, &mut read)?.0,
        "entities" => {
            let previous = previous.unwrap();
            if [
                "gate_symbols",
                "gate_names",
                "gate_units",
                "gate_additions",
                "gate_removals",
            ]
            .iter()
            .any(|key| request.fields.contains_key(*key))
            {
                // SQL edits immutable library revisions; project placement guards
                // remain in the native adapter. The affected library graph is
                // validated before this plan is exposed or committed.
                entity::edit::payload(request, previous, &mut read, &mut occupied, |_, _| Ok(()))?.0
            } else {
                metadata_edit::payload(
                    request,
                    previous,
                    "entities",
                    &["name", "prefix", "manufacturer", "tags"],
                    &["name"],
                )?
            }
        }
        "parts" if create => part::creation(request, &mut read)?,
        "parts" => part::edit::payload(request, previous.unwrap())?,
        "pin_pad_maps" => {
            let (object, _, part) = pin_pad_map::payload(request, previous, &mut read)?;
            if let Some((_, part)) = part {
                auxiliary.push(("parts", part));
            }
            object
        }
        _ => return Err(refusal("Unsupported native library authoring kind")),
    };
    Ok((object, auxiliary))
}

/// The saved relationship checks requested by a sparse form or changed raw fields.
pub(crate) enum RelationshipEdit {
    Part { entity: bool, package: bool },
    EntityGates,
}

impl RelationshipEdit {
    pub(crate) fn part(selected: impl Fn(&str) -> bool) -> Option<Self> {
        let entity = selected("entity");
        let package = selected("package");
        (entity || package || selected("default_footprint") || selected("default_pin_pad_map"))
            .then_some(Self::Part { entity, package })
    }

    pub(crate) fn form(request: &LibraryDefinitionRequest) -> Option<Self> {
        match request.kind.as_str() {
            "parts" => Self::part(|key| request.fields.contains_key(key)),
            "entities"
                if ["gate_units", "gate_additions", "gate_removals"]
                    .iter()
                    .any(|key| request.fields.contains_key(*key)) =>
            {
                Some(Self::EntityGates)
            }
            _ => None,
        }
    }

    pub(crate) fn validate(
        self,
        id: Uuid,
        object: &Value,
        graph: &mut crate::pool::LibraryGraph,
        counts: &std::collections::BTreeMap<Uuid, usize>,
        owned: impl FnMut(Uuid, Uuid) -> bool,
    ) -> Result<(), EngineError> {
        match self {
            Self::Part { entity, package } => {
                let qualified = graph.clone();
                part::edit::validate_relationships(
                    object,
                    entity,
                    package,
                    graph,
                    |id, kind| part::edit::qualify_graph(&qualified, counts, id, kind),
                    owned,
                )?;
            }
            Self::EntityGates => {
                entity::edit::validate_parts_graph(
                    graph,
                    id,
                    &mut Default::default(),
                    |id, kind| part::edit::qualify_graph(graph, counts, id, kind),
                )?;
            }
        }
        Ok(())
    }
}

pub(crate) fn physical(
    request: &LibraryDefinitionRequest,
    mut object: Value,
    create: bool,
) -> Result<Value, EngineError> {
    let allowed: &[&str] = match request.kind.as_str() {
        "padstacks" => &[
            "name",
            "aperture",
            "drill_nm",
            "plated",
            "layer_span",
            "clearance",
            "mask_policy",
            "paste_policy",
        ],
        "footprints" => &[
            "name",
            "package",
            "pads",
            "courtyard",
            "silkscreen",
            "fab",
            "dimensions",
            "keepouts",
            "board_edge_reference",
            "process_basis",
        ],
        _ => {
            return Err(refusal(
                "This library kind is available for inspection; authoring supports Unit, Symbol, Entity, Footprint, Padstack and Package creation",
            ));
        }
    };
    if request
        .fields
        .keys()
        .any(|key| !allowed.contains(&key.as_str()))
    {
        return Err(refusal(
            "Library edit contains an unsupported field; identity and approval are not editable here",
        ));
    }
    let known = if create {
        Value::Null
    } else if request.kind == "padstacks" {
        serde_json::to_value(serde_json::from_value::<crate::pool::Padstack>(
            object.clone(),
        )?)?
    } else {
        serde_json::to_value(crate::pool::Footprint::from_persisted(object.clone())?)?
    };
    let raw = object
        .as_object_mut()
        .ok_or_else(|| refusal("Library payload is not an object"))?;
    for (field, mut value) in request.fields.clone() {
        if field == "aperture" {
            let _: crate::pool::PadstackAperture = serde_json::from_value(value.clone())?;
        }
        if field == "pads" && !create {
            merge_pads(raw, value)?;
        } else {
            if let (Some(previous), Some(recognized)) = (raw.get(&field), known.get(&field)) {
                extensions::preserve(previous, recognized, Some(&mut value))?;
            }
            raw.insert(field, value);
        }
    }
    if object
        .get("name")
        .and_then(Value::as_str)
        .is_none_or(|n| n.trim().is_empty())
    {
        return Err(refusal("Library name must be non-empty"));
    }
    if request.kind == "padstacks" {
        validate_padstack(&object)?;
    } else {
        let footprint = crate::pool::Footprint::from_persisted(object.clone())?;
        footprint.validate_annotations()?;
    }
    Ok(object)
}

/// Existing creation semantics, with the source-neutral Unit payload supplied by
/// the qualified SQL/native reference reader rather than a project file lookup.
pub(crate) fn symbol_create(
    request: &LibraryDefinitionRequest,
    name: &str,
    unit_payload: &Value,
) -> Result<Value, EngineError> {
    use crate::pool::{Primitive, Symbol};
    let unit: Uuid = serde_json::from_value(
        request
            .fields
            .get("unit")
            .cloned()
            .ok_or_else(|| refusal("Choose an existing named Unit"))?,
    )?;
    let pins = unit_payload
        .get("pins")
        .and_then(Value::as_object)
        .ok_or_else(|| refusal("Selected Unit has no valid logical pin map"))?;
    let mut object = library::pool_symbol_payload(request.object_id, unit, name);
    if let Some(pitch) = request.fields.get("grid_pitch_nm").filter(|v| !v.is_null()) {
        object["grid_pitch_nm"] = pitch.clone();
    }
    for field in ["drawings", "pin_anchors"] {
        object[field] = request
            .fields
            .get(field)
            .cloned()
            .ok_or_else(|| refusal(format!("Symbol creation requires {field}")))?;
    }
    crate::pool::pin_numbers::validate_drawing_edit(None, &object)?;
    let symbol: Symbol = serde_json::from_value(object.clone())?;
    match symbol.drawings.as_slice() {
        [
            crate::pool::SymbolDrawing {
                geometry: Primitive::Rect { min, max, width },
                filled,
            },
        ] if min.x < max.x
            && min.y < max.y
            && crate::pool::SymbolDrawing::valid_width(*width, *filled) => {}
        _ => {
            return Err(refusal(
                "Symbol body requires one rectangle with ordered corners and positive line width",
            ));
        }
    }
    let mut anchored = std::collections::HashSet::new();
    for anchor in &symbol.pin_anchors {
        super::super::schematic_library::unit_pin(pins, anchor.pin)?;
        electrical::admit_anchor(&mut anchored, anchor)?;
    }
    Ok(object)
}
