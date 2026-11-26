//! Search stays on SQL metadata; exact content is fetched only on request.
use super::*;
use crate::substrate::library_asset_resolver::LibraryAssetLimits;

pub(super) fn inspect(
    conn: &mut Connection,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    let tx = conn.transaction()?;
    let mut result = response(&tx)?;
    let (_, snapshot) = reader::snapshot(&tx, limits)?;
    let counts: (i64, i64) = tx.query_row(
        "SELECT (SELECT count(*) FROM revisions),(SELECT count(*) FROM workspace_heads)",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    result["retained_revisions"] = json!(counts.0);
    result["active_assets"] = json!(counts.1);
    result["roots"] = json!(snapshot.manifest.roots);
    result["closure_digest"] = json!(snapshot.manifest.closure_digest);
    result["project_revision_policy"] = json!("one_active_revision_per_asset");
    tx.commit()?;
    Ok(result)
}

pub(super) fn search(
    conn: &mut Connection,
    text: &str,
    offset: usize,
    limit: usize,
    expected: Option<u64>,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    if limit == 0
        || limit > limits.files
        || offset > i64::MAX as usize
        || text.len() > limits.metadata_bytes
    {
        return Err(refusal("search request exceeds host policy"));
    }
    if offset != 0 && expected.is_none() {
        return Err(refusal("continued search requires its exact generation"));
    }
    let tx = conn.transaction()?;
    let current = generation(&tx)?;
    if expected.is_some_and(|e| e != current) {
        return Err(refusal("search generation changed; restart paging"));
    }
    verify_head_projection(&tx, limits)?;
    let stale:i64=tx.query_row("SELECT (SELECT count(*) FROM workspace_heads h LEFT JOIN search_documents s ON s.asset_uuid=h.asset_uuid WHERE s.asset_uuid IS NULL OR s.revision_digest!=h.revision_digest OR s.generation!=?1)+(SELECT count(*) FROM search_documents s LEFT JOIN workspace_heads h USING(asset_uuid) WHERE h.asset_uuid IS NULL)",[current],|r|r.get(0))?;
    if stale != 0 {
        return Err(refusal(
            "search projection is stale/incomplete; rebuild through the library service",
        ));
    }
    let mut stmt=tx.prepare("SELECT s.asset_uuid,s.revision_digest,a.kind,s.name,s.description FROM search_documents s JOIN assets a USING(asset_uuid) WHERE s.generation=?1 AND instr(lower(s.text),lower(?2))>0 ORDER BY s.name,s.asset_uuid LIMIT ?3 OFFSET ?4")?;
    let rows = stmt.query_map(
        rusqlite::params![current, text, limit as i64, offset as i64],
        |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
            ))
        },
    )?;
    let mut results = Vec::new();
    for row in rows {
        let (id, revision, kind, name, description) = row?;
        results.push(json!({"asset":{"asset_id":id,"revision_id":revision},"kind":kind,"name":name,"description":description,"generation":current}));
    }
    let next = if results.len() == limit {
        Some(
            offset
                .checked_add(limit)
                .ok_or_else(|| refusal("search offset overflow"))?,
        )
    } else {
        None
    };
    drop(stmt);
    tx.commit()?;
    Ok(json!({"generation":current,"results":results,"next_offset":next,"complete":true}))
}

/// Derived tables agreeing with each other cannot establish completeness.
/// Verify their exact head set against the sealed authoritative catalog using
/// metadata only; camera/search queries never need engineering payload bytes.
fn verify_head_projection(
    conn: &Connection,
    limits: LibraryAssetLimits,
) -> Result<(), EngineError> {
    use crate::library_assets::{
        RecordDomain, decode_metadata, encode_metadata,
        manifest::{LibraryDiscovery, LibraryReleaseManifest},
    };
    let size: u64 = conn.query_row("SELECT length(catalog) FROM store_metadata", [], |r| {
        r.get(0)
    })?;
    if size > limits.metadata_bytes as u64 {
        return Err(refusal("library catalog exceeds host policy"));
    }
    let text: String = conn.query_row("SELECT catalog FROM store_metadata", [], |r| r.get(0))?;
    let catalog: LibraryDiscovery = decode_metadata(text.as_bytes(), limits.metadata_bytes)?;
    let bytes = reader::read(
        conn,
        "records",
        catalog.manifest_ref.as_str(),
        limits.metadata_bytes,
        &mut text.len(),
        limits.total_bytes,
    )?;
    let manifest: LibraryReleaseManifest = decode_metadata(&bytes, limits.metadata_bytes)?;
    catalog.verify_manifest(&manifest)?;
    let mut statement=conn.prepare("SELECT asset_uuid,revision_digest FROM workspace_heads ORDER BY asset_uuid,revision_digest LIMIT ?1")?;
    let rows = statement.query_map(
        [i64::try_from(limits.files)
            .unwrap_or(i64::MAX)
            .saturating_add(1)],
        |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
    )?;
    let mut refs = Vec::new();
    for row in rows {
        if refs.len() >= limits.files {
            return Err(refusal("search head inventory exceeds host policy"));
        }
        let (id, digest) = row?;
        refs.push(AssetRevisionRef {
            asset_id: id
                .parse()
                .map_err(|_| refusal("invalid search head UUID"))?,
            revision_id: AssetDigest::parse(digest)?,
        });
    }
    let digest = AssetDigest::record(RecordDomain::Closure, &encode_metadata(&refs)?);
    if digest != manifest.closure_digest {
        return Err(refusal(
            "search head projection is stale/incomplete for the authoritative catalog",
        ));
    }
    Ok(())
}

pub(super) fn get(
    conn: &mut Connection,
    reference: &AssetRevisionRef,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    let tx = conn.transaction()?;
    let mut bytes_used = 0;
    let exact = super::closure::exact(&tx, reference, limits, &mut bytes_used)?;
    let asset = &exact.asset;
    let id: String = tx.query_row("SELECT store_uuid FROM store_metadata", [], |r| r.get(0))?;
    let mut result = json!({"store_id":id,"asset":reference,"kind":asset.revision().kind,"revision":asset.revision(),"provenance":asset.provenance(),
        "payload_json":std::str::from_utf8(asset.payload().raw_bytes()).map_err(|_|refusal("payload is not UTF-8"))?,"generation":generation(&tx)?});
    if schema_v2::version(&tx)? == 2 {
        use crate::library_assets::AssetKind;
        match asset.revision().kind {
            AssetKind::Package => {
                result["metadata"] = super::package_metadata::get(&tx, reference)?
            }
            AssetKind::Part => result["metadata"] = super::part_metadata::get(&tx, reference)?,
            AssetKind::Unit => result["metadata"] = super::unit_metadata::get(&tx, reference)?,
            AssetKind::Symbol => result["metadata"] = super::symbol_metadata::get(&tx, reference)?,
            AssetKind::Entity => result["metadata"] = super::entity_metadata::get(&tx, reference)?,
            AssetKind::Padstack => {
                result["metadata"] = super::padstack_metadata::get(&tx, reference)?
            }
            _ => {}
        }
        result["triage"] = json!(super::triage::load(&tx, reference, limits, bytes_used)?);
    }
    tx.commit()?;
    Ok(result)
}

pub(super) fn history(
    conn: &mut Connection,
    asset: Uuid,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    let tx = conn.transaction()?;
    let mut stmt=tx.prepare("SELECT revision_digest,payload_digest,provenance_digest FROM revisions WHERE asset_uuid=?1 ORDER BY revision_digest LIMIT ?2")?;
    let rows = stmt.query_map(
        rusqlite::params![asset.to_string(), limits.files as i64 + 1],
        |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        },
    )?;
    let mut revisions = Vec::new();
    for row in rows {
        let (revision, payload, provenance) = row?;
        if revisions.len() >= limits.files {
            return Err(refusal("history exceeds host policy; narrow the query"));
        }
        revisions.push(json!({"asset_id":asset,"revision_id":revision,"payload_ref":payload,"provenance_ref":provenance}));
    }
    drop(stmt);
    let result = json!({"generation":generation(&tx)?,"revisions":revisions});
    tx.commit()?;
    Ok(result)
}

/// SQLite LIKE treats a NUL as the end of its pattern.
pub(super) fn prefix_pattern(prefix: &str, limit: usize) -> Result<String, EngineError> {
    if prefix.len() > limit || prefix.contains('\0') {
        return Err(refusal(
            "library prefix is too long or contains a NUL character",
        ));
    }
    let escaped = prefix
        .replace('!', "!!")
        .replace('%', "!%")
        .replace('_', "!_");
    Ok(format!("{escaped}%"))
}
