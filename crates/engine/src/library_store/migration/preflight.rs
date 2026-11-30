//! Explicit one-source-at-a-time resource measurement, never startup conversion
//! or an engineering writer. Returned sizes derive a trusted host configuration.
use super::{
    inventory::{self, Source},
    payload::NativeInput,
};
use crate::{
    error::EngineError,
    library_assets::{
        Actor, AssetDigest, AssetProvenance, AssetRevision, AssetRevisionRef, Dependency, Evidence,
        OriginKind, Rights, encode_metadata, payload_reference_slots, verify_native_snapshot,
    },
    substrate::library_asset_operations::refusal,
};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

#[derive(Default, Serialize)]
pub(crate) struct Measurements {
    pub schema_version: u32,
    pub adapter_fingerprint: String,
    pub adapter_identity_version: u64,
    pub inventory_entries: u64,
    pub entries_without_artwork_or_courtyard_findings: u64,
    pub retained_with_unavailable_artwork_entries: u64,
    pub retained_with_open_courtyard_entries: u64,
    pub supported_entries: u64,
    pub declared_refusals: u64,
    pub conversion_refusals: u64,
    pub max_source_bytes: u64,
    pub max_native_payload_bytes: u64,
    pub max_sealed_metadata_bytes: u64,
    pub max_group_assets: u64,
    pub max_group_inventory_files: u64,
    pub max_group_forward_depth: u64,
    pub max_group_charged_bytes: u64,
    pub source_sets: Vec<Value>,
    pub largest_native_source: Option<String>,
    pub refusal_counts: BTreeMap<String, u64>,
    pub warning_counts: BTreeMap<String, u64>,
}

#[derive(Clone)]
struct NativeFact {
    edges: Vec<Uuid>,
    charged: u64,
    payload_digest: AssetDigest,
    manifest: super::manifest_measure::Node,
}

/// Caller selects and freezes these current sources. No publisher/wire request
/// can install the resulting profile or raise an already configured service cap.
pub(crate) fn measure(
    sources: &[Source],
    actor: &str,
    purpose: &str,
) -> Result<Measurements, EngineError> {
    let mut result = Measurements {
        schema_version: 1,
        adapter_fingerprint: super::adapter_identity::fingerprint().into(),
        adapter_identity_version: super::adapter_identity::VERSION,
        ..Measurements::default()
    };
    let discovery_bytes = super::manifest_measure::discovery_size()?;
    let mut native_graph = BTreeMap::<Uuid, NativeFact>::new();
    for source in sources {
        use sha2::{Digest, Sha256};
        let mut source_digest = Sha256::new();
        let count = inventory::enumerate(source, |item| {
            result.inventory_entries += 1;
            result.max_source_bytes = result.max_source_bytes.max(item.source_bytes);
            source_digest.update(encode_metadata(&item)?);
            if item.declared_status == "refused" {
                result.declared_refusals += 1;
                *result
                    .refusal_counts
                    .entry(
                        item.refusal
                            .clone()
                            .unwrap_or_else(|| "source unavailable".into()),
                    )
                    .or_default() += 1;
                return Ok(());
            }
            let group = match super::input::read_group(&item) {
                Ok(group) => group,
                Err(EngineError::Import(error)) if item.source_kind == "installed_footprints" => {
                    // These entries were previously Unchecked. The unchanged
                    // converter's actual refusal is explicit, never success.
                    result.conversion_refusals += 1;
                    *result.refusal_counts.entry(error.to_string()).or_default() += 1;
                    return Ok(());
                }
                Err(error) => return Err(error),
            };
            let native = matches!(
                source,
                Source::NativePool { .. } | Source::ManagedProject { .. }
            );
            measure_group(
                &group.inputs,
                actor,
                purpose,
                &mut result,
                discovery_bytes,
                if native {
                    Some(&mut native_graph)
                } else {
                    None
                },
            )?;
            let range_limited = group
                .warnings
                .iter()
                .any(|w| w.starts_with("source-artwork-range:"));
            let open = group
                .warnings
                .iter()
                .any(|w| w.starts_with("source-courtyard-open:"));
            result.retained_with_unavailable_artwork_entries += u64::from(range_limited);
            result.retained_with_open_courtyard_entries += u64::from(open);
            for warning in group.warnings.into_iter().collect::<BTreeSet<_>>() {
                *result.warning_counts.entry(warning).or_default() += 1;
            }
            result.entries_without_artwork_or_courtyard_findings +=
                u64::from(!range_limited && !open);
            result.supported_entries += 1;
            Ok(())
        })?;
        if let Source::ManagedProject { path } = source {
            super::history::measure::observe(path, &mut result, &mut source_digest)?;
        }
        result
            .source_sets
            .push(json!({"source":source,"entries":count,
            "inventory_fingerprint":format!("sha256:{:x}",source_digest.finalize())}));
    }
    // A native component can refer across files and configured native sources.
    // Measure those real forward closures, not one-file groups mislabeled as a
    // full Part dependency bound. Payloads have already been dropped here.
    for id in native_graph.keys() {
        let mut seen = BTreeSet::new();
        let mut visiting = BTreeSet::new();
        fn walk(
            id: Uuid,
            graph: &BTreeMap<Uuid, NativeFact>,
            seen: &mut BTreeSet<Uuid>,
            visiting: &mut BTreeSet<Uuid>,
        ) -> Result<(u64, u64), EngineError> {
            if !visiting.insert(id) {
                return Err(refusal("native source inheritance/dependency cycle"));
            }
            let Some(node) = graph.get(&id) else {
                visiting.remove(&id);
                return Ok((0, 0));
            };
            let first = seen.insert(id);
            let mut bytes = if first { node.charged } else { 0 };
            let mut depth = 0;
            for child in &node.edges {
                let (n, d) = walk(*child, graph, seen, visiting)?;
                bytes = bytes
                    .checked_add(n)
                    .ok_or_else(|| refusal("native closure size overflow"))?;
                depth = depth.max(d);
            }
            visiting.remove(&id);
            Ok((bytes, depth + 1))
        }
        let (bytes, depth) = walk(*id, &native_graph, &mut seen, &mut visiting)?;
        result.max_group_assets = result.max_group_assets.max(seen.len() as u64);
        // Each standalone native input retains its payload, exact source,
        // revision and provenance; the selected closure adds one manifest.
        // Counting these per observed node conservatively includes duplicates.
        let native_files = (seen.len() as u64)
            .checked_mul(4)
            .and_then(|n| n.checked_add(1))
            .ok_or_else(|| refusal("native closure file inventory overflow"))?;
        result.max_group_inventory_files = result.max_group_inventory_files.max(native_files);
        result.max_group_forward_depth = result.max_group_forward_depth.max(depth);
        let (manifest_bytes, files) = super::manifest_measure::measure(
            seen.iter()
                .filter_map(|id| native_graph.get(id).map(|fact| &fact.manifest)),
        )?;
        result.max_sealed_metadata_bytes = result
            .max_sealed_metadata_bytes
            .max(manifest_bytes)
            .max(discovery_bytes);
        result.max_group_inventory_files = result.max_group_inventory_files.max(files);
        result.max_group_charged_bytes = result.max_group_charged_bytes.max(
            bytes
                .checked_add(manifest_bytes)
                .and_then(|n| n.checked_add(discovery_bytes))
                .ok_or_else(|| refusal("selected manifest charge overflow"))?,
        );
    }
    // This is an observed current-source result, not a blanket limit for future
    // unknown libraries, a latency promise or permission to enable a writer.
    Ok(result)
}

fn measure_group(
    inputs: &[NativeInput],
    actor: &str,
    purpose: &str,
    result: &mut Measurements,
    discovery_bytes: u64,
    mut native_graph: Option<&mut BTreeMap<Uuid, NativeFact>>,
) -> Result<(), EngineError> {
    let placeholder = AssetDigest::parse(format!("sha256:{}", "0".repeat(64)))?;
    let mut graph = BTreeMap::<Uuid, Vec<Uuid>>::new();
    let mut charged = 0u64;
    let mut unique_sources = BTreeSet::new();
    let mut metadata_records = BTreeSet::new();
    let mut payload_records = BTreeSet::new();
    let mut measured_nodes = Vec::new();
    for input in inputs {
        let mut value: Value = serde_json::from_slice(&input.payload)?;
        verify_native_snapshot(&input.payload, &value)?;
        let object = value
            .as_object_mut()
            .ok_or_else(|| refusal("native payload is not an object"))?;
        object
            .entry("schema_version")
            .or_insert(json!(input.schema_version));
        let policy = crate::substrate::library_asset_resolver::counter_policy(
            input.kind,
            input.schema_version,
        )?;
        if policy.object_revision {
            object.remove("object_revision");
        }
        if policy.model_revision {
            object.remove("model_revision");
        }
        let id: Uuid = serde_json::from_value(value["uuid"].clone())?;
        let payload = format!(
            "{}\n",
            crate::ir::serialization::to_json_deterministic(&value)?
        )
        .into_bytes();
        let slots = payload_reference_slots(input.kind, &value)?;
        graph.insert(id, slots.iter().map(|s| s.target_id).collect());
        // Digest spellings have fixed length. Placeholder refs are used solely
        // to measure metadata shape; they are never returned as engineering data.
        let dependencies = slots
            .into_iter()
            .map(|s| Dependency {
                role: s.path.last().cloned().unwrap_or_default(),
                payload_path: s.path,
                target: AssetRevisionRef {
                    asset_id: s.target_id,
                    revision_id: placeholder.clone(),
                },
            })
            .collect();
        let source_digest = AssetDigest::blob(&input.source);
        let provenance = AssetProvenance {
            schema_version: 1,
            authors: vec![],
            created_at: None,
            change_actor: Some(Actor {
                recorded_id: Some(actor.into()),
                display_name: None,
                verification_evidence: vec![],
            }),
            changed_at: None,
            change_summary: Some(purpose.into()),
            origin_kind: OriginKind::Migration,
            source_assets: vec![],
            sources: vec![Evidence {
                title: "Exact migration source".into(),
                issuer: None,
                document_revision: None,
                locator: Some(input.locator.clone()),
                retained_blob: Some(source_digest.clone()),
                access_note: None,
            }],
            rights: Rights {
                license_expression: None,
                attribution: vec![],
                restrictions: vec![],
                evidence: vec![],
            },
            evidence: vec![],
            extensions: None,
        };
        let provenance_bytes = encode_metadata(&provenance)?;
        let revision = AssetRevision {
            schema_version: 1,
            asset_id: id,
            kind: input.kind,
            payload_schema_version: 1,
            payload_ref: AssetDigest::blob(&payload),
            parents: vec![],
            dependencies,
            provenance_ref: provenance.fingerprint()?,
            extensions: None,
        };
        let revision_bytes = encode_metadata(&revision)?;
        let upgrade = crate::library_assets::CourtyardUpgrade::measured_bytes(&revision, &payload)?;
        let manifest_node = super::manifest_measure::Node {
            reference: revision.reference()?,
            provenance: revision.provenance_ref.clone(),
            payload: (revision.payload_ref.clone(), payload.len() as u64),
            source: (source_digest.clone(), input.source.len() as u64),
        };
        measured_nodes.push(manifest_node.clone());
        metadata_records.insert(revision.reference()?.revision_id);
        metadata_records.insert(revision.provenance_ref.clone());
        payload_records.insert(revision.payload_ref.clone());
        let node_charge = (payload.len() * 2
            + revision_bytes.len()
            + provenance_bytes.len()
            + input.source.len()) as u64;
        let node_charge = node_charge
            .checked_add(upgrade)
            .ok_or_else(|| refusal("preflight footprint upgrade byte total overflow"))?;
        if let Some(graph) = native_graph.as_mut() {
            let fact = NativeFact {
                edges: graph_edges(&revision),
                charged: node_charge,
                payload_digest: revision.payload_ref.clone(),
                manifest: manifest_node,
            };
            if let Some(prior) = graph.get(&id) {
                if prior.payload_digest != fact.payload_digest {
                    return Err(refusal(format!(
                        "configured native sources have conflicting current payloads for {id}; source ownership needs explicit disposition"
                    )));
                }
            } else {
                graph.insert(id, fact);
            }
        }
        let largest = upgrade.max(payload.len() as u64);
        if largest > result.max_native_payload_bytes {
            result.max_native_payload_bytes = largest;
            result.largest_native_source = Some(input.locator.clone());
        }
        result.max_sealed_metadata_bytes = result
            .max_sealed_metadata_bytes
            .max(revision_bytes.len().max(provenance_bytes.len()) as u64);
        // Inventory owns exact payload, VerifiedPayload owns its checked copy;
        // count metadata and retained evidence separately, once per digest.
        charged = charged
            .checked_add((payload.len() * 2 + revision_bytes.len() + provenance_bytes.len()) as u64)
            .and_then(|size| size.checked_add(upgrade))
            .ok_or_else(|| refusal("preflight byte total overflow"))?;
        if unique_sources.insert(source_digest) {
            charged = charged
                .checked_add(input.source.len() as u64)
                .ok_or_else(|| refusal("source byte total overflow"))?;
        }
    }
    fn depth(
        id: Uuid,
        graph: &BTreeMap<Uuid, Vec<Uuid>>,
        visiting: &mut BTreeSet<Uuid>,
    ) -> Result<u64, EngineError> {
        if !visiting.insert(id) {
            return Err(refusal("native preflight dependency cycle"));
        }
        let mut maximum = 0;
        if let Some(children) = graph.get(&id) {
            for child in children {
                maximum = maximum.max(depth(*child, graph, visiting)?);
            }
        }
        visiting.remove(&id);
        Ok(maximum + 1)
    }
    let mut maximum = 0;
    for id in graph.keys() {
        maximum = maximum.max(depth(*id, &graph, &mut BTreeSet::new())?);
    }
    result.max_group_assets = result.max_group_assets.max(graph.len() as u64);
    result.max_group_inventory_files = result
        .max_group_inventory_files
        .max((metadata_records.len() + payload_records.len() + unique_sources.len() + 1) as u64);
    result.max_group_forward_depth = result.max_group_forward_depth.max(maximum);
    let (manifest_bytes, files) = super::manifest_measure::measure(&measured_nodes)?;
    result.max_sealed_metadata_bytes = result
        .max_sealed_metadata_bytes
        .max(manifest_bytes)
        .max(discovery_bytes);
    result.max_group_inventory_files = result.max_group_inventory_files.max(files);
    result.max_group_charged_bytes = result.max_group_charged_bytes.max(
        charged
            .checked_add(manifest_bytes)
            .and_then(|n| n.checked_add(discovery_bytes))
            .ok_or_else(|| refusal("selected manifest charge overflow"))?,
    );
    Ok(())
}

fn graph_edges(revision: &AssetRevision) -> Vec<Uuid> {
    revision
        .dependencies
        .iter()
        .map(|d| d.target.asset_id)
        .collect()
}
