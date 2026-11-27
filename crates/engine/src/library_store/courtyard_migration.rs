//! Project the retired native Footprint encoding into typed boundary fields.
//! Revisions still authenticate their original bytes and payload digest.
use super::*;
use rusqlite::{OptionalExtension, params};

const CREATE: &str = "CREATE TABLE IF NOT EXISTS footprint_courtyard_upgrade(
    payload_digest TEXT PRIMARY KEY, boundaries TEXT NOT NULL CHECK(json_type(boundaries)='array')
) WITHOUT ROWID";

fn legacy_boundaries(raw: &[u8]) -> Result<String, EngineError> {
    let mut value = crate::library_assets::reader_view::read(raw)?;
    crate::pool::courtyard::legacy::decode(&mut value)?;
    encoded_boundaries(&value)
}

fn encoded_boundaries(value: &Value) -> Result<String, EngineError> {
    Ok(serde_json::to_string(
        value["courtyard_boundaries"]
            .as_array()
            .map_or(&[][..], Vec::as_slice),
    )?)
}

/// Backfill every referenced old payload, including non-head revisions.
pub(super) fn install(conn: &Connection, temporary: bool) -> Result<(), EngineError> {
    if temporary {
        conn.execute_batch(&CREATE.replace("CREATE TABLE", "CREATE TEMP TABLE"))?;
    } else {
        conn.execute_batch("DROP TABLE IF EXISTS temp.footprint_courtyard_upgrade")?;
        conn.execute_batch(CREATE)?;
        // A durable upgrade belongs to one immutable payload. If an older
        // installation lacks its write protection, regenerate its rows from
        // the authenticated sources before installing protection.
        let protected: bool = conn.query_row(
            "SELECT count(*)=3 FROM main.sqlite_schema WHERE type='trigger'
             AND tbl_name='footprint_courtyard_upgrade'
             AND name IN ('retain_courtyard_upgrade','retain_courtyard_identity','check_courtyard_insert')",
            [],
            |r| r.get(0),
        )?;
        if !protected {
            conn.execute_batch("DROP TRIGGER IF EXISTS retain_courtyard_upgrade;
                DROP TRIGGER IF EXISTS retain_courtyard_identity;
                DROP TRIGGER IF EXISTS check_courtyard_insert;
                DELETE FROM footprint_courtyard_upgrade;
                CREATE TRIGGER retain_courtyard_upgrade BEFORE UPDATE ON footprint_courtyard_upgrade
                BEGIN SELECT RAISE(ABORT,'immutable courtyard upgrade'); END;
                CREATE TRIGGER check_courtyard_insert BEFORE INSERT ON footprint_courtyard_upgrade
                WHEN EXISTS(SELECT 1 FROM footprint_courtyard_upgrade
                    WHERE payload_digest=NEW.payload_digest AND boundaries!=NEW.boundaries)
                BEGIN SELECT RAISE(ABORT,'conflicting courtyard upgrade'); END;
                CREATE TRIGGER retain_courtyard_identity BEFORE DELETE ON footprint_courtyard_upgrade
                BEGIN SELECT RAISE(ABORT,'immutable courtyard upgrade'); END;")?;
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
        conn.execute(
            "INSERT OR IGNORE INTO footprint_courtyard_upgrade VALUES(?1,?2)",
            params![id, legacy_boundaries(&raw)?],
        )?;
    }
    Ok(())
}

/// Register a legacy-format incoming revision before insertion fires projection triggers.
pub(super) fn retain(
    conn: &Connection,
    asset: &crate::library_assets::VerifiedAsset,
) -> Result<(), EngineError> {
    let rev = asset.revision();
    if rev.kind != crate::library_assets::AssetKind::Footprint
        || rev
            .extensions
            .as_ref()
            .and_then(|ext| ext.get("datum.courtyard_schema"))
            .and_then(Value::as_u64)
            == Some(2)
    {
        return Ok(());
    }
    let exists=conn.query_row("SELECT 1 FROM main.sqlite_schema WHERE type='table' AND name='footprint_courtyard_upgrade'",[],|row| row.get::<_,i64>(0)).optional()?.is_some();
    if exists {
        conn.execute(
            "INSERT OR IGNORE INTO footprint_courtyard_upgrade VALUES(?1,?2)",
            params![
                rev.payload_ref.as_str(),
                encoded_boundaries(asset.payload().engineering_view())?
            ],
        )?;
    }
    Ok(())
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
    if old {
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
