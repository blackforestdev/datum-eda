//! Per-revision native footprint discovery. The sealed payload is the rebuild source.
use super::*;

// Both the incremental and full paths read identical fields from the same revision.
const SOURCE: &str = "SELECT r.asset_uuid,r.revision_digest,
    json_extract(CAST(c.bytes AS TEXT),'$.name') AS name,
    json_extract(CAST(c.bytes AS TEXT),'$.library_family') AS library_family,
    json_extract(CAST(c.bytes AS TEXT),'$.description') AS description,
    COALESCE(json_extract(CAST(c.bytes AS TEXT),'$.tags'),'[]') AS tags,
    (SELECT COUNT(*) FROM json_each(CAST(c.bytes AS TEXT),'$.pads')) AS pad_count
    FROM revisions r JOIN assets a USING(asset_uuid)
    JOIN content c ON c.digest=r.payload_digest WHERE a.kind='footprint'";

/// SQLite lower() only handles ASCII. Apply the same Unicode mapping to the
/// authored vocabulary and to the query terms, without modifying stored text.
pub(super) fn register_search(conn: &Connection) -> Result<(), EngineError> {
    use rusqlite::functions::FunctionFlags;
    conn.create_scalar_function(
        "datum_search_upper",
        1,
        FunctionFlags::SQLITE_UTF8
            | FunctionFlags::SQLITE_DETERMINISTIC
            | FunctionFlags::SQLITE_INNOCUOUS,
        |ctx| {
            Ok(ctx
                .get::<Option<String>>(0)?
                .map(|text| text.to_uppercase()))
        },
    )?;
    Ok(())
}

pub(super) fn source(conn: &Connection) -> Result<String, EngineError> {
    let objects: usize = conn.query_row(
        "SELECT count(*) FROM sqlite_schema WHERE type='table' AND name IN ('footprint_meta','footprint_projection_state')",
        [],
        |row| row.get(0),
    )?;
    if objects == 1 {
        return Err(refusal(
            "incomplete footprint projection schema; refresh search metadata",
        ));
    }
    Ok(if objects == 2 {
        // Out-of-band changes to a disposable projection must never silently
        // hide a match. Native inserts derive their row in the revision transaction.
        let intact: bool = conn.query_row(
            "SELECT valid AND (SELECT count(*) FROM sqlite_schema WHERE type='trigger'
                AND name IN ('project_native_footprint','invalidate_footprint_edit',
                             'invalidate_footprint_delete','validate_footprint_insert'))=4 FROM footprint_projection_state",
            [],
            |row| row.get(0),
        )?;
        if !intact {
            return Err(refusal(
                "footprint metadata incomplete; refresh search metadata",
            ));
        }
        "footprint_meta".to_owned()
    } else {
        format!("({SOURCE})")
    })
}

/// Runs inside the native writer's transaction, including for explicit maintenance
/// of schema-2 stores created before this projection was introduced.
pub(super) fn rebuild(conn: &Connection) -> Result<(), EngineError> {
    conn.execute_batch(&format!(
        "
        CREATE TABLE IF NOT EXISTS footprint_meta(
            asset_uuid TEXT NOT NULL,revision_digest TEXT NOT NULL,
            name TEXT,library_family TEXT,description TEXT,tags TEXT NOT NULL,
            pad_count INTEGER NOT NULL CHECK(pad_count>=0),
            PRIMARY KEY(asset_uuid,revision_digest),
            FOREIGN KEY(asset_uuid,revision_digest) REFERENCES revisions(asset_uuid,revision_digest)
        ) WITHOUT ROWID;
        CREATE TABLE IF NOT EXISTS footprint_projection_state(
            singleton INTEGER PRIMARY KEY CHECK(singleton=1), valid INTEGER NOT NULL);
        DROP TRIGGER IF EXISTS invalidate_footprint_edit;
        DROP TRIGGER IF EXISTS invalidate_footprint_delete;
        DROP TRIGGER IF EXISTS project_native_footprint;
        DROP TRIGGER IF EXISTS validate_footprint_insert;
        CREATE TRIGGER validate_footprint_insert BEFORE INSERT ON footprint_meta
        WHEN EXISTS (
            SELECT NEW.asset_uuid,NEW.revision_digest,NEW.name,NEW.library_family,
                   NEW.description,NEW.tags,NEW.pad_count
            EXCEPT {SOURCE} AND r.asset_uuid=NEW.asset_uuid AND r.revision_digest=NEW.revision_digest
        ) BEGIN SELECT RAISE(ABORT,'footprint projection differs from native revision'); END;
        CREATE TRIGGER invalidate_footprint_edit AFTER UPDATE ON footprint_meta
        BEGIN UPDATE footprint_projection_state SET valid=0; END;
        CREATE TRIGGER invalidate_footprint_delete AFTER DELETE ON footprint_meta
        BEGIN UPDATE footprint_projection_state SET valid=0; END;
        CREATE TRIGGER project_native_footprint AFTER INSERT ON revisions
        WHEN (SELECT kind FROM assets WHERE asset_uuid=NEW.asset_uuid)='footprint' BEGIN
            INSERT INTO footprint_meta {SOURCE}
            AND r.asset_uuid=NEW.asset_uuid AND r.revision_digest=NEW.revision_digest;
        END;
        DELETE FROM footprint_meta;
        INSERT INTO footprint_meta {SOURCE};
        INSERT OR REPLACE INTO footprint_projection_state VALUES(1,1);"
    ))?;
    Ok(())
}
