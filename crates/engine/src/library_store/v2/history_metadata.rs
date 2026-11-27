//! Human revision history comes from verified immutable metadata, never geometry.
use super::*;
use crate::library_assets::{AssetProvenance, AssetRevision, decode_metadata};

pub(in crate::library_store) fn entry(
    conn: &Connection,
    id: Uuid,
    revision: &str,
    payload: &str,
    provenance: &str,
    limits: LibraryAssetLimits,
    used: &mut usize,
) -> Result<Value, EngineError> {
    let reference = AssetRevisionRef {
        asset_id: id,
        revision_id: AssetDigest::parse(revision.to_owned())?,
    };
    let raw = super::super::reader::read(
        conn,
        "records",
        revision,
        limits.metadata_bytes,
        used,
        limits.total_bytes,
    )?;
    let record: AssetRevision = decode_metadata(&raw, limits.metadata_bytes)?;
    if record.reference()? != reference
        || record.payload_ref.as_str() != payload
        || record.provenance_ref.as_str() != provenance
    {
        return Err(refusal(
            "SQL history projection differs from its immutable revision",
        ));
    }
    let raw = super::super::reader::read(
        conn,
        "records",
        provenance,
        limits.metadata_bytes,
        used,
        limits.total_bytes,
    )?;
    let metadata: AssetProvenance = decode_metadata(&raw, limits.metadata_bytes)?;
    if metadata.fingerprint()?.as_str() != provenance {
        return Err(refusal("SQL history provenance fingerprint differs"));
    }
    let actor = metadata
        .change_actor
        .as_ref()
        .and_then(|actor| actor.display_name.as_ref().or(actor.recorded_id.as_ref()));
    Ok(
        json!({"asset_id":id,"revision_id":revision,"payload_ref":payload,"provenance_ref":provenance,
        "purpose":metadata.change_summary,"changed_at":metadata.changed_at,"actor":actor,
        "revision_note":record.extensions.as_ref().and_then(|fields| fields.get(AssetRevision::NOTE_KEY)),
        "parents":record.parents,"origin_kind":metadata.origin_kind}),
    )
}
