//! A reviewed repair of one retained footprint and its exact native padstacks.
use super::*;
use crate::library_assets::{OriginKind, VerifiedAsset, unchanged_outside_fields};
use rusqlite::OptionalExtension;

fn requires_review(why: &str) -> EngineError {
    refusal(format!("source geometry requires review: {why}"))
}

// Follow immutable parents only across journal entries produced by the retained-source
// repair operation. An ordinary edit with the same actor or purpose stays protected.
fn repair_lineage(
    conn: &Connection,
    asset: &VerifiedAsset,
    digest: &AssetDigest,
    limits: LibraryAssetLimits,
) -> Result<bool, EngineError> {
    let mut current = asset;
    let mut ancestor;
    let mut used = 0;
    for _ in 0..=limits.depth {
        if current.provenance().sources.as_slice() != asset.provenance().sources.as_slice()
            || !matches!(current.provenance().sources.as_slice(), [evidence] if evidence.retained_blob.as_ref() == Some(digest))
        {
            return Ok(false);
        }
        if current.provenance().origin_kind == OriginKind::Migration {
            return Ok(current.revision().parents.is_empty());
        }
        let [parent] = current.revision().parents.as_slice() else {
            return Ok(false);
        };
        if parent.asset_id != current.reference().asset_id {
            return Ok(false);
        }
        let receipt:Option<(String,String,String,String,String)>=conn.query_row(
            "SELECT t.request,t.request_hash,t.transaction_uuid,t.before_heads,t.result
             FROM workspace_transactions t
             WHERE t.operation='commit_definition'
               AND json_extract(t.request,'$.definition.fields.restore_source_geometry')=?1
               AND EXISTS (SELECT 1 FROM json_each(t.after_heads,'$.heads') h
                 WHERE json_extract(h.value,'$.revision_id')=?2 AND json_extract(h.value,'$.asset_id')=?3)",
            rusqlite::params![digest.as_str(),current.reference().revision_id.as_str(),parent.asset_id.to_string()],
            |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?))).optional()?;
        let Some((request, hash, id, before, result)) = receipt else {
            return Ok(false);
        };
        let request: Value = serde_json::from_str(&request)?;
        let before: Value = serde_json::from_str(&before)?;
        let result: Value = serde_json::from_str(&result)?;
        if writer::request_hash(&request)?.as_str() != hash
            || request["action"] != "commit_definition"
            || request["request_id"] != id
            || result["transaction_id"] != id
            || result["outcome"] != "committed"
            || request["definition"]["kind"] != "footprints"
            || request["definition"]["fields"]
                .as_object()
                .is_none_or(|f| f.len() != 1)
            || !before["heads"]
                .as_array()
                .is_some_and(|refs| refs.contains(&json!(parent)))
            || !result["changed_assets"]
                .as_array()
                .is_some_and(|refs| refs.contains(&json!(current.reference())))
        {
            return Ok(false);
        }
        ancestor = closure::exact(conn, parent, limits, &mut used)?.asset;
        current = &ancestor;
    }
    Ok(false)
}

pub(super) fn plan(
    conn: &Connection,
    generation: u64,
    base: Option<AssetRevisionRef>,
    definition: &LibraryDefinitionRequest,
    limits: LibraryAssetLimits,
) -> Result<DefinitionPlan, EngineError> {
    let base = base.ok_or_else(|| refusal("source repair requires an existing footprint"))?;
    if definition.kind != "footprints"
        || definition.fields.len() != 1
        || base.asset_id != definition.object_id
        || v2::current(conn, base.asset_id)?.as_ref() != Some(&base)
    {
        return Err(refusal("invalid or stale source repair selection"));
    }
    let source = closure::resolve(conn, std::slice::from_ref(&base), limits)?;
    let footprint = &source.assets[&base];
    if footprint.revision().kind != AssetKind::Footprint {
        return Err(refusal("source geometry repair requires a footprint root"));
    }
    let [evidence] = footprint.provenance().sources.as_slice() else {
        return Err(requires_review("ambiguous retained source"));
    };
    let digest = evidence
        .retained_blob
        .as_ref()
        .ok_or_else(|| requires_review("missing retained blob"))?;
    let locator = evidence
        .locator
        .as_deref()
        .ok_or_else(|| requires_review("missing source locator"))?;
    if definition.fields["restore_source_geometry"].as_str() != Some(digest.as_str()) {
        return Err(requires_review(
            "source digest differs from the selected library",
        ));
    }
    let bytes = source
        .blobs
        .get(digest)
        .ok_or_else(|| refusal("retained footprint blob unavailable"))?;
    let text =
        std::str::from_utf8(bytes).map_err(|_| refusal("invalid retained footprint UTF-8"))?;
    let converted = crate::import::kicad_footprint_library::convert_retained(
        Path::new(locator),
        text.to_owned(),
    )
    .map_err(|e| requires_review(&format!("retained source conversion failed: {e}")))?;
    if converted.footprint.uuid != base.asset_id || converted.source_hash != digest.as_str() {
        return Err(requires_review("source identity or content changed"));
    }
    let mut regenerated = BTreeMap::from([(
        converted.footprint.uuid,
        serde_json::to_value(converted.footprint)?,
    )]);
    for stack in converted.padstacks {
        regenerated.insert(stack.uuid, serde_json::to_value(stack)?);
    }
    let mut changes = Vec::new();
    let mut affected = BTreeSet::new();
    for (reference, asset) in &source.assets {
        let Some(mut raw) = regenerated.remove(&reference.asset_id) else {
            if asset.revision().kind == AssetKind::Padstack {
                return Err(requires_review(
                    "existing padstack has no corresponding source land",
                ));
            }
            continue;
        };
        raw["schema_version"] = json!(1);
        let json = serde_json::to_string(&raw)?;
        let old = asset.payload().raw_bytes();
        if unchanged_outside_fields(old, json.as_bytes(), &[])? {
            continue;
        }
        if !repair_lineage(conn, asset, digest, limits)?
            || asset.provenance().sources != footprint.provenance().sources
        {
            return Err(requires_review(
                "changed definition has authored history or different provenance",
            ));
        }
        let allowed = match asset.revision().kind {
            AssetKind::Footprint => crate::library_assets::footprint_geometry_refresh(
                old,
                json.as_bytes(),
                json.as_bytes(),
            )?,
            AssetKind::Padstack => unchanged_outside_fields(
                old,
                json.as_bytes(),
                &[
                    "layer_span",
                    "aperture",
                    "drill_nm",
                    "plated",
                    "mask_geometry",
                    "routing_anchor_offset_nm",
                    "process_faces",
                    "mask_policy",
                    "paste_policy",
                    "zone_connection",
                    "thermal",
                    "pad_function",
                ],
            )?,
            _ => false,
        };
        if !allowed {
            return Err(requires_review("differences outside source geometry"));
        }
        affected.extend(v2::affected(conn, reference, limits.files)?);
        if affected.len() > limits.files {
            return Err(refusal("source repair exceeds affected asset limit"));
        }
        changes.push(DefinitionChange {
            kind: asset.revision().kind,
            base: Some(reference.clone()),
            payload_json: json,
        });
    }
    if !regenerated.is_empty() {
        return Err(requires_review(
            "new padstack identities require a source acquisition",
        ));
    }
    let refs: Vec<_> = affected.iter().cloned().collect();
    let dependencies = if refs.is_empty() {
        vec![base.clone()]
    } else {
        let snapshot = closure::resolve(conn, &refs, limits)?;
        for r in &affected {
            if !repair_lineage(conn, &snapshot.assets[r], digest, limits)? {
                return Err(requires_review(
                    "affected library definition has authored history",
                ));
            }
        }
        snapshot.assets.into_keys().collect()
    };
    let store: String = conn.query_row(
        "SELECT store_uuid FROM store_metadata WHERE singleton=1",
        [],
        |row| row.get(0),
    )?;
    let preview_digest = AssetDigest::blob(&encode_metadata(&json!({
        "domain":"datum-source-geometry-v1","store":store,"generation":generation,"base":base,
        "source":digest,"dependencies":dependencies,"changes":changes
    }))?);
    let plan = DefinitionPlan {
        changes,
        dependencies,
        preview_digest,
    };
    if !plan.changes.is_empty() {
        v2::validate_definition_plan(conn, &plan, limits)?;
    }
    Ok(plan)
}
