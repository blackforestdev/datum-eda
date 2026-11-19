//! Read-only bridge from preserved schema1 history into the current cursor.
use super::write::Heads;
use super::*;
use crate::library_assets::{
    decode_metadata,
    manifest::{LibraryDiscovery, LibraryReleaseManifest},
};

pub(super) fn heads(
    conn: &Connection,
    id: Uuid,
    limits: LibraryAssetLimits,
) -> Result<(Heads, Heads), EngineError> {
    let (before, after): (String, String) = conn.query_row(
        "SELECT before_catalog,after_catalog FROM library_transactions WHERE transaction_uuid=?1",
        [id.to_string()],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    Ok((
        resolve(conn, &before, limits)?,
        resolve(conn, &after, limits)?,
    ))
}

fn resolve(
    conn: &Connection,
    text: &str,
    limits: LibraryAssetLimits,
) -> Result<Heads, EngineError> {
    let discovery: LibraryDiscovery = decode_metadata(text.as_bytes(), limits.metadata_bytes)?;
    let bytes = super::super::reader::read(
        conn,
        "records",
        discovery.manifest_ref.as_str(),
        limits.metadata_bytes,
        &mut 0,
        limits.total_bytes,
    )?;
    let manifest: LibraryReleaseManifest = decode_metadata(&bytes, limits.metadata_bytes)?;
    discovery.verify_manifest(&manifest)?;
    if manifest.roots.is_empty() {
        return Ok(Heads::default());
    }
    let snapshot = super::super::closure::resolve(conn, &manifest.roots, limits)?;
    Ok(Heads {
        heads: snapshot.assets.into_keys().collect(),
        roots: manifest.roots,
    })
}
