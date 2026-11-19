//! Lossless baseline sealing for already native or existing-converter outputs.
//! This adapter never repairs geometry, guesses mappings, or assigns approval.
use crate::{
    error::EngineError,
    library_assets::{
        Actor, AssetDigest, AssetKind, AssetProvenance, AssetRevision, AssetRevisionRef,
        Dependency, Evidence, OriginKind, Rights, VerifiedAsset, encode_metadata,
        payload_reference_slots, verify_native_snapshot,
    },
    substrate::{
        library_asset_operations::{LibraryContent, LibraryRecordType, refusal},
        library_asset_resolver::{LibraryAssetLimits, counter_policy},
    },
};
use serde_json::Value;
use uuid::Uuid;

pub(super) struct NativeInput {
    pub kind: AssetKind,
    /// Exact source-domain JSON, before library-local counter projection.
    pub payload: Vec<u8>,
    /// Exact original native envelope or existing foreign-converter input.
    pub source: std::sync::Arc<[u8]>,
    pub locator: String,
    pub schema_version: u32,
}

pub(super) struct Sealed {
    pub reference: AssetRevisionRef,
    pub content: Vec<LibraryContent>,
    pub asset: VerifiedAsset,
}

/// `resolve` selects an exact already-staged or current revision of each schema-
/// owned dependency. Missing targets remain a resumable dependency wait, not a
/// guessed UUID or new identity. Callers validate the complete closure at cutover.
pub(super) fn seal(
    input: NativeInput,
    actor: &str,
    purpose: &str,
    changed_at: Option<&str>,
    limits: LibraryAssetLimits,
    mut resolve: impl FnMut(Uuid, AssetKind) -> Result<AssetRevisionRef, EngineError>,
) -> Result<Sealed, EngineError> {
    if actor.trim().is_empty() || purpose.trim().is_empty() {
        return Err(refusal("migration needs recorded actor and purpose"));
    }
    if input.payload.len() > limits.blob_bytes || input.source.len() > limits.blob_bytes {
        return Err(refusal(
            "native migration record exceeds configured per-blob admission",
        ));
    }
    let mut value: Value = serde_json::from_slice(&input.payload)?;
    verify_native_snapshot(&input.payload, &value)?;
    let object = value
        .as_object_mut()
        .ok_or_else(|| refusal("native library payload is not an object"))?;
    match object.get("schema_version") {
        None => {
            object.insert("schema_version".into(), input.schema_version.into());
        }
        Some(v) if v.as_u64() == Some(input.schema_version as u64) => {}
        _ => {
            return Err(refusal(
                "native payload schema disagrees with its declared source adapter",
            ));
        }
    }
    let policy = counter_policy(input.kind, input.schema_version)?;
    if policy.object_revision {
        object.remove("object_revision");
    }
    if policy.model_revision {
        object.remove("model_revision");
    }
    let id: Uuid = serde_json::from_value(value["uuid"].clone())?;
    let mut dependencies = Vec::new();
    for slot in payload_reference_slots(input.kind, &value)? {
        let target = resolve(slot.target_id, slot.kind)?;
        if target.asset_id != slot.target_id {
            return Err(refusal(
                "migration dependency resolver changed portable identity",
            ));
        }
        dependencies.push(Dependency {
            role: slot
                .path
                .last()
                .ok_or_else(|| refusal("empty native dependency slot"))?
                .clone(),
            payload_path: slot.path,
            target,
        });
    }
    dependencies.sort_by(|a, b| (&a.payload_path, &a.role).cmp(&(&b.payload_path, &b.role)));
    let payload = format!(
        "{}\n",
        crate::ir::serialization::to_json_deterministic(&value)?
    )
    .into_bytes();
    // Reformatting is a disclosed baseline representation. Every field/value
    // including unknown extensions must survive the exact-value comparison.
    verify_native_snapshot(&payload, &value)?;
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
        changed_at: changed_at.map(str::to_owned),
        change_summary: Some(purpose.into()),
        origin_kind: OriginKind::Migration,
        source_assets: vec![],
        sources: vec![Evidence {
            title: "Exact migration source".into(),
            issuer: None,
            document_revision: None,
            locator: Some(input.locator),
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
    let revision = AssetRevision {
        schema_version: 1,
        asset_id: id,
        kind: input.kind,
        payload_schema_version: input.schema_version,
        payload_ref: AssetDigest::blob(&payload),
        parents: vec![],
        dependencies,
        provenance_ref: provenance.fingerprint()?,
        extensions: None,
    };
    let reference = revision.reference()?;
    let revision_bytes = encode_metadata(&revision)?;
    let provenance_bytes = encode_metadata(&provenance)?;
    let asset = VerifiedAsset::read(
        &reference,
        &revision_bytes,
        &provenance_bytes,
        &payload,
        limits.metadata_bytes.max(limits.blob_bytes),
        policy,
    )?;
    crate::substrate::library_asset_resolver::release::validate_models(&asset)?;
    Ok(Sealed {
        reference: reference.clone(),
        asset,
        content: vec![
            LibraryContent::Blob {
                fingerprint: source_digest.as_str().into(),
                bytes: input.source.to_vec(),
            },
            LibraryContent::Blob {
                fingerprint: revision.payload_ref.as_str().into(),
                bytes: payload,
            },
            LibraryContent::Record {
                record_type: LibraryRecordType::Provenance,
                fingerprint: revision.provenance_ref.as_str().into(),
                bytes: provenance_bytes,
            },
            LibraryContent::Record {
                record_type: LibraryRecordType::AssetRevision,
                fingerprint: reference.revision_id.as_str().into(),
                bytes: revision_bytes,
            },
        ],
    })
}
