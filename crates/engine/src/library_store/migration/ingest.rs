//! One source group per durable checkpoint. Conversion never selects SQL heads.
use super::{input, inventory::Item};
use crate::{
    error::EngineError,
    library_assets::AssetDigest,
    substrate::{library_asset_operations::refusal, library_asset_resolver::LibraryAssetLimits},
};
use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

pub(super) fn next(conn: &mut Connection, limits: LibraryAssetLimits) -> Result<bool, EngineError> {
    let pending: Option<(i64,u64,String)> = conn.query_row(
        "SELECT source_index,ordinal,entry FROM migration_inventory WHERE status='pending' ORDER BY source_index,ordinal LIMIT 1",
        [], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?)),
    ).optional()?;
    let Some((source_index, ordinal, encoded)) = pending else {
        return Ok(false);
    };
    let entry: Item = serde_json::from_str(&encoded)?;
    if entry.source_bytes > limits.blob_bytes as u64 {
        return Err(refusal(
            "migration source exceeds configured per-blob admission",
        ));
    }
    let group = match input::read_group(&entry) {
        Ok(group) => group,
        Err(EngineError::Import(reason)) if entry.source_kind == "installed_footprints" => {
            // Only actual converter refusals become unavailable inventory.
            // Filesystem failures and stale source fingerprints abort/resume.
            let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            let raw = std::fs::read(&entry.locator)?;
            if raw.len() as u64 != entry.source_bytes
                || AssetDigest::blob(&raw).as_str() != entry.source_fingerprint
            {
                return Err(refusal("refused source changed from its frozen inventory"));
            }
            crate::library_store::writer::retain_content(
                &tx,
                &entry.source_fingerprint,
                "application/octet-stream",
                &raw,
            )?;
            tx.execute("UPDATE migration_inventory SET status='refused',refusal=?1 WHERE source_index=?2 AND ordinal=?3 AND status='pending'",
                params![reason,source_index,ordinal])?;
            tx.commit()?;
            return Ok(true);
        }
        Err(error) => return Err(error),
    };
    if group.inputs.len() > limits.files {
        return Err(refusal(format!(
            "migration source group exceeds configured admission: {} needs {} assets, host limit {}; checkpoint retained. Measure the selected libraries with pool migration-preflight, then resume with a sufficient host policy",
            entry.locator.display(),
            group.inputs.len(),
            limits.files
        )));
    }
    let mut charged = 0usize;
    let mut sources = Vec::<(std::sync::Arc<[u8]>, AssetDigest)>::new();
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    for input in group.inputs {
        charged = charged
            .checked_add(input.payload.len())
            .ok_or_else(|| refusal("migration source group byte overflow"))?;
        if input.payload.len() > limits.blob_bytes
            || input.source.len() > limits.blob_bytes
            || charged > limits.total_bytes
        {
            return Err(refusal(
                "migration source group exceeds configured byte admission",
            ));
        }
        let value: serde_json::Value = serde_json::from_slice(&input.payload)?;
        crate::library_assets::verify_native_snapshot(&input.payload, &value)?;
        let id: Uuid = serde_json::from_value(value["uuid"].clone())?;
        let digest = AssetDigest::blob(&input.payload);
        let source_digest = if let Some((_, digest)) = sources
            .iter()
            .find(|(source, _)| std::sync::Arc::ptr_eq(source, &input.source))
        {
            digest.clone()
        } else {
            charged = charged
                .checked_add(input.source.len())
                .ok_or_else(|| refusal("migration source byte overflow"))?;
            if charged > limits.total_bytes {
                return Err(refusal(
                    "migration source group exceeds configured byte admission",
                ));
            }
            let digest = AssetDigest::blob(&input.source);
            crate::library_store::writer::retain_content(
                &tx,
                digest.as_str(),
                "application/octet-stream",
                &input.source,
            )?;
            sources.push((input.source.clone(), digest.clone()));
            digest
        };
        let kind = serde_json::to_value(input.kind)?
            .as_str()
            .ok_or_else(|| refusal("migration asset kind is invalid"))?
            .to_owned();
        let locked = super::history_job::locked_input(
            &tx,
            source_index,
            &entry.locator,
            id,
            input.kind,
            &value,
            limits,
        )?;
        let retained = match locked {
            Some(reference) => Some(reference),
            None => super::history_job::matching_head(&tx, id, input.kind, &value, limits)?,
        };
        if let Some(reference) = retained {
            crate::library_store::writer::retain_content(
                &tx,
                digest.as_str(),
                "application/json",
                &input.payload,
            )?;
            tx.execute(
                "INSERT OR IGNORE INTO migration_members VALUES(?1,?2,?3,?4)",
                params![
                    source_index,
                    ordinal,
                    id.to_string(),
                    reference.revision_id.as_str()
                ],
            )?;
            if entry.source_kind != "managed_project" {
                tx.execute(
                    "INSERT OR IGNORE INTO migration_roots VALUES(?1)",
                    [id.to_string()],
                )?;
            }
            continue;
        }
        let prior: Option<(String, String)> = tx
            .query_row(
                "SELECT kind,payload_digest FROM migration_payloads WHERE asset_uuid=?1",
                [id.to_string()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        if let Some((prior_kind, prior_digest)) = prior {
            if prior_kind != kind || prior_digest != digest.as_str() {
                return Err(refusal(format!(
                    "current migration sources conflict for asset {id}; choose an explicit source disposition"
                )));
            }
        }
        crate::library_store::writer::retain_content(
            &tx,
            digest.as_str(),
            "application/json",
            &input.payload,
        )?;
        tx.execute(
            "INSERT OR IGNORE INTO migration_payloads VALUES(?1,?2,?3,?4,?5,?6,NULL)",
            params![
                id.to_string(),
                kind,
                digest.as_str(),
                source_digest.as_str(),
                input.locator,
                input.schema_version
            ],
        )?;
        for slot in crate::library_assets::payload_reference_slots(input.kind, &value)? {
            let target_kind = serde_json::to_value(slot.kind)?
                .as_str()
                .ok_or_else(|| refusal("migration dependency kind is invalid"))?
                .to_owned();
            tx.execute(
                "INSERT OR IGNORE INTO migration_edges VALUES(?1,?2,?3)",
                params![id.to_string(), slot.target_id.to_string(), target_kind],
            )?;
        }
        tx.execute(
            "INSERT OR IGNORE INTO migration_members VALUES(?1,?2,?3,NULL)",
            params![source_index, ordinal, id.to_string()],
        )?;
        tx.execute(
            "INSERT OR IGNORE INTO migration_roots VALUES(?1)",
            [id.to_string()],
        )?;
    }
    for warning in group
        .warnings
        .iter()
        .collect::<std::collections::BTreeSet<_>>()
    {
        tx.execute("INSERT INTO migration_warning_counts VALUES(?1,1) ON CONFLICT(warning) DO UPDATE SET source_count=source_count+1",[warning])?;
    }
    let changed=tx.execute("UPDATE migration_inventory SET status='staged',warnings=?1 WHERE source_index=?2 AND ordinal=?3 AND status='pending'",
        params![serde_json::to_string(&group.warnings)?,source_index,ordinal])?;
    if changed != 1 {
        return Err(refusal(
            "migration checkpoint changed during conversion; retry the job",
        ));
    }
    tx.commit()?;
    Ok(true)
}
