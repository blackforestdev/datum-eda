//! Native form plans become one immutable-content/head/history transaction.
//! Dependent repins use the same pure revision planner as ordinary revisions.
use super::super::authoring::DefinitionPlan;
use super::*;
use crate::{
    api::native_write::{
        WriteProvenance,
        library_asset_adoption::{self, CandidateChange, CandidateRequest},
    },
    library_assets::{
        Actor, AssetKind, AssetProvenance, AssetRevision, Dependency, OriginKind, Rights,
        VerifiedAsset, encode_metadata, payload_reference_slots,
    },
    substrate::{
        library_asset_operations::{LibraryContent, LibraryRecordType},
        library_asset_resolver::release::LibraryReleaseSnapshot,
    },
};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn raw_plan(
    conn: &Connection,
    kind: AssetKind,
    payload_json: String,
    limits: LibraryAssetLimits,
) -> Result<DefinitionPlan, EngineError> {
    if payload_json.len() > limits.blob_bytes {
        return Err(refusal("new definition exceeds host blob admission"));
    }
    let value: Value = crate::library_assets::reader_view::read(payload_json.as_bytes())?;
    crate::pool::panel_intent::validate_authoring(&value)?;
    crate::library_assets::payload_edit::validate_raw_payload(payload_json.as_bytes())?;
    let mut roots = Vec::new();
    for slot in payload_reference_slots(kind, &value)? {
        roots.push(
            current(conn, slot.target_id)?
                .ok_or_else(|| refusal("new definition dependency is not available"))?,
        );
    }
    if kind == AssetKind::PinPadMap {
        // Map ownership is contextual, not a forward dependency: qualify its
        // actual current Part without introducing a Part/Map dependency cycle.
        let part: Uuid = serde_json::from_value(value["part"].clone())?;
        roots.push(
            current(conn, part)?
                .ok_or_else(|| refusal("new PinPadMap owner Part is not available"))?,
        );
    }
    roots.sort();
    roots.dedup();
    let dependencies = if roots.is_empty() {
        vec![]
    } else {
        super::super::closure::resolve(conn, &roots, limits)?
            .assets
            .into_keys()
            .collect()
    };
    Ok(DefinitionPlan {
        preview_digest: AssetDigest::blob(payload_json.as_bytes()),
        dependencies,
        changes: vec![super::super::authoring::DefinitionChange {
            kind,
            base: None,
            payload_json,
        }],
    })
}

pub(super) fn commit(
    conn: &mut Connection,
    id: Uuid,
    expected: u64,
    value: &Value,
    plan: DefinitionPlan,
    actor: String,
    purpose: String,
    changed_at: Option<String>,
    scope: Option<Vec<Uuid>>,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    if actor.trim().is_empty() || purpose.trim().is_empty() {
        return Err(refusal(
            "definition save requires recorded actor and purpose",
        ));
    }
    let read = conn.transaction()?;
    if generation(&read)? != expected {
        return Err(refusal("library changed before definition preparation"));
    }
    let changed_at = super::super::revision_sequence::save_time(&read, changed_at)?;
    validate_definition_plan(&read, &plan, limits)?;
    let mut snapshot = if plan.dependencies.is_empty() {
        write::empty_snapshot(&read)?
    } else {
        super::super::closure::resolve(&read, &plan.dependencies, limits)?
    };
    let mut changed = BTreeMap::<Uuid, AssetRevisionRef>::new();
    let mut new_roots = BTreeSet::new();
    let source = serde_json::from_value(value["commit_source"].clone())?;
    let provenance = WriteProvenance::new(actor, source, purpose);
    let mut changes = plan.changes;
    if value["definition"]["fields"]
        .get("restore_source_geometry")
        .is_some()
        && changes.len() > 1
    {
        // Build all edited leaves before repinning any common parent. Undo and
        // history then see one direct successor for each affected identity.
        let selected = changes[0].base.as_ref().unwrap().asset_id;
        let edits = changes.drain(..).map(|c| (c.base.unwrap(), c.payload_json));
        let request = CandidateRequest {
            expected_catalog: snapshot.manifest.fingerprint()?,
            change: CandidateChange::revision_group(selected, edits, limits.blob_bytes)?,
            changed_at: changed_at.clone(),
            provenance_override: None,
        };
        let roots: Vec<_> = snapshot.assets.keys().cloned().collect();
        let draft = library_asset_adoption::capture::revise_inventory(
            &|id| super::super::revision_sequence::next(&read, id, value),
            &roots,
            &snapshot.assets,
            &provenance,
            request,
            limits,
        )?;
        append_content(&mut snapshot, draft.content)?;
        for reference in draft.changed {
            refresh(&mut snapshot, &reference, limits)?;
            changed.insert(reference.asset_id, reference);
        }
    }
    for change in changes {
        if let Some(original) = change.base {
            let base = snapshot
                .assets
                .keys()
                .find(|r| r.asset_id == original.asset_id)
                .cloned()
                .ok_or_else(|| refusal("definition base is outside selected sources"))?;
            let roots: Vec<_> = snapshot.assets.keys().cloned().collect();
            let request = CandidateRequest {
                expected_catalog: snapshot.manifest.fingerprint()?,
                change: CandidateChange::native_edit(base, change.payload_json, limits.blob_bytes)?,
                changed_at: changed_at.clone(),
                provenance_override: None,
            };
            let draft = library_asset_adoption::capture::revise_inventory(
                &|id| super::super::revision_sequence::next(&read, id, value),
                &roots,
                &snapshot.assets,
                &provenance,
                request,
                limits,
            )?;
            append_content(&mut snapshot, draft.content)?;
            for reference in draft.changed {
                refresh(&mut snapshot, &reference, limits)?;
                changed.insert(reference.asset_id, reference);
            }
        } else {
            let reference = create(
                &read,
                value,
                &mut snapshot,
                change.kind,
                &change.payload_json,
                &provenance,
                changed_at.clone(),
                limits,
            )?;
            new_roots.insert(reference.asset_id);
            changed.insert(reference.asset_id, reference);
        }
    }
    if changed.is_empty() {
        return Err(refusal("definition save has no engineering change"));
    }
    let heads: Vec<_> = changed.into_values().collect();
    let retained_roots = write::roots_for(&read, &heads)?;
    let roots = heads
        .iter()
        .filter(|r| retained_roots.contains(&r.asset_id) || new_roots.contains(&r.asset_id))
        .cloned()
        .collect();
    read.commit()?;
    // Coalesce passes an explicit scope so the retired (vacated) padstack heads
    // are dropped alongside the changed footprints; Create/CommitDefinition pass
    // None and scope only the assets they change.
    let scope = scope.map(|explicit| {
        explicit
            .into_iter()
            .chain(heads.iter().map(|r| r.asset_id))
            .collect()
    });
    write::commit(
        conn,
        id,
        expected,
        value,
        snapshot,
        write::Heads { heads, roots },
        scope,
        limits,
    )
}

pub(super) fn create(
    conn: &Connection,
    request: &Value,
    snapshot: &mut LibraryReleaseSnapshot,
    kind: AssetKind,
    payload: &str,
    author: &WriteProvenance,
    changed_at: Option<String>,
    limits: LibraryAssetLimits,
) -> Result<AssetRevisionRef, EngineError> {
    let mut raw: Value = crate::library_assets::reader_view::read(payload.as_bytes())?;
    crate::pool::panel_intent::validate_authoring(&raw)?;
    if kind == AssetKind::Footprint {
        crate::pool::legacy_footprint::validate_edit(None, &raw)?;
    }
    if kind == AssetKind::Symbol {
        crate::pool::pin_numbers::validate_drawing_edit(None, &raw)?;
    }
    let object = raw
        .as_object_mut()
        .ok_or_else(|| refusal("new definition must be an object"))?;
    if object
        .get("schema_version")
        .is_some_and(|v| v.as_u64() != Some(1))
    {
        return Err(refusal("new definition schema is unsupported"));
    }
    object.insert("schema_version".into(), json!(1));
    let counters = crate::substrate::library_asset_resolver::counter_policy(kind, 1)?;
    if counters.object_revision {
        object.remove("object_revision");
    }
    if counters.model_revision {
        object.remove("model_revision");
    }
    let asset_id: Uuid = serde_json::from_value(raw["uuid"].clone())?;
    let mut dependencies = Vec::new();
    for slot in payload_reference_slots(kind, &raw)? {
        let target = snapshot
            .assets
            .iter()
            .find(|(r, a)| r.asset_id == slot.target_id && a.revision().kind == slot.kind)
            .map(|(r, _)| r.clone())
            .ok_or_else(|| refusal("new definition dependency is unavailable"))?;
        dependencies.push(Dependency {
            role: slot
                .path
                .last()
                .ok_or_else(|| refusal("empty dependency slot"))?
                .clone(),
            payload_path: slot.path,
            target,
        });
    }
    dependencies.sort_by(|a, b| (&a.payload_path, &a.role).cmp(&(&b.payload_path, &b.role)));
    let payload =
        crate::library_assets::payload_edit::encode_edit(payload.as_bytes(), &raw)?.into_bytes();
    if payload.len() > limits.blob_bytes {
        return Err(refusal("new definition exceeds host blob admission"));
    }
    let provenance = AssetProvenance {
        schema_version: 1,
        authors: vec![],
        created_at: None,
        change_actor: Some(Actor {
            recorded_id: Some(author.actor.clone()),
            display_name: None,
            verification_evidence: vec![],
        }),
        changed_at,
        change_summary: Some(author.reason.clone()),
        origin_kind: OriginKind::Native,
        source_assets: vec![],
        sources: vec![],
        rights: Rights {
            license_expression: None,
            attribution: vec![],
            restrictions: vec![],
            evidence: vec![],
        },
        evidence: vec![],
        extensions: None,
    };
    let mut revision = AssetRevision {
        schema_version: 1,
        asset_id,
        kind,
        payload_schema_version: 1,
        payload_ref: AssetDigest::blob(&payload),
        parents: vec![],
        dependencies,
        provenance_ref: provenance.fingerprint()?,
        extensions: None,
    };
    if kind == AssetKind::Footprint {
        crate::pool::courtyard::legacy::mark_revision(&raw, &mut revision.extensions);
    }
    AssetRevision::set_ordinal(
        &mut revision.extensions,
        super::super::revision_sequence::next(conn, asset_id, request)?,
    );
    let reference = revision.reference()?;
    append_content(
        snapshot,
        vec![
            LibraryContent::Blob {
                fingerprint: revision.payload_ref.as_str().into(),
                bytes: payload,
            },
            LibraryContent::Record {
                record_type: LibraryRecordType::Provenance,
                fingerprint: revision.provenance_ref.as_str().into(),
                bytes: encode_metadata(&provenance)?,
            },
            LibraryContent::Record {
                record_type: LibraryRecordType::AssetRevision,
                fingerprint: reference.revision_id.as_str().into(),
                bytes: encode_metadata(&revision)?,
            },
        ],
    )?;
    refresh(snapshot, &reference, limits)?;
    Ok(reference)
}

pub(super) fn append_content(
    snapshot: &mut LibraryReleaseSnapshot,
    content: Vec<LibraryContent>,
) -> Result<(), EngineError> {
    use crate::library_assets::manifest::{ObjectEntry, ObjectKind};
    for content in content {
        match content {
            LibraryContent::Blob { fingerprint, bytes } => {
                snapshot
                    .blobs
                    .insert(AssetDigest::parse(fingerprint)?, bytes);
            }
            LibraryContent::Record {
                fingerprint,
                record_type,
                bytes,
            } => {
                let kind = match record_type {
                    LibraryRecordType::AssetRevision => ObjectKind::AssetRevision,
                    LibraryRecordType::Provenance => ObjectKind::Provenance,
                    _ => return Err(refusal("unexpected definition-plan record")),
                };
                let digest = AssetDigest::parse(fingerprint)?;
                if !snapshot
                    .manifest
                    .objects
                    .iter()
                    .any(|entry| entry.digest == digest)
                {
                    snapshot.manifest.objects.push(ObjectEntry {
                        digest: digest.clone(),
                        kind,
                    });
                }
                snapshot.objects.insert(digest, bytes);
            }
        }
    }
    snapshot
        .manifest
        .objects
        .sort_by(|a, b| a.digest.cmp(&b.digest));
    Ok(())
}

pub(super) fn refresh(
    snapshot: &mut LibraryReleaseSnapshot,
    reference: &AssetRevisionRef,
    limits: LibraryAssetLimits,
) -> Result<(), EngineError> {
    let revision_bytes = snapshot
        .objects
        .get(&reference.revision_id)
        .ok_or_else(|| refusal("definition revision bytes missing"))?;
    let revision: AssetRevision =
        crate::library_assets::decode_metadata(revision_bytes, limits.metadata_bytes)?;
    let provenance = snapshot
        .objects
        .get(&revision.provenance_ref)
        .ok_or_else(|| refusal("definition provenance bytes missing"))?;
    let payload = snapshot
        .blobs
        .get(&revision.payload_ref)
        .ok_or_else(|| refusal("definition payload bytes missing"))?;
    let asset = VerifiedAsset::read(
        reference,
        revision_bytes,
        provenance,
        payload,
        limits.metadata_bytes.max(limits.blob_bytes),
        crate::substrate::library_asset_resolver::counter_policy(
            revision.kind,
            revision.payload_schema_version,
        )?,
    )?;
    crate::substrate::library_asset_resolver::release::validate_models(&asset)?;
    snapshot
        .assets
        .retain(|r, _| r.asset_id != reference.asset_id);
    snapshot.assets.insert(reference.clone(), asset);
    Ok(())
}
