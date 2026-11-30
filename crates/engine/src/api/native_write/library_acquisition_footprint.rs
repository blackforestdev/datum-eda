//! Atomic acquisition of one supported source footprint and its full closure.
use super::{LibraryAcquisitionRequest, PreparedWrite, WriteProvenance};
use crate::api::native_write::{
    context::BatchComposer,
    imports::{import_map_shard_operation, source_shard_id_for_relative_path},
    library::{PoolLibraryObjectTarget, PoolLibraryOperationSpec, build_pool_library_write},
    registry::NativeWriteContext,
};
use crate::substrate::Operation;
use crate::{error::EngineError, import::kicad_footprint_library};
use serde_json::{Value, json};

pub(super) fn build(
    context: &NativeWriteContext<'_>,
    provenance: WriteProvenance,
    request: LibraryAcquisitionRequest,
) -> Result<PreparedWrite, EngineError> {
    let converted = kicad_footprint_library::convert(&request.source_path)?;
    if converted.source_hash != request.expected_source_hash
        || converted.footprint.name != request.symbol_name
    {
        return Err(EngineError::Validation(
            "Footprint source changed since preview; load and preview it again".into(),
        ));
    }
    let mut objects = vec![
        (
            "packages",
            converted.package.uuid,
            serde_json::to_value(&converted.package)?,
        ),
        (
            "footprints",
            converted.footprint.uuid,
            serde_json::to_value(&converted.footprint)?,
        ),
    ];
    for stack in converted.unique_padstack_definitions()? {
        objects.push(("padstacks", stack.uuid, serde_json::to_value(stack)?));
    }
    let mut specs = vec![];
    let mut entries = vec![];
    for (kind, id, mut object) in objects {
        let existing = context.model.objects.get(&id);
        if existing.is_some() && kind != "padstacks" {
            return Err(EngineError::Validation(
                "This footprint is already in the Project library; use the saved definition".into(),
            ));
        }
        let target = PoolLibraryObjectTarget::new("pool", kind, id);
        object["schema_version"] = json!(1);
        if existing.is_none() {
            object["source_provenance"] = json!({
                "source_tool":"kicad_footprint","source_path":converted.source_path,
                "source_hash":converted.source_hash,"source_name":converted.footprint.name,
                "copyright":null,"license":null,
                "source_rights":"Source rights are not inferred from file format or directory name",
                "conversion":"Datum native source-library conversion; unsupported required features refuse",
                "warnings":converted.warnings,
            });
        }
        if kind == "footprints" {
            object["original_kicad_source"] = json!(converted.source_document);
        }
        let source_shard_id = if let Some(existing) = existing {
            let saved =
                super::super::schematic_library::materialized_pool_object(context.model, id, kind)?;
            verify_saved_padstack(context, id, saved, &object)?;
            existing.source_shard_id
        } else {
            let shard = source_shard_id_for_relative_path(&target.relative_path);
            specs.push(PoolLibraryOperationSpec::Create { target, object });
            shard
        };
        entries.push(crate::substrate::ImportMapEntry {
            import_key: if existing.is_some() {
                format!(
                    "kicad:footprint-library:{}:padstack:{id}",
                    converted.footprint.uuid
                )
            } else {
                format!("kicad:footprint-library:{id}")
            },
            object_id: id,
            source_shard_id,
            status: Default::default(),
            source_tool: "kicad_footprint".into(),
            source_path: converted.source_path.to_string_lossy().into_owned(),
            source_object_ref: converted.footprint.name.clone(),
            source_hash: converted.source_hash.clone(),
        });
    }
    let prepared =
        build_pool_library_write(context.model, provenance.clone(), Some("pool"), specs)?;
    BatchComposer::compose(context.model, provenance)
        .push_ops(prepared.batch.operations)
        .push_ops([import_map_shard_operation(
            format!(
                ".datum/import_map/kicad-footprint-library-{}.json",
                converted.footprint.uuid
            ),
            entries,
        )?])
        .finish()
}

fn conflicting_padstack(id: uuid::Uuid) -> EngineError {
    EngineError::Validation(format!(
        "Padstack {id} already identifies a different definition"
    ))
}

fn verify_saved_padstack(
    context: &NativeWriteContext<'_>,
    id: uuid::Uuid,
    mut saved: Value,
    expected: &Value,
) -> Result<(), EngineError> {
    // Acquisition batches embed their first source's envelope directly
    // on the stack. Recognize that exact envelope through its recorded Footprint.
    if let Some(envelope) = saved.get("source_provenance") {
        let origin = context
            .model
            .import_map
            .get(&format!("kicad:footprint-library:{id}"))
            .filter(|origin| origin.object_id == id && origin.source_tool == "kicad_footprint")
            .ok_or_else(|| conflicting_padstack(id))?;
        // An edit of the first Footprint can validly remove every use of the stack.
        // Authenticate its original envelope and import entry in the same journal batch.
        let original_entry = serde_json::to_value(origin)?;
        let verified = context.model.journal.iter().rev().any(|record| {
            record.operations.iter().any(|op| matches!(op,
                Operation::CreatePoolLibraryObject { object_id, object_kind, object, .. }
                if *object_id == id && object_kind == "padstacks"
                    && object.get("source_provenance") == Some(envelope)))
                && record.operations.iter().any(|op| matches!(op,
                    Operation::CreateImportMapShard { shard, .. }
                    if shard["entries"].as_array().is_some_and(|entries| entries.contains(&original_entry))))
        });
        if !verified {
            return Err(conflicting_padstack(id));
        }
        saved.as_object_mut().unwrap().remove("source_provenance");
    }
    if &saved != expected {
        return Err(conflicting_padstack(id));
    }
    Ok(())
}
