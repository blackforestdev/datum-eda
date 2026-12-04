//! Admission binds mutable Project settings to the restricted typed manifest operations.
use super::*;

pub(super) fn verify_manifest(
    root: &Path,
    before: &DesignModel,
    candidate: &DesignModel,
    operations: &[Operation],
    limit: usize,
) -> Result<String, EngineError> {
    let head = |model: &DesignModel| {
        let mut heads = model
            .source_shards
            .iter()
            .filter(|h| h.kind == SourceShardKind::ProjectManifest);
        let manifest = heads
            .next()
            .cloned()
            .ok_or_else(|| refusal("missing managed Project manifest"))?;
        if heads.next().is_some() || manifest.relative_path != "project.json" {
            return Err(refusal("ambiguous managed Project manifest"));
        }
        Ok(manifest)
    };
    let mut expected_head = head(before)?;
    let observed = head(candidate)?;
    if expected_head == observed && before.project == candidate.project {
        return Ok(expected_head.content_hash);
    }
    let (original, _) =
        before.capture_source_shard_value_bounded(root, expected_head.shard_id, limit)?;
    // An authored header can have a valid noncanonical encoding. Preserve the
    // native admission owner's exact-value check before its first rewrite.
    if crate::substrate::journal::canonical_json_hash(&original)? != expected_head.content_hash {
        let raw = crate::substrate::library_asset_resolver::manifest_preimage(root, limit)?;
        if crate::substrate::sha256_hex(raw.as_bytes()) != expected_head.content_hash {
            return Err(refusal("stale managed Project header"));
        }
        crate::library_assets::verify_native_snapshot(raw.as_bytes(), &original)?;
    }
    let value = crate::substrate::working_manifest_postimage(
        &original,
        before.project.project_id,
        operations,
    )?
    .ok_or_else(|| refusal("working batch has no Project manifest operation"))?;
    crate::substrate::library_asset_resolver::validate_profile_header(&value)?;
    let (accepted, _) =
        candidate.capture_source_shard_value_bounded(root, observed.shard_id, limit)?;
    expected_head.content_hash = crate::substrate::journal::canonical_json_hash(&value)?;
    if expected_head != observed
        || value != accepted
        || candidate.project.project_id != before.project.project_id
        || candidate.project.schema_version != Some(2)
        || value.get("name").and_then(Value::as_str) != Some(&candidate.project.name)
        || value.get("project_display_units") != candidate.project.project_display_units.as_ref()
        || value.get("project_units_seed_receipt")
            != candidate.project.project_units_seed_receipt.as_ref()
    {
        return Err(refusal(
            "working Project header differs from its typed postimage",
        ));
    }
    Ok(expected_head.content_hash)
}
