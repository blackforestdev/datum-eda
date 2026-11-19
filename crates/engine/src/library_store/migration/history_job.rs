//! Private-job cursors for exact managed history. Catalog heads and project
//! adoption remain distinct; archival retention never writes the source project.
use super::history::{self, HistoryFile, HistorySelection, NormalizationPhase};
use crate::{
    error::EngineError,
    library_assets::{AssetKind, AssetRevisionRef, encode_metadata},
    substrate::{library_asset_operations::refusal, library_asset_resolver::LibraryAssetLimits},
};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub(super) fn install_tables(conn: &Connection) -> Result<(), EngineError> {
    conn.execute_batch(r#"
CREATE TABLE IF NOT EXISTS migration_history_sources(source_index INTEGER PRIMARY KEY,
 project TEXT NOT NULL,selection TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS migration_history_files(source_index INTEGER NOT NULL,
 ordinal INTEGER NOT NULL,descriptor TEXT NOT NULL,status TEXT NOT NULL,
 PRIMARY KEY(source_index,ordinal));
CREATE INDEX IF NOT EXISTS migration_history_cursor ON migration_history_files(status,source_index,ordinal);
CREATE TABLE IF NOT EXISTS migration_roots(asset_uuid TEXT PRIMARY KEY);
"#)?;
    Ok(())
}

pub(super) fn freeze(
    conn: &Connection,
    index: i64,
    project: &Path,
    limits: LibraryAssetLimits,
    witness: &mut Sha256,
) -> Result<(), EngineError> {
    let mut ordinal = 0u64;
    let selection = history::enumerate(project, limits, |file| {
        let encoded = encode_metadata(&file)?;
        witness.update(&encoded);
        conn.execute(
            "INSERT INTO migration_history_files VALUES(?1,?2,?3,'pending')",
            params![
                index,
                ordinal,
                std::str::from_utf8(&encoded)
                    .map_err(|_| refusal("history descriptor is not UTF-8"))?
            ],
        )?;
        ordinal = ordinal
            .checked_add(1)
            .ok_or_else(|| refusal("history inventory overflow"))?;
        Ok(())
    })?;
    if let Some(selection) = selection {
        let encoded = encode_metadata(&selection)?;
        witness.update(&encoded);
        conn.execute(
            "INSERT INTO migration_history_sources VALUES(?1,?2,?3)",
            params![
                index,
                project
                    .to_str()
                    .ok_or_else(|| refusal("history project path is not UTF-8"))?,
                std::str::from_utf8(&encoded)
                    .map_err(|_| refusal("history selection is not UTF-8"))?
            ],
        )?;
    }
    Ok(())
}

pub(super) fn witness(
    project: &Path,
    limits: LibraryAssetLimits,
    witness: &mut Sha256,
) -> Result<(), EngineError> {
    let selection = history::enumerate(project, limits, |file| {
        witness.update(encode_metadata(&file)?);
        Ok(())
    })?;
    if let Some(selection) = selection {
        witness.update(encode_metadata(&selection)?);
    }
    Ok(())
}

pub(super) fn next(
    conn: &mut Connection,
    status: &str,
    limits: LibraryAssetLimits,
) -> Result<bool, EngineError> {
    let row: Option<(i64, u64, String, String)> = conn
        .query_row(
            "SELECT f.source_index,f.ordinal,f.descriptor,s.project FROM migration_history_files f \
         JOIN migration_history_sources s USING(source_index) WHERE f.status=?1 \
         ORDER BY f.source_index,f.ordinal LIMIT 1",
            [status],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?;
    let Some((index, ordinal, encoded, project)) = row else {
        return Ok(false);
    };
    let file: HistoryFile = serde_json::from_str(&encoded)?;
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let target = match status {
        "pending" => {
            history::retain(&tx, Path::new(&project), &file, limits)?;
            "retained"
        }
        "retained" => {
            history::normalize(&tx, &file, NormalizationPhase::Headers, limits)?;
            "headers"
        }
        "headers" => {
            history::normalize(&tx, &file, NormalizationPhase::Relations, limits)?;
            "done"
        }
        _ => return Err(refusal("unsupported history checkpoint phase")),
    };
    if tx.execute("UPDATE migration_history_files SET status=?1 WHERE source_index=?2 AND ordinal=?3 AND status=?4",
        params![target,index,ordinal,status])?!=1{return Err(refusal("history checkpoint changed; retry the same job"));}
    tx.commit()?;
    Ok(true)
}

pub(super) fn select_catalog_heads(
    conn: &Connection,
    limits: LibraryAssetLimits,
) -> Result<(), EngineError> {
    let mut statement = conn
        .prepare("SELECT project,selection FROM migration_history_sources ORDER BY source_index")?;
    let rows = statement.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    for row in rows {
        let (project, encoded) = row?;
        let selection: HistorySelection = serde_json::from_str(&encoded)?;
        history::verify_active(Path::new(&project), &selection, conn, limits)?;
        seed_catalog(conn, &project, &selection, limits)?;
        for root in &selection.catalog_roots {
            let snapshot = super::super::closure::resolve_with_owner(
                conn,
                std::slice::from_ref(root),
                limits,
                |id| selected_ref(conn, id),
            )?;
            for (reference, asset) in &snapshot.assets {
                let prior: Option<String> = conn
                    .query_row(
                        "SELECT revision_digest FROM migration_payloads WHERE asset_uuid=?1",
                        [reference.asset_id.to_string()],
                        |r| r.get(0),
                    )
                    .optional()?;
                if prior
                    .as_ref()
                    .is_some_and(|prior| prior != reference.revision_id.as_str())
                {
                    return Err(refusal(format!(
                        "configured catalogs select conflicting revisions for {}; preserve both sources and choose an explicit disposition",
                        reference.asset_id
                    )));
                }
                let revision = asset.revision();
                conn.execute(
                    "INSERT OR IGNORE INTO migration_payloads VALUES(?1,?2,?3,?4,?5,?6,?7)",
                    params![
                        reference.asset_id.to_string(),
                        serde_json::to_value(revision.kind)?
                            .as_str()
                            .ok_or_else(|| refusal("invalid retained asset kind"))?,
                        revision.payload_ref.as_str(),
                        selection.catalog_fingerprint.as_str(),
                        format!(
                            "{project}/library/objects/sha256/{}.json",
                            reference.revision_id.hex()
                        ),
                        revision.payload_schema_version,
                        reference.revision_id.as_str()
                    ],
                )?;
            }
            conn.execute(
                "INSERT OR IGNORE INTO migration_roots VALUES(?1)",
                [root.asset_id.to_string()],
            )?;
        }
    }
    Ok(())
}

fn selected_ref(conn: &Connection, id: Uuid) -> Result<Option<AssetRevisionRef>, EngineError> {
    let digest:Option<String>=conn.query_row("SELECT revision_digest FROM migration_payloads WHERE asset_uuid=?1 AND revision_digest IS NOT NULL",
        [id.to_string()],|r|r.get(0)).optional()?;
    digest
        .map(|digest| {
            Ok(AssetRevisionRef {
                asset_id: id,
                revision_id: crate::library_assets::AssetDigest::parse(digest)?,
            })
        })
        .transpose()
}

fn seed_catalog(
    conn: &Connection,
    project: &str,
    selection: &HistorySelection,
    limits: LibraryAssetLimits,
) -> Result<(), EngineError> {
    let mut pending = selection.catalog_roots.clone();
    let mut seen = std::collections::BTreeSet::new();
    while let Some(reference) = pending.pop() {
        if !seen.insert(reference.clone()) {
            continue;
        }
        let raw = super::super::reader::read(
            conn,
            "records",
            reference.revision_id.as_str(),
            limits.metadata_bytes,
            &mut 0,
            limits.total_bytes,
        )?;
        let revision: crate::library_assets::AssetRevision =
            crate::library_assets::decode_metadata(&raw, limits.metadata_bytes)?;
        if revision.reference()? != reference {
            return Err(refusal(
                "catalog selected revision differs from immutable metadata",
            ));
        }
        if selected_ref(conn, reference.asset_id)?.is_some_and(|prior| prior != reference) {
            return Err(refusal(format!(
                "configured catalogs select conflicting revisions for {}; preserve both sources and choose an explicit disposition",
                reference.asset_id
            )));
        }
        conn.execute(
            "INSERT OR IGNORE INTO migration_payloads VALUES(?1,?2,?3,?4,?5,?6,?7)",
            params![
                reference.asset_id.to_string(),
                serde_json::to_value(revision.kind)?
                    .as_str()
                    .ok_or_else(|| refusal("invalid retained asset kind"))?,
                revision.payload_ref.as_str(),
                selection.catalog_fingerprint.as_str(),
                format!(
                    "{project}/library/objects/sha256/{}.json",
                    reference.revision_id.hex()
                ),
                revision.payload_schema_version,
                reference.revision_id.as_str()
            ],
        )?;
        pending.extend(
            revision
                .dependencies
                .into_iter()
                .map(|dependency| dependency.target),
        );
    }
    Ok(())
}

/// A captured project file represents its lock's exact revision, even while a
/// newer catalog candidate becomes the workspace head. It is retained rather
/// than resealed or silently promoted/adopted during storage migration.
pub(super) fn locked_input(
    conn: &Connection,
    index: i64,
    path: &Path,
    id: Uuid,
    kind: AssetKind,
    raw: &Value,
    limits: LibraryAssetLimits,
) -> Result<Option<AssetRevisionRef>, EngineError> {
    let source: Option<(String, String)> = conn
        .query_row(
            "SELECT project,selection FROM migration_history_sources WHERE source_index=?1",
            [index],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    let Some((project, selection)) = source else {
        return Ok(None);
    };
    let selection: HistorySelection = serde_json::from_str(&selection)?;
    let Some(locked) = selection
        .lock
        .assets
        .iter()
        .find(|asset| asset.asset.asset_id == id)
    else {
        return Ok(None);
    };
    if PathBuf::from(&project).join(&locked.source_path) != path {
        return Err(refusal(
            "managed input duplicates a locked identity at a different source path",
        ));
    }
    let acquired = super::super::closure::exact(conn, &locked.asset, limits, &mut 0)?.asset;
    if acquired.revision().kind != kind {
        return Err(refusal(
            "managed native kind differs from its retained lock",
        ));
    }
    let mut materialization = raw.clone();
    materialization
        .as_object_mut()
        .ok_or_else(|| refusal("managed native input is not an object"))?
        .entry("schema_version")
        .or_insert(serde_json::json!(1));
    acquired.payload().verify_materialization(
        &materialization,
        crate::substrate::library_asset_resolver::counter_policy(
            kind,
            acquired.revision().payload_schema_version,
        )?,
    )?;
    Ok(Some(locked.asset.clone()))
}

pub(super) fn matching_head(
    conn: &Connection,
    id: Uuid,
    kind: AssetKind,
    raw: &Value,
    limits: LibraryAssetLimits,
) -> Result<Option<AssetRevisionRef>, EngineError> {
    let digest:Option<String>=conn.query_row("SELECT revision_digest FROM migration_payloads WHERE asset_uuid=?1 AND revision_digest IS NOT NULL",
        [id.to_string()],|r|r.get(0)).optional()?;
    let Some(digest) = digest else {
        return Ok(None);
    };
    let reference = AssetRevisionRef {
        asset_id: id,
        revision_id: crate::library_assets::AssetDigest::parse(digest)?,
    };
    let exact = super::super::closure::exact(conn, &reference, limits, &mut 0)?.asset;
    if exact.revision().kind != kind {
        return Ok(None);
    }
    let mut materialization = raw.clone();
    materialization
        .as_object_mut()
        .ok_or_else(|| refusal("native migration input is not an object"))?
        .entry("schema_version")
        .or_insert(serde_json::json!(1));
    if exact
        .payload()
        .verify_materialization(
            &materialization,
            crate::substrate::library_asset_resolver::counter_policy(
                kind,
                exact.revision().payload_schema_version,
            )?,
        )
        .is_err()
    {
        return Ok(None);
    }
    Ok(Some(reference))
}
