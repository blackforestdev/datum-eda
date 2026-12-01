//! Native writer adapters over existing schematic builders and library binding.
use super::context::{BatchComposer, PreparedWrite, WriteProvenance};
use super::registry::{NativeWriteContext, NativeWriteVerb, parse_verb_params};
use super::schematic_library::{
    materialize_part_symbol_pins, resolve_pool_symbol_component_binding,
};
use super::schematic_symbols::{PlacedSymbolPartBinding, build_place_schematic_symbol};
use crate::error::EngineError;
use crate::ir::geometry::Point;
use crate::schematic::{
    HiddenPowerBehavior, LabelKind, NetLabel, PlacedSymbol, Sheet, SymbolDisplayMode,
};
use crate::substrate::{DesignModel, ElectricalSelectionSnapshot, Operation, SchematicMarkerKind};
use serde::Deserialize;
use std::collections::BTreeSet;
use uuid::Uuid;

pub(crate) const VERBS: &[NativeWriteVerb] = &[
    NativeWriteVerb {
        id: "datum.schematic.align_symbols",
        build: super::schematic_alignment::align_symbols,
    },
    NativeWriteVerb {
        id: "datum.schematic.create_sheet",
        build: create_sheet,
    },
    NativeWriteVerb {
        id: "datum.schematic.move_label",
        build: super::schematic_label_move::move_label,
    },
    NativeWriteVerb {
        id: "datum.schematic.move_symbol",
        build: super::schematic_symbol_move::move_symbol,
    },
    NativeWriteVerb {
        id: "datum.schematic.place_symbol",
        build: place_symbol,
    },
    NativeWriteVerb {
        id: "datum.schematic.draw_wire",
        build: draw_wire,
    },
    NativeWriteVerb {
        id: "datum.schematic.place_label",
        build: place_label,
    },
];

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum LabelKindParam {
    Local,
    Global,
    #[serde(alias = "hier")]
    Hierarchical,
    Power,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LabelParams {
    sheet: Uuid,
    #[serde(default)]
    instance_path: Vec<Uuid>,
    name: String,
    x_nm: i64,
    y_nm: i64,
    kind: Option<LabelKindParam>,
}

fn place_label(
    context: &NativeWriteContext<'_>,
    provenance: WriteProvenance,
    params: serde_json::Value,
) -> Result<PreparedWrite, EngineError> {
    let params: LabelParams = parse_verb_params("datum.schematic.place_label", params)?;
    if params.name.trim().is_empty() || params.name.chars().any(char::is_control) {
        return Err(EngineError::Validation(
            "Label name must be nonempty and single-line".into(),
        ));
    }
    let source = schematic(context.model)?;
    require_unique_occurrence(&source, params.sheet, &params.instance_path)?;
    let kind = match params.kind.unwrap_or(LabelKindParam::Local) {
        LabelKindParam::Local => LabelKind::Local,
        LabelKindParam::Global => LabelKind::Global,
        LabelKindParam::Hierarchical => LabelKind::Hierarchical,
        LabelKindParam::Power => LabelKind::Power,
    };
    let label = NetLabel {
        uuid: Uuid::new_v4(),
        name: params.name,
        kind,
        position: Point {
            x: params.x_nm,
            y: params.y_nm,
        },
    };
    let prepared = super::schematic_connectivity::build_create_schematic_label(
        context.model,
        provenance,
        params.sheet,
        &label,
    )?;
    prepare_native_birth(context.model, prepared)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CreateSheetParams {
    sheet: Uuid,
    name: String,
}

fn create_sheet(
    context: &NativeWriteContext<'_>,
    provenance: WriteProvenance,
    params: serde_json::Value,
) -> Result<PreparedWrite, EngineError> {
    let params: CreateSheetParams = parse_verb_params("datum.schematic.create_sheet", params)?;
    let name = params.name.trim();
    if name.is_empty() {
        return Err(EngineError::Validation(
            "sheet name must not be empty".into(),
        ));
    }
    let source = schematic(context.model)?;
    if source.sheets.contains_key(&params.sheet) {
        return Err(EngineError::Validation(format!(
            "sheet already exists in native schematic root: {}",
            params.sheet
        )));
    }
    let relative_path = format!("sheets/{}.json", params.sheet);
    if context
        .project_root
        .join("schematic")
        .join(&relative_path)
        .exists()
    {
        return Err(EngineError::Validation(format!(
            "sheet file already exists: schematic/{relative_path}"
        )));
    }
    // Preserve the canonical native shard shape used by CLI sheet creation.
    let sheet = serde_json::json!({
        "schema_version": 1, "uuid": params.sheet, "name": name, "frame": null,
        "symbols": {}, "wires": {}, "junctions": {}, "labels": {}, "buses": {},
        "bus_entries": {}, "ports": {}, "noconnects": {}, "texts": {}, "drawings": {}
    });
    super::schematic_sheets::build_create_schematic_sheet(
        context.model,
        provenance,
        source.uuid,
        params.sheet,
        &relative_path,
        sheet,
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlaceParams {
    sheet: Uuid,
    #[serde(default)]
    instance_path: Vec<Uuid>,
    library_symbol: Uuid,
    #[serde(default)]
    explicit_part: Option<super::schematic_library::part_placement::PartGateSelection>,
    #[serde(default)]
    component: Option<super::schematic_library::part_placement::CompletePartSelection>,
    reference: String,
    value: String,
    x_nm: i64,
    y_nm: i64,
    #[serde(default)]
    rotation_deg: i32,
    #[serde(default)]
    mirrored: bool,
}

fn schematic(model: &DesignModel) -> Result<crate::schematic::Schematic, EngineError> {
    ElectricalSelectionSnapshot::capture(model)
        .map_err(|error| {
            EngineError::Validation(format!("Schematic source unavailable: {error:?}"))
        })?
        .schematic_source()
        .cloned()
        .ok_or_else(|| EngineError::Validation("Project has no native schematic".into()))
}

fn place_symbol(
    context: &NativeWriteContext<'_>,
    provenance: WriteProvenance,
    params: serde_json::Value,
) -> Result<PreparedWrite, EngineError> {
    let params: PlaceParams = parse_verb_params("datum.schematic.place_symbol", params)?;
    let source = schematic(context.model)?;
    require_unique_occurrence(&source, params.sheet, &params.instance_path)?;
    if params.reference.trim().is_empty()
        || source.sheets.values().any(|sheet| {
            sheet
                .symbols
                .values()
                .any(|symbol| symbol.reference == params.reference)
        })
    {
        return Err(EngineError::Validation(
            "Symbol reference must be nonempty and unique".into(),
        ));
    }
    let id = params.library_symbol.to_string();
    let resolved = match (&params.component, &params.explicit_part) {
        (Some(component), intent) => {
            component.verify(context.model)?;
            if component.part.symbol != params.library_symbol
                || component.value != params.value
                || intent
                    .as_ref()
                    .is_some_and(|intent| intent != &component.part)
            {
                return Err(EngineError::Validation(
                    "Component value, Symbol or Part changed; choose the complete component again"
                        .into(),
                ));
            }
            Some(
                component
                    .part
                    .resolve(context.model, params.library_symbol)?,
            )
        }
        (None, Some(intent)) => Some(intent.resolve(context.model, params.library_symbol)?),
        (None, None) => resolve_pool_symbol_component_binding(context.model, Some(&id))?.binding,
    };
    let binding = resolved.as_ref();
    let part_binding = binding
        .and_then(|binding| binding.part.as_ref())
        .map(|part| PlacedSymbolPartBinding {
            pool_symbol_id: params.library_symbol,
            part_id: part.part_id,
        });
    let mut pins = materialize_part_symbol_pins(
        context.model,
        Some(&id),
        part_binding.as_ref().map(|binding| binding.part_id),
    )?;
    // Placed schematic pins are absolute electrical/scene attachment points;
    // the reusable pool anchors are local. Existing cardinal poses are exact.
    for pin in &mut pins {
        pin.position = place_local_point(
            pin.position,
            Point {
                x: params.x_nm,
                y: params.y_nm,
            },
            params.rotation_deg,
            params.mirrored,
        )?;
    }
    let symbol = PlacedSymbol {
        field_presentation: Default::default(),
        uuid: Uuid::new_v4(),
        part: part_binding.as_ref().map(|part| part.part_id),
        entity: binding.map(|binding| binding.entity_id),
        gate: binding.map(|binding| binding.gate_id),
        lib_id: Some(id.clone()),
        reference: params.reference,
        value: params.value,
        fields: Vec::new(),
        pins,
        position: Point {
            x: params.x_nm,
            y: params.y_nm,
        },
        rotation: params.rotation_deg,
        mirrored: params.mirrored,
        unit_selection: None,
        display_mode: SymbolDisplayMode::LibraryDefault,
        pin_overrides: Vec::new(),
        hidden_power_behavior: HiddenPowerBehavior::SourceDefinedImplicit,
    };
    let mut prepared = build_place_schematic_symbol(
        context.model,
        provenance,
        params.sheet,
        &symbol,
        part_binding.as_ref(),
    )?;
    if let Some(intent) = &params.explicit_part {
        intent.guard(&mut prepared);
    }
    if let Some(component) = &params.component {
        component.guard(&mut prepared);
    }
    prepare_native_birth(context.model, prepared)
}

pub(super) fn prepare_native_birth(
    model: &DesignModel,
    mut prepared: PreparedWrite,
) -> Result<PreparedWrite, EngineError> {
    prepared.batch = crate::substrate::bootstrap_empty_native_topology(model, prepared.batch)?;
    Ok(prepared)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireParams {
    sheet: Uuid,
    #[serde(default)]
    instance_path: Vec<Uuid>,
    points: Vec<Point>,
}

pub(super) fn require_unique_occurrence(
    source: &crate::schematic::Schematic,
    sheet: Uuid,
    path: &[Uuid],
) -> Result<(), EngineError> {
    let occurrences = crate::connectivity::occurrence_partition::sheet_occurrences(source)?;
    if occurrences
        .get(&sheet)
        .is_none_or(|paths| paths.len() != 1 || paths[0] != path)
    {
        return Err(EngineError::Validation(
            "Authoring requires one exact, unrepeated sheet occurrence".into(),
        ));
    }
    Ok(())
}

fn draw_wire(
    context: &NativeWriteContext<'_>,
    provenance: WriteProvenance,
    params: serde_json::Value,
) -> Result<PreparedWrite, EngineError> {
    let params: WireParams = parse_verb_params("datum.schematic.draw_wire", params)?;
    let source = schematic(context.model)?;
    require_unique_occurrence(&source, params.sheet, &params.instance_path)?;
    let sheet = source
        .sheets
        .get(&params.sheet)
        .ok_or_else(|| EngineError::Validation("Native sheet not found".into()))?;
    build_wire_gesture(context.model, provenance, sheet, &params.points)
}

/// Complete wire gesture with exact T contacts in one guarded history entry.
/// Existing crossings without an endpoint are not silently turned into junctions.
pub fn build_wire_gesture(
    model: &DesignModel,
    provenance: WriteProvenance,
    sheet: &Sheet,
    points: &[Point],
) -> Result<PreparedWrite, EngineError> {
    if points.len() < 2 || points.windows(2).any(|p| p[0] == p[1]) {
        return Err(EngineError::Validation(
            "Wire needs distinct consecutive vertices".into(),
        ));
    }
    let segments: Vec<_> = points.windows(2).map(|pair| (pair[0], pair[1])).collect();
    let junctions = wire_t_contacts(sheet, &segments)?;
    let mut operations = Vec::new();
    for (a, b) in segments {
        let wire = crate::schematic::SchematicWire {
            uuid: Uuid::new_v4(),
            from: a,
            to: b,
        };
        operations.push(Operation::CreateSchematicWire {
            sheet_id: sheet.uuid,
            wire_id: wire.uuid,
            wire: serde_json::to_value(wire)?,
        });
    }
    for (x, y) in junctions {
        let position = Point { x, y };
        if sheet.junctions.values().any(|j| j.position == position) {
            continue;
        }
        let marker_id = Uuid::new_v4();
        operations.push(Operation::PlaceSchematicMarker {
            sheet_id: sheet.uuid,
            marker_id,
            marker_kind: SchematicMarkerKind::Junction,
            marker: serde_json::to_value(crate::schematic::Junction {
                uuid: marker_id,
                position,
            })?,
        });
    }
    let prepared = BatchComposer::compose(model, provenance)
        .push_ops(operations)
        .finish()?;
    prepare_native_birth(model, prepared)
}

/// Shared exact T-contact census for drawing and design-bundle placement.
/// Endpoint-to-segment contacts create explicit markers; mere crossings do not.
pub(super) fn wire_t_contacts(
    sheet: &Sheet,
    segments: &[(Point, Point)],
) -> Result<BTreeSet<(i64, i64)>, EngineError> {
    let mut junctions = BTreeSet::new();
    for &(a, b) in segments {
        if a == b {
            return Err(EngineError::Validation(
                "Wire needs distinct consecutive vertices".into(),
            ));
        }
        for wire in sheet.wires.values() {
            for endpoint in [a, b] {
                if strictly_on_segment(endpoint, wire.from, wire.to)? {
                    junctions.insert((endpoint.x, endpoint.y));
                }
            }
            for endpoint in [wire.from, wire.to] {
                if strictly_on_segment(endpoint, a, b)? {
                    junctions.insert((endpoint.x, endpoint.y));
                }
            }
        }
        for &(from, to) in segments {
            for endpoint in [from, to] {
                if strictly_on_segment(endpoint, a, b)? {
                    junctions.insert((endpoint.x, endpoint.y));
                }
            }
        }
    }
    Ok(junctions)
}

fn strictly_on_segment(p: Point, a: Point, b: Point) -> Result<bool, EngineError> {
    if p == a
        || p == b
        || p.x < a.x.min(b.x)
        || p.x > a.x.max(b.x)
        || p.y < a.y.min(b.y)
        || p.y > a.y.max(b.y)
    {
        return Ok(false);
    }
    let dx = i128::from(b.x) - i128::from(a.x);
    let dy = i128::from(b.y) - i128::from(a.y);
    let px = i128::from(p.x) - i128::from(a.x);
    let py = i128::from(p.y) - i128::from(a.y);
    // Each difference is at most 2^64-1. Unsigned products fit u128;
    // compare signed products without a potentially overflowing subtraction.
    let lhs = dx.unsigned_abs() * py.unsigned_abs();
    let rhs = dy.unsigned_abs() * px.unsigned_abs();
    Ok(lhs == rhs && (lhs == 0 || dx.signum() * py.signum() == dy.signum() * px.signum()))
}

#[cfg(test)]
#[path = "schematic_child_circuit_tests.rs"]
mod child_circuit_tests;

#[cfg(test)]
#[path = "schematic_child_bus_tests.rs"]
mod child_bus_tests;

#[cfg(test)]
#[path = "schematic_edit_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "schematic_power_label_tests.rs"]
mod power_label_tests;

/// Exact local-to-placed transform for native schematic cardinal poses.
/// Irrational coordinates cannot be stored in the existing integer pin field.
pub fn place_local_point(
    point: Point,
    origin: Point,
    rotation: i32,
    mirrored: bool,
) -> Result<Point, EngineError> {
    let (x, y) = cardinal_symbol_point(
        (i128::from(point.x), i128::from(point.y)),
        rotation,
        mirrored,
    )?;
    Ok(Point {
        x: i64::try_from(i128::from(origin.x) + x).map_err(|_| {
            EngineError::Validation("Symbol placement exceeds integer coordinates".into())
        })?,
        y: i64::try_from(i128::from(origin.y) + y).map_err(|_| {
            EngineError::Validation("Symbol placement exceeds integer coordinates".into())
        })?,
    })
}

/// Shared mirror-X-then-cardinal-rotation law for placement and existing symbols.
/// Wide offsets preserve cancellation when absolute coordinates and origins
/// differ by more than i64; only the final stored point must fit.
pub(super) fn cardinal_symbol_point(
    (x, y): (i128, i128),
    rotation: i32,
    mirrored: bool,
) -> Result<(i128, i128), EngineError> {
    let x = if mirrored { x.checked_neg() } else { Some(x) }
        .ok_or_else(|| EngineError::Validation("Symbol coordinate overflow".into()))?;
    let result = match rotation.rem_euclid(360) {
        0 => (Some(x), Some(y)),
        90 => (y.checked_neg(), Some(x)),
        180 => (x.checked_neg(), y.checked_neg()),
        270 => (Some(y), x.checked_neg()),
        _ => {
            return Err(EngineError::Validation(
                "This integer native symbol placement requires an exact cardinal pose".into(),
            ));
        }
    };
    match result {
        (Some(x), Some(y)) => Ok((x, y)),
        _ => Err(EngineError::Validation("Symbol coordinate overflow".into())),
    }
}
