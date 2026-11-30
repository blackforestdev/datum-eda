//! Coherent bounded immutable reads through the existing portable verifier.
use super::*;
use crate::{
    library_assets::{decode_metadata, manifest::LibraryDiscovery},
    substrate::library_asset_resolver::{
        LibraryAssetLimits,
        release::{self, LibraryReleaseSnapshot},
    },
};
use rusqlite::OptionalExtension;

pub(crate) fn snapshot(
    conn: &Connection,
    limits: LibraryAssetLimits,
) -> Result<(LibraryDiscovery, LibraryReleaseSnapshot), EngineError> {
    let text: String = conn.query_row(
        "SELECT catalog FROM store_metadata WHERE singleton=1",
        [],
        |r| r.get(0),
    )?;
    if text.len() > limits.metadata_bytes {
        return Err(refusal("library catalog exceeds host policy"));
    }
    let catalog: LibraryDiscovery = decode_metadata(text.as_bytes(), limits.metadata_bytes)?;
    let mut used = text.len();
    let release = release::load_with(&catalog, &[], limits, &mut used, |path, limit, used| {
        let (table, key) = if let Some(v) = path
            .strip_prefix("objects/sha256/")
            .and_then(|v| v.strip_suffix(".json"))
        {
            ("records", AssetDigest::parse(format!("sha256:{v}"))?)
        } else if let Some(v) = path.strip_prefix("blobs/sha256/") {
            ("content", AssetDigest::parse(format!("sha256:{v}"))?)
        } else {
            return Err(refusal("invalid library content locator"));
        };
        read(conn, table, key.as_str(), limit, used, limits.total_bytes)
    })?;
    Ok((catalog, release))
}

pub(super) fn read(
    conn: &Connection,
    table: &str,
    key: &str,
    limit: usize,
    used: &mut usize,
    total: usize,
) -> Result<Vec<u8>, EngineError> {
    let sql = if table == "records" {
        "SELECT c.byte_length FROM records r JOIN content c ON c.digest=r.raw_content_digest WHERE r.digest=?1"
    } else {
        "SELECT byte_length FROM content WHERE digest=?1"
    };
    let len: u64 = conn.query_row(sql, [key], |r| r.get(0))?;
    let len = usize::try_from(len).map_err(|_| refusal("library content length overflow"))?;
    let next = used
        .checked_add(len)
        .ok_or_else(|| refusal("library read size overflow"))?;
    if len > limit || next > total {
        return Err(refusal("library read exceeds host resource policy"));
    }
    // main.content is the physical representation even on a packed installation.
    // Check its BLOB header before materializing bytes from the logical view.
    let sql = if table == "records" {
        "SELECT c.bytes FROM records r JOIN content c ON c.digest=r.raw_content_digest JOIN main.content raw ON raw.digest=c.digest WHERE r.digest=?1 AND length(raw.bytes)<=?2"
    } else {
        "SELECT c.bytes FROM content c JOIN main.content raw ON raw.digest=c.digest WHERE c.digest=?1 AND length(raw.bytes)<=?2"
    };
    let bytes: Vec<u8> = conn
        .query_row(sql, rusqlite::params![key, len as i64], |r| r.get(0))
        .optional()?
        .ok_or_else(|| refusal("SQL content length metadata is corrupt"))?;
    if bytes.len() != len {
        return Err(refusal("library content length changed"));
    }
    *used = next;
    Ok(bytes)
}

#[cfg(test)]
thread_local! {
    pub(crate) static SELECTION_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub(crate) fn selected(
    path: &Path,
    id: Uuid,
    expected: u64,
    roots: &[AssetRevisionRef],
) -> Result<(LibraryDiscovery, LibraryReleaseSnapshot), EngineError> {
    #[cfg(test)]
    SELECTION_READS.with(|count| count.set(count.get() + 1));
    let mut conn = open(path, id, false)?;
    let tx = conn.transaction()?;
    if generation(&tx)? != expected {
        return Err(refusal(
            "library generation changed; prepare a new selection",
        ));
    }
    let limits = crate::substrate::library_asset_resolver::server_policy()?;
    let release = super::closure::resolve(&tx, roots, limits)?;
    let catalog = LibraryDiscovery {
        schema_version: 1,
        collection_id: release.manifest.collection_id,
        profile: crate::library_assets::PROFILE.into(),
        manifest_ref: release.manifest.fingerprint()?,
    };
    tx.commit()?;
    Ok((catalog, release))
}
