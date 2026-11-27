use super::*;
/// Feature-only placements have no Pad binding to attest their source on reopen.
pub(crate) fn validate_padless_producers(model: &DesignModel) -> Result<(), EngineError> {
    use crate::substrate::SourceShardKind;
    let Some(shard) = model
        .source_shards
        .iter()
        .find(|s| s.kind == SourceShardKind::BoardRoot)
    else {
        return Ok(());
    };
    // The resolver calls this only when the BoardRoot declares feature-only placement pins.
    let board = model.materialized_source_shard_value_by_relative_path(&shard.relative_path)?;
    let Some(pins) = board["component_padless_footprint_pins"].as_object() else {
        return Ok(());
    };
    for (key, pin) in pins {
        let id = Uuid::parse_str(key).map_err(|_| invalid("invalid padless placement identity"))?;
        let last = placement_producer(model, id)?;
        let found = last.is_some_and(|materialized| {
            let transition = &materialized["pad_source_transition"];
            materialized.get("component_padless_footprint_pins") == Some(pin)
                && materialized["component_footprint_sources"]
                    == board["component_footprint_sources"][key]
                && transition["target_land_pattern"] == *pin
                && transition["board_id"] == board["uuid"]
                && transition["project_id"] == serde_json::json!(model.project.project_id)
                && transition["package_id"] == serde_json::json!(id)
        });
        if !found {
            return Err(invalid(
                "padless footprint pin and geometry have no recorded placement producer",
            ));
        }
    }
    Ok(())
}

/// The source materialization still in force after replay and compensating edits.
pub(crate) fn placement_producer(
    model: &DesignModel,
    id: Uuid,
) -> Result<Option<&serde_json::Value>, EngineError> {
    use crate::substrate::Operation;
    let active = model
        .journal
        .get(..model.journal_cursor.applied_transaction_count)
        .ok_or_else(|| invalid("invalid padless placement history cursor"))?;
    // Replay already verified each compensation link and semantic inverse.
    // The inverse need not duplicate the source transition of its producer.
    let mut before = std::collections::BTreeMap::new();
    let mut last = None;
    for tx in active {
        before.insert(tx.transaction_id, last);
        if let Some(target) = tx.undo_of.or(tx.redo_of) {
            last = *before
                .get(&target)
                .ok_or_else(|| invalid("missing padless placement compensation target"))?;
        } else {
            for op in &tx.operations {
                match op {
                    Operation::CreateBoardPackage {
                        package_id,
                        materialized,
                        ..
                    }
                    | Operation::SetBoardPackagePackage {
                        package_id,
                        materialized,
                        ..
                    } if *package_id == id => last = Some(materialized),
                    Operation::DeleteBoardPackage { package_id, .. } if *package_id == id => {
                        last = None
                    }
                    _ => {}
                }
            }
        }
    }
    Ok(last)
}
