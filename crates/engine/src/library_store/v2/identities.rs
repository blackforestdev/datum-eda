//! Revision-qualified owned identities. Head selection determines occupancy;
//! historical pins and pads never reserve a deleted current feature forever.
use super::*;
use crate::library_assets::{AssetKind, VerifiedAsset};
use rusqlite::params;

pub(crate) fn owned(
    conn: &Connection,
    owner: &AssetRevisionRef,
    member: Uuid,
) -> Result<bool, EngineError> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM owned_features f JOIN revisions r \
         ON r.revision_digest=f.owner_revision WHERE r.asset_uuid=?1 \
         AND f.owner_revision=?2 AND f.feature_uuid=?3)",
        params![
            owner.asset_id.to_string(),
            owner.revision_id.as_str(),
            member.to_string()
        ],
        |row| row.get(0),
    )?)
}

pub(crate) fn occupied(conn: &Connection, id: Uuid) -> Result<bool, EngineError> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM assets WHERE asset_uuid=?1) OR EXISTS(\
         SELECT 1 FROM owned_features f JOIN workspace_heads h \
         ON h.revision_digest=f.owner_revision WHERE f.feature_uuid=?1)",
        [id.to_string()],
        |row| row.get(0),
    )?)
}

pub(crate) fn retain(
    conn: &Connection,
    reference: &AssetRevisionRef,
    asset: &VerifiedAsset,
) -> Result<(), EngineError> {
    // Only schema-owned definitions count. Reference UUIDs, map assignments
    // and unknown extension dictionaries are never mistaken for ownership.
    let fields: &[&str] = match asset.revision().kind {
        AssetKind::Unit => &["pins"],
        AssetKind::Entity => &["gates"],
        AssetKind::Package => &["terminals", "pads"],
        AssetKind::Footprint => &["pads"],
        _ => &[],
    };
    for field in fields {
        let Some(members) = asset.payload().value().get(field) else {
            continue;
        };
        let members = members
            .as_object()
            .ok_or_else(|| refusal("owned feature membership is not an object"))?;
        for key in members.keys() {
            let id: Uuid = key
                .parse()
                .map_err(|_| refusal("owned feature identity is not a UUID"))?;
            conn.execute(
                "INSERT OR IGNORE INTO owned_features VALUES(?1,?2,?3)",
                params![reference.revision_id.as_str(), id.to_string(), field],
            )?;
        }
    }
    Ok(())
}
