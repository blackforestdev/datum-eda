//! Add missing native land patterns from a fresh migration without replacing workspace heads.
use crate::*;
use eda_engine::api::native_write::library_acquisition::AssetRevisionRef;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use uuid::Uuid;

fn call(path: &Path, request: Value) -> Result<Value> {
    Ok(eda_engine::api::Engine::library_store_request_with_source(
        path,
        request,
        cli_commit_source()?,
    )?)
}

fn footprints(path: &Path, store: &Value) -> Result<BTreeMap<Uuid, AssetRevisionRef>> {
    let mut rows = BTreeMap::new();
    let mut offset = 0;
    let mut limit = 64;
    let mut reader = eda_engine::api::Engine::new()?;
    let origin = cli_commit_source()?;
    loop {
        let page = reader.library_store_request_in_session(
            path,
            json!({
                "action":"search","store_id":store["store_id"],"expected_generation":store["generation"],
                "query":"","offset":offset,"limit":limit,"kind":"footprint","include_unavailable":false
            }),
            origin,
        );
        let page = match page {
            Err(error) if limit > 1 && error.to_string().contains("page exceeds host policy") => {
                limit /= 2;
                continue;
            }
            other => other?,
        };
        for row in page["results"]
            .as_array()
            .context("missing search results")?
        {
            let asset: AssetRevisionRef = serde_json::from_value(row["asset"].clone())?;
            rows.insert(asset.asset_id, asset);
        }
        if page["next_offset"].is_null() {
            return Ok(rows);
        }
        let next = page["next_offset"]
            .as_u64()
            .context("missing next search offset")?;
        if next <= offset {
            bail!("footprint search returned a non-advancing offset");
        }
        offset = next;
    }
}

pub(super) fn import(
    source: &Path,
    destination: &Path,
    batch_size: usize,
    refresh_source_geometry: bool,
    preview_only: bool,
) -> Result<Value> {
    if batch_size == 0 {
        bail!("batch size must be positive");
    }
    let source = source.canonicalize()?;
    let from = call(
        &source,
        json!({"action":"describe","include_source_coverage":true}),
    )?;
    let into = call(destination, json!({"action":"describe"}))?;
    if from["store_id"] == into["store_id"]
        || from["schema_version"] != 2
        || into["schema_version"] != 2
    {
        bail!(
            "adding missing footprints requires distinct schema2 source and destination libraries"
        );
    }
    let present = footprints(destination, &into)?;
    let available = footprints(&source, &from)?;
    let missing: Vec<_> = available
        .values()
        .filter(|r| !present.contains_key(&r.asset_id))
        .collect();
    let mut generation = into["generation"]
        .as_u64()
        .context("missing destination generation")?;
    let mut added = 0;
    for group in missing.chunks(batch_size).take_while(|_| !preview_only) {
        let mut pending = vec![group];
        while let Some(roots) = pending.pop() {
            let request = json!({
                "action":"import","request_id":Uuid::new_v4(),"store_id":into["store_id"],
                "expected_generation":generation,"candidate":source,
                "selection":{"store_id":from["store_id"],"expected_generation":from["generation"],"roots":roots}
            });
            match call(destination, request) {
                Ok(result) => {
                    generation = result["generation"].as_u64().context("missing committed generation")?;
                    added += roots.len();
                }
                Err(error) if roots.len() > 1 && capacity_error(&error) => {
                    let (first, second) = roots.split_at(roots.len() / 2);
                    pending.extend([second, first]);
                }
                Err(error) => return Err(error).with_context(|| format!(
                    "added {added} footprints through generation {generation}; stopped at {}; rerun to continue with remaining roots",
                    roots[0].asset_id)),
            }
        }
    }
    let mut revised = 0;
    let mut review_required = Vec::new();
    let mut review_reasons = std::collections::BTreeMap::new();
    let mut reviewed_groups = Vec::new();
    if refresh_source_geometry || preview_only {
        for (id, base) in &present {
            let Some(candidate) = available.get(id) else {
                continue;
            };
            if candidate == base {
                continue;
            }
            let get = |path, store: &Value, asset: &AssetRevisionRef| {
                call(
                    path,
                    json!({"action":"get","store_id":store["store_id"],"asset":asset}),
                )
            };
            let old = get(destination, &into, base)?;
            let new = get(&source, &from, candidate)?;
            if old["revision"]["payload_ref"] == new["revision"]["payload_ref"]
                && old["revision"]["dependencies"] == new["revision"]["dependencies"]
            {
                continue;
            }
            let sources = &new["provenance"]["sources"];
            if sources != &old["provenance"]["sources"]
                || new["provenance"]["origin_kind"] != "migration"
                || !new["revision"]["parents"]
                    .as_array()
                    .is_some_and(Vec::is_empty)
                || !sources
                    .as_array()
                    .is_some_and(|items| items.len() == 1 && items[0]["retained_blob"].is_string())
            {
                review_required.push(*id);
                review_reasons.insert(
                    *id,
                    "source evidence or migration lineage differs".to_string(),
                );
                continue;
            }
            let definition = json!({"kind":"footprints","object_id":id,"pool_path":"pool",
                "fields":{"restore_source_geometry":sources[0]["retained_blob"]}});
            let preview = call(
                destination,
                json!({"action":"preview_definition","store_id":into["store_id"],
                "expected_generation":generation,"base":base,"definition":definition}),
            );
            let preview = match preview {
                Ok(plan) => plan,
                Err(error)
                    if error
                        .to_string()
                        .contains("source geometry requires review:") =>
                {
                    review_required.push(*id);
                    review_reasons.insert(*id, error.to_string());
                    continue;
                }
                Err(error) => return Err(error),
            };
            let changes = preview["changes"]
                .as_array()
                .context("missing reviewed changes")?;
            if changes.is_empty() {
                continue;
            }
            reviewed_groups.push(json!({"footprint":base,"generation":generation,
                "digest":preview["preview_digest"],"changes":changes,"affected_users":preview["affected_users"]}));
            if preview_only {
                continue;
            }
            let result = call(
                destination,
                json!({"action":"commit_definition","request_id":Uuid::new_v4(),
                "store_id":into["store_id"],"expected_generation":generation,"base":base,"definition":definition,
                "expected_preview_digest":preview["preview_digest"],"actor":"datum-eda",
                "purpose":"Restore footprint and padstack geometry from identical retained KiCad source"}),
            )?;
            generation = result["generation"]
                .as_u64()
                .context("missing revised generation")?;
            revised += 1;
        }
    }
    Ok(
        json!({"source_coverage":from["source_coverage"],"source_footprints":available.len(),"added_footprints":added,"existing_footprints":present.len(),
              "revised_source_geometry":revised,"review_required":review_required,"review_reasons":review_reasons,"reviewed_groups":reviewed_groups,
              "preview_only":preview_only,"missing_footprints":missing.len(),"generation":generation,"store_id":into["store_id"]}),
    )
}

fn capacity_error(error: &anyhow::Error) -> bool {
    let message = error.to_string();
    [
        "host policy",
        "host resource policy",
        "file limit",
        "byte limit",
        "resource limit",
        "metadata exceeds",
        "bounded explicit roots",
    ]
    .iter()
    .any(|reason| message.contains(reason))
}
