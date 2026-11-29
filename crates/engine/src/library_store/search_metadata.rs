//! Repair disposable discovery metadata without changing engineering or history.
use super::*;
use crate::import::kicad_library::bundle_format::BundleEntryOutcome;
use rusqlite::{OptionalExtension, params};
use std::{collections::BTreeMap, sync::OnceLock};
type Descriptions = BTreeMap<(String, String, String), (String, String)>;

fn descriptions() -> Result<&'static Descriptions, EngineError> {
    static INDEX: OnceLock<Result<Descriptions, String>> = OnceLock::new();
    INDEX
        .get_or_init(|| {
            let catalog = crate::import::library_bundle::catalog().map_err(|e| e.to_string())?;
            let mut result = BTreeMap::new();
            for library in &catalog.libraries {
                for entry in &library.symbols {
                    let BundleEntryOutcome::Converted {
                        symbol_id,
                        payload_hash,
                        ..
                    } = &entry.outcome
                    else {
                        continue;
                    };
                    if let Some(description) = entry
                        .description
                        .as_deref()
                        .filter(|s| !s.trim().is_empty())
                    {
                        result.insert(
                            (
                                format!("{}#{}", library.source.display(), entry.name),
                                symbol_id.to_string(),
                                payload_hash.clone(),
                            ),
                            (entry.name.clone(), description.to_owned()),
                        );
                    }
                }
            }
            Ok(result)
        })
        .as_ref()
        .map_err(|e| refusal(&format!("Bundled discovery metadata unavailable: {e}")))
}

fn binding(entry: &Value) -> Result<Option<&'static (String, String)>, EngineError> {
    let key = ["source_key", "declared_asset_id", "source_fingerprint"]
        .map(|key| entry[key].as_str().unwrap_or("").to_owned());
    Ok(descriptions()?.get(&(key[0].clone(), key[1].clone(), key[2].clone())))
}

/// Pin only the verified supplemental description applicable to each asset.
pub(super) fn retain_descriptions(conn: &Connection) -> Result<(), EngineError> {
    let mut select = conn.prepare(
        "SELECT m.asset_uuid,i.entry
        FROM migration_inventory i JOIN migration_members m USING(source_index,ordinal)
        WHERE i.status='staged' AND json_extract(i.entry,'$.source_kind')='bundled_native'
        ORDER BY m.source_index,m.ordinal",
    )?;
    let mut insert = conn.prepare(
        "INSERT INTO source_descriptions VALUES(?1,?2,?3) ON CONFLICT(asset_uuid,name) DO NOTHING",
    )?;
    for row in select.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
        let (asset, raw) = row?;
        if let Some((name, description)) = binding(&serde_json::from_str(&raw)?)? {
            insert.execute(params![asset, name, description])?;
        }
    }
    // A shipped catalog's supplemental text is outside the native payload hash.
    // Refuse a lossy copy if the completed checkpoint demonstrates a different
    // binding. A disposable search row alone cannot authenticate replacement text.
    let loss:bool = conn.query_row("SELECT EXISTS(
        SELECT 1 FROM workspace_heads h JOIN search_documents s USING(asset_uuid,revision_digest)
        JOIN revisions r USING(asset_uuid,revision_digest) JOIN content c ON c.digest=r.payload_digest
        LEFT JOIN source_descriptions d ON d.asset_uuid=h.asset_uuid AND d.name=s.name
        WHERE s.description<>'' AND coalesce(json_extract(CAST(c.bytes AS TEXT),'$.description'),'')=''
        AND d.description IS NOT s.description AND h.asset_uuid IN (
           SELECT m.asset_uuid FROM migration_inventory i JOIN migration_members m USING(source_index,ordinal)
           WHERE i.status='staged' AND json_extract(i.entry,'$.source_kind')='bundled_native'))",
        [],|row|row.get(0))?;
    if loss {
        return Err(refusal(
            "the completed job's supplemental description differs from the verified bundled catalog; retain the checkpoint and supply its matching catalog before cutover",
        ));
    }
    Ok(())
}

fn matched(entry: &Value, name: &str) -> Result<String, EngineError> {
    Ok(binding(entry)?
        .filter(|(expected, _)| expected == name)
        .map(|(_, description)| description.clone())
        .unwrap_or_default())
}

/// Explicit maintenance, never an implicit search/startup write or cap increase.
pub(super) fn refresh(
    conn: &mut Connection,
    expected: u64,
    limits: crate::substrate::library_asset_resolver::LibraryAssetLimits,
) -> Result<Value, EngineError> {
    if schema_v2::version(conn)? != 2 {
        return Err(refusal(
            "search metadata refresh requires a schema2 library",
        ));
    }
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    if generation(&tx)? != expected {
        return Err(refusal("stale search metadata refresh generation"));
    }
    v2::query::verify_heads(&tx)?;
    tx.execute_batch("DROP TABLE IF EXISTS search_documents;")?;
    tx.execute_batch(super::schema::SEARCH_DOCUMENT_SCHEMA)?;
    {
        let mut stmt = tx.prepare(
            "SELECT asset_uuid,revision_digest,generation FROM workspace_heads ORDER BY asset_uuid",
        )?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            let reference = AssetRevisionRef {
                asset_id: Uuid::parse_str(&row.get::<_, String>(0)?)
                    .map_err(|_| refusal("invalid selected identity"))?,
                revision_id: AssetDigest::parse(row.get::<_, String>(1)?)?,
            };
            let mut used = 0;
            let exact = super::closure::exact(&tx, &reference, limits, &mut used)?;
            super::writer::projection::project(&tx, &reference, &exact.asset, row.get(2)?)?;
        }
    }
    super::footprint_metadata::rebuild(&tx)?;
    super::declared_metadata::rebuild(&tx)?;
    super::package_metadata::rebuild(&tx)?;
    super::padstack_metadata::rebuild(&tx)?;
    super::unit_metadata::rebuild(&tx)?;
    super::entity_metadata::rebuild(&tx)?;
    super::symbol_metadata::rebuild(&tx)?;
    super::part_metadata::rebuild(&tx)?;
    // Existing-store migration for the kind-listing index (PM071): an already
    // schema2 store acquires asset_kind here, on explicit maintenance, rather
    // than through an implicit startup write. Idempotent, so a store that
    // already has it is unaffected.
    super::schema::ensure_catalog_indexes(&tx)?;
    let updated = enrich_migrated(&tx)?;
    let mut result = response(&tx)?;
    result["search_metadata_updated"] = json!(updated);
    result["engineering_changed"] = json!(false);
    tx.commit()?;
    Ok(result)
}

/// The shipped descriptor belongs to its exact retained source, not every asset
/// with the same short name. Same-name descendants retain their source binding.
pub(super) fn enrich_migrated(conn: &Connection) -> Result<u64, EngineError> {
    if super::migration::receipt::exists(conn)? {
        return Ok(conn.execute("UPDATE search_documents AS s SET description=d.description,text=s.text||' '||d.description
        FROM source_descriptions AS d WHERE s.asset_uuid=d.asset_uuid AND s.name=d.name AND s.description=''",[])? as u64);
    }
    let has_inventory: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='migration_inventory')",
        [], |r| r.get(0),
    )?;
    if !has_inventory {
        return Ok(0);
    }
    let mut statement = conn.prepare(
        "SELECT i.entry,m.asset_uuid,h.revision_digest,s.name FROM migration_inventory i \
         JOIN migration_members m USING(source_index,ordinal) \
         JOIN workspace_heads h ON h.asset_uuid=m.asset_uuid \
         JOIN search_documents s ON s.asset_uuid=h.asset_uuid AND s.revision_digest=h.revision_digest \
         WHERE i.status='staged' AND json_extract(i.entry,'$.source_kind')='bundled_native'",
    )?;
    let mut updated = 0;
    for row in statement.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
        ))
    })? {
        let (entry, id, revision, name) = row?;
        let entry: Value = serde_json::from_str(&entry)?;
        let description = matched(&entry, &name)?;
        if description.is_empty() {
            continue;
        }
        // Existing authored descriptions win. The original engineering payload,
        // source bytes, revision, generation and migration receipts stay intact.
        updated += conn.execute(
            "UPDATE search_documents SET description=?1,text=text||' '||?1 \
             WHERE asset_uuid=?2 AND revision_digest=?3 AND description=''",
            params![description, id, revision],
        )? as u64;
    }
    Ok(updated)
}

/// Same-identity descendants may retain their source's discovery description;
/// renamed assets and unrelated assets with a short name never inherit it.
pub(super) fn description(conn: &Connection, id: &str, name: &str) -> Result<String, EngineError> {
    if super::migration::receipt::exists(conn)? {
        return Ok(conn
            .query_row(
                "SELECT description FROM source_descriptions WHERE asset_uuid=?1 AND name=?2",
                params![id, name],
                |r| r.get(0),
            )
            .optional()?
            .unwrap_or_default());
    }
    let has_inventory: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='migration_inventory')",
        [], |r| r.get(0),
    )?;
    if !has_inventory {
        return Ok(String::new());
    }
    // Start with this asset's members so an authored item without bundled metadata
    // takes an indexed lookup even when the staged inventory is large.
    let entry: Option<String> = conn.query_row(
        "SELECT i.entry FROM migration_members m CROSS JOIN migration_inventory i USING(source_index,ordinal) \
         WHERE m.asset_uuid=?1 AND i.status='staged' AND json_extract(i.entry,'$.source_kind')='bundled_native' ORDER BY m.source_index,m.ordinal LIMIT 1",
        [id], |r| r.get(0),
    ).optional()?;
    entry
        .map(|entry| matched(&serde_json::from_str(&entry)?, name))
        .unwrap_or_else(|| Ok(String::new()))
}
