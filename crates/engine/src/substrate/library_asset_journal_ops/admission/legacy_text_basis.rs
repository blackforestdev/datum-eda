//! Verify a saved revision from the native board writer that registered
//! Footprint text styles as board-owned objects. Only the historical digest
//! uses that ownership. Live edits continue with the library registrations.
use super::*;

pub(super) fn matches(model: &DesignModel, sources: &ElectricalSelectionSnapshot) -> bool {
    if model.journal.last().map(|tip| &tip.after_model_revision) != Some(&model.model_revision) {
        return false;
    }
    let mut historical = model.objects.clone();
    let mut changed = false;
    for shard in model
        .source_shards
        .iter()
        .filter(|s| s.kind == SourceShardKind::BoardRoot)
    {
        let Ok(board) = sources.source_shard_value(&model.model_revision, shard.shard_id) else {
            return false;
        };
        for field in ["component_silkscreen_texts", "component_mechanical_texts"] {
            for (placed, rows) in board[field].as_object().into_iter().flatten() {
                let frozen = &board["component_footprint_sources"][placed];
                let owner = frozen["uuid"]
                    .as_str()
                    .and_then(|s| Uuid::parse_str(s).ok())
                    .and_then(|id| model.objects.get(&id));
                for id in rows
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|row| row.pointer("/source_style/uuid").and_then(Value::as_str))
                {
                    let owned_text =
                        ["silkscreen", "fab", "assembly", "mechanical"]
                            .iter()
                            .any(|field| {
                                frozen[*field]
                                    .as_array()
                                    .into_iter()
                                    .flatten()
                                    .any(|primitive| {
                                        primitive.pointer("/Text/uuid").and_then(Value::as_str)
                                            == Some(id)
                                    })
                            });
                    let Some((object, owner)) = Uuid::parse_str(id)
                        .ok()
                        .and_then(|id| historical.get_mut(&id))
                        .zip(owner)
                    else {
                        return false;
                    };
                    if !owned_text
                        || owner.domain != "pool"
                        || object.domain != "pool"
                        || (object.source_shard_id != owner.source_shard_id
                            && object.source_shard_id != shard.shard_id)
                    {
                        return false;
                    }
                    object.source_shard_id = shard.shard_id;
                    changed = true;
                }
            }
        }
    }
    changed
        && crate::substrate::compute_model_revision(
            &model.project.project_id,
            &model.source_shards,
            &historical,
        ) == model.model_revision
}
