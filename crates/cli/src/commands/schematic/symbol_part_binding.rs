//! Assign, clear and re-materialize logical pin numbers across a native binding change.
use super::*;
fn commit_symbol_binding_update(
    root: &Path,
    reason: &str,
    sheet: Uuid,
    symbol: &mut PlacedSymbol,
) -> Result<()> {
    commit_schematic_write(root, reason, |model, provenance| {
        if symbol
            .lib_id
            .as_deref()
            .is_some_and(|id| id.parse::<Uuid>().is_ok())
        {
            return eda_engine::api::native_write::schematic_assignment::change_part_binding(
                model, provenance, sheet, symbol,
            );
        }
        build_set_schematic_symbol(model, provenance, sheet, symbol)
    })?;
    Ok(())
}

fn project_has_bound_part(root: &Path, symbol: Uuid, part: Uuid) -> Result<bool> {
    let (_, model) = load_native_project_with_resolved_board_and_model(root)?;
    Ok(model
        .component_instances
        .values()
        .any(|c| c.placed_symbol_refs.contains(&symbol) && c.part_ref == Some(part)))
}
pub(crate) fn set_native_project_symbol_entity(
    root: &Path,
    symbol_uuid: Uuid,
    entity_uuid: Uuid,
) -> Result<NativeProjectSymbolMutationReportView> {
    let project = load_native_project_with_resolved_board(root)?;
    let (sheet_uuid, sheet_path, _sheet_value, mut symbol) =
        load_native_symbol_mutation_target(&project, symbol_uuid)?;
    symbol.entity = Some(entity_uuid);
    symbol.part = None;
    commit_symbol_binding_update(root, "set schematic symbol entity", sheet_uuid, &mut symbol)?;
    Ok(symbol_mutation_report(
        "set_symbol_entity",
        &project,
        sheet_uuid,
        &sheet_path,
        &symbol,
    ))
}

pub(crate) fn clear_native_project_symbol_entity(
    root: &Path,
    symbol_uuid: Uuid,
) -> Result<NativeProjectSymbolMutationReportView> {
    let project = load_native_project_with_resolved_board(root)?;
    let (sheet_uuid, sheet_path, _sheet_value, mut symbol) =
        load_native_symbol_mutation_target(&project, symbol_uuid)?;
    symbol.entity = None;
    commit_symbol_update(root, "clear schematic symbol entity", sheet_uuid, &symbol)?;
    Ok(symbol_mutation_report(
        "clear_symbol_entity",
        &project,
        sheet_uuid,
        &sheet_path,
        &symbol,
    ))
}

pub(crate) fn set_native_project_symbol_part(
    root: &Path,
    symbol_uuid: Uuid,
    part_uuid: Uuid,
) -> Result<NativeProjectSymbolMutationReportView> {
    let project = load_native_project_with_resolved_board(root)?;
    let (sheet_uuid, sheet_path, _sheet_value, mut symbol) =
        load_native_symbol_mutation_target(&project, symbol_uuid)?;
    if symbol.part == Some(part_uuid) && project_has_bound_part(root, symbol_uuid, part_uuid)? {
        return Ok(symbol_mutation_report(
            "set_symbol_part",
            &project,
            sheet_uuid,
            &sheet_path,
            &symbol,
        ));
    }
    symbol.part = Some(part_uuid);
    symbol.entity = None;
    commit_symbol_binding_update(root, "set schematic symbol part", sheet_uuid, &mut symbol)?;
    let project = load_native_project_with_resolved_board(root)?;
    let (sheet_uuid, sheet_path, _, symbol) =
        load_native_symbol_mutation_target(&project, symbol_uuid)?;
    Ok(symbol_mutation_report(
        "set_symbol_part",
        &project,
        sheet_uuid,
        &sheet_path,
        &symbol,
    ))
}

pub(crate) fn clear_native_project_symbol_part(
    root: &Path,
    symbol_uuid: Uuid,
) -> Result<NativeProjectSymbolMutationReportView> {
    let project = load_native_project_with_resolved_board(root)?;
    let (sheet_uuid, sheet_path, _sheet_value, mut symbol) =
        load_native_symbol_mutation_target(&project, symbol_uuid)?;
    symbol.part = None;
    commit_symbol_binding_update(root, "clear schematic symbol part", sheet_uuid, &mut symbol)?;
    Ok(symbol_mutation_report(
        "clear_symbol_part",
        &project,
        sheet_uuid,
        &sheet_path,
        &symbol,
    ))
}
