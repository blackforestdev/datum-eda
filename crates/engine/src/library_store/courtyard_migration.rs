//! Project the retired native Footprint encoding into typed boundary fields.
//! Revisions still authenticate their original bytes and payload digest.
use super::*;
use crate::library_assets::CourtyardUpgrade;
use rusqlite::{OptionalExtension, params};

const CREATE: &str = "CREATE TABLE IF NOT EXISTS footprint_courtyard_upgrade(
    payload_digest TEXT PRIMARY KEY, boundaries TEXT NOT NULL CHECK(json_type(boundaries)='array'),
    source_patch TEXT NOT NULL CHECK(json_type(source_patch)='object')
) WITHOUT ROWID";

fn encoded_boundaries(value: &Value) -> Result<String, EngineError> {
    Ok(serde_json::to_string(
        value["courtyard_boundaries"]
            .as_array()
            .map_or(&[][..], Vec::as_slice),
    )?)
}

/// Persistent upgrade rows are verified at insertion, including attempts to
/// seed a future digest. A read-only packed installation uses a temporary view.
pub(super) fn register(conn: &Connection) -> Result<(), EngineError> {
    use rusqlite::functions::FunctionFlags as F;
    conn.create_scalar_function(
        "datum_verified_courtyard",
        4,
        F::SQLITE_UTF8 | F::SQLITE_INNOCUOUS,
        |ctx| {
            let digest: String = ctx.get(0)?;
            let raw = ctx.get_raw(1).as_blob()?;
            let boundaries = ctx.get_raw(2).as_str()?;
            let patch = ctx.get_raw(3).as_str()?;
            let check = || -> Result<bool, EngineError> {
                let limit = crate::substrate::library_asset_resolver::server_policy()?.blob_bytes;
                if raw.len() > limit || boundaries.len() > limit || patch.len() > limit {
                    return Ok(false);
                }
                AssetDigest::parse(digest)?.verify_blob(raw)?;
                let (expected, view) = CourtyardUpgrade::from_source(raw)?;
                Ok(boundaries == encoded_boundaries(&view)?
                    && patch == serde_json::to_string(&expected)?)
            };
            check().map_err(|e| rusqlite::Error::UserFunctionError(Box::new(e)))
        },
    )?;
    Ok(())
}

fn durable_rows_protected(conn: &Connection) -> Result<bool, EngineError> {
    Ok(conn.query_row(
            "SELECT count(*)=4 FROM main.sqlite_schema WHERE type='trigger'
             AND tbl_name='footprint_courtyard_upgrade'
             AND name IN ('retain_courtyard_upgrade','retain_courtyard_identity','check_courtyard_insert','authenticate_courtyard_insert')",
            [],
            |r| r.get(0),
    )?)
}

/// Backfill every referenced old payload, including non-head revisions.
pub(super) fn install(conn: &Connection, temporary: bool) -> Result<(), EngineError> {
    if temporary {
        conn.execute_batch(&CREATE.replace("CREATE TABLE", "CREATE TEMP TABLE"))?;
    } else {
        conn.execute_batch("DROP TABLE IF EXISTS temp.footprint_courtyard_upgrade")?;
        let old_layout: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM main.sqlite_schema WHERE name='footprint_courtyard_upgrade')
             AND NOT EXISTS(SELECT 1 FROM pragma_table_info('footprint_courtyard_upgrade') WHERE name='source_patch')",
            [], |r| r.get(0),
        )?;
        if old_layout {
            conn.execute_batch("DROP TABLE main.footprint_courtyard_upgrade")?;
        }
        conn.execute_batch(CREATE)?;
        // A durable upgrade belongs to one immutable payload. If an older
        // installation lacks its write protection, regenerate its rows from
        // the authenticated sources before installing protection.
        if !durable_rows_protected(conn)? {
            // A durable trigger resolves main.content, even when the reader
            // has installed a connection-local view of packed payload bytes.
            let packed:bool=conn.query_row("SELECT EXISTS(SELECT 1 FROM main.sqlite_schema WHERE name='release_packed_payloads' AND type='table')",[],|r|r.get(0))?;
            let limit = crate::substrate::library_asset_resolver::server_policy()?.blob_bytes;
            let source = if packed {
                format!(
                    "SELECT c.digest,CASE WHEN p.digest IS NULL THEN c.bytes ELSE datum_unpack(p.codec,p.logical_bytes,CASE WHEN length(p.data)<p.logical_bytes AND length(p.data)<={limit} THEN p.data END) END AS bytes FROM content c LEFT JOIN release_packed_payloads p USING(digest) WHERE c.digest=NEW.payload_digest"
                )
            } else {
                "SELECT digest,bytes FROM content WHERE digest=NEW.payload_digest".to_owned()
            };
            conn.execute_batch(&format!("DROP TRIGGER IF EXISTS retain_courtyard_upgrade;
                DROP TRIGGER IF EXISTS retain_courtyard_identity;
                DROP TRIGGER IF EXISTS check_courtyard_insert;
                DROP TRIGGER IF EXISTS authenticate_courtyard_insert;
                DELETE FROM footprint_courtyard_upgrade;
                CREATE TRIGGER authenticate_courtyard_insert BEFORE INSERT ON footprint_courtyard_upgrade
                WHEN NOT EXISTS (SELECT 1 FROM ({source}) WHERE digest=NEW.payload_digest
                    AND datum_verified_courtyard(digest,bytes,NEW.boundaries,NEW.source_patch))
                BEGIN SELECT RAISE(ABORT,'courtyard upgrade differs from source'); END;
                CREATE TRIGGER retain_courtyard_upgrade BEFORE UPDATE ON footprint_courtyard_upgrade
                BEGIN SELECT RAISE(ABORT,'immutable courtyard upgrade'); END;
                CREATE TRIGGER check_courtyard_insert BEFORE INSERT ON footprint_courtyard_upgrade
                WHEN EXISTS(SELECT 1 FROM footprint_courtyard_upgrade
                    WHERE payload_digest=NEW.payload_digest AND (boundaries!=NEW.boundaries OR source_patch!=NEW.source_patch))
                BEGIN SELECT RAISE(ABORT,'conflicting courtyard upgrade'); END;
                CREATE TRIGGER retain_courtyard_identity BEFORE DELETE ON footprint_courtyard_upgrade
                BEGIN SELECT RAISE(ABORT,'immutable courtyard upgrade'); END;"))?;
        }
    }
    let limits = crate::substrate::library_asset_resolver::server_policy()?;
    let mut st = conn.prepare("SELECT DISTINCT r.payload_digest FROM revisions r JOIN assets a USING(asset_uuid)
        JOIN records rec ON rec.digest=r.revision_digest JOIN content env ON env.digest=rec.raw_content_digest
        WHERE a.kind='footprint' AND coalesce(json_extract(CAST(env.bytes AS TEXT),'$.extensions.\"datum.courtyard_schema\"'),1)<2
        AND NOT EXISTS(SELECT 1 FROM footprint_courtyard_upgrade u WHERE u.payload_digest=r.payload_digest)")?;
    let ids = st.query_map([], |r| r.get::<_, String>(0))?;
    let mut used = 0;
    for id in ids {
        let id = id?;
        let raw = super::reader::read(
            conn,
            "content",
            &id,
            limits.blob_bytes,
            &mut used,
            limits.total_bytes,
        )?;
        AssetDigest::parse(id.clone())?.verify_blob(&raw)?;
        insert(conn, &id, &raw)?;
    }
    Ok(())
}

/// Register a legacy-format incoming revision before insertion fires projection triggers.
pub(super) fn retain(
    conn: &Connection,
    asset: &crate::library_assets::VerifiedAsset,
) -> Result<(), EngineError> {
    let rev = asset.revision();
    if !rev.has_legacy_courtyard_encoding() {
        return Ok(());
    }
    let exists=conn.query_row("SELECT 1 FROM main.sqlite_schema WHERE type='table' AND name='footprint_courtyard_upgrade'",[],|row| row.get::<_,i64>(0)).optional()?.is_some();
    if exists {
        insert(conn, rev.payload_ref.as_str(), asset.payload().raw_bytes())?;
    }
    Ok(())
}

fn insert(conn: &Connection, digest: &str, raw: &[u8]) -> Result<(), EngineError> {
    let (patch, view) = CourtyardUpgrade::from_source(raw)?;
    conn.execute(
        "INSERT OR IGNORE INTO footprint_courtyard_upgrade(payload_digest,boundaries,source_patch) VALUES(?1,?2,?3)",
        params![digest, encoded_boundaries(&view)?, serde_json::to_string(&patch)?],
    )?;
    Ok(())
}

/// Old read-only installations without this projection still use the selected
/// revision's compatibility reader. Never scan unrelated blobs to open one row.
pub(super) fn selected(
    conn: &Connection,
    digest: &str,
    limit: usize,
    used: &mut usize,
    total: usize,
) -> Result<Option<CourtyardUpgrade>, EngineError> {
    let ready: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('footprint_courtyard_upgrade') WHERE name='source_patch')",
        [], |r| r.get(0),
    )?;
    if !ready {
        return Ok(None);
    }
    let temporary: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM temp.sqlite_schema WHERE type='table' AND name='footprint_courtyard_upgrade')",
        [], |row| row.get(0),
    )?;
    if !temporary && !durable_rows_protected(conn)? {
        return Ok(None);
    }
    let len = conn.query_row(
        "SELECT length(CAST(source_patch AS BLOB)) FROM footprint_courtyard_upgrade WHERE payload_digest=?1",
        [digest], |r| r.get::<_,usize>(0),
    ).optional()?;
    let Some(len) = len else {
        return Err(refusal(
            "authenticated courtyard projection is missing its selected footprint payload",
        ));
    };
    let next = used
        .checked_add(len)
        .filter(|n| *n <= total && len <= limit)
        .ok_or_else(|| refusal("selected footprint upgrade exceeds host resource policy"))?;
    let patch: String = conn.query_row(
        "SELECT source_patch FROM footprint_courtyard_upgrade WHERE payload_digest=?1",
        [digest],
        |r| r.get(0),
    )?;
    if len != patch.len() {
        return Err(refusal("selected footprint upgrade length changed"));
    }
    *used = next;
    Ok(Some(serde_json::from_str(&patch)?))
}

/// The former on-disk triggers call the retired drawings extractor. Replace
/// those projections inside the writer transaction before they can fire.
pub(super) fn upgrade_writable_projection(conn: &Connection) -> Result<(), EngineError> {
    let old = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM main.sqlite_schema WHERE type='trigger'
         AND name='project_native_footprint' AND instr(sql,'datum_legacy_boundary_present')>0)",
        [],
        |row| row.get::<_, bool>(0),
    )?;
    let earlier_cache: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM main.sqlite_schema WHERE name='footprint_courtyard_upgrade')
         AND NOT EXISTS(SELECT 1 FROM pragma_table_info('footprint_courtyard_upgrade') WHERE name='source_patch')",
        [], |r| r.get(0),
    )?;
    if old || earlier_cache {
        super::footprint_metadata::rebuild(conn)?;
    }
    Ok(())
}

/// Older immutable stores retain their original layout. Use connection-local
/// storage only when a reader needs the projection fallback on such a store.
pub(super) fn ensure_read_view(conn: &Connection) -> Result<(), EngineError> {
    let exists = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM main.sqlite_schema WHERE name='footprint_courtyard_upgrade'
        UNION ALL SELECT 1 FROM temp.sqlite_schema WHERE name='footprint_courtyard_upgrade')",
        [],
        |row| row.get::<_, bool>(0),
    )?;
    if !exists {
        install(conn, true)?;
    }
    Ok(())
}
