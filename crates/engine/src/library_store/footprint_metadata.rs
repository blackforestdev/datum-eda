//! Per-revision native footprint discovery. The sealed payload is the rebuild source.
use super::*;

// Both the incremental and full paths read identical fields from the same revision.
macro_rules! discovery_columns {
    () => {
        "SELECT r.asset_uuid,r.revision_digest,
    json_extract(CAST(c.bytes AS TEXT),'$.name') AS name,
    json_extract(CAST(c.bytes AS TEXT),'$.library_family') AS library_family,
    json_extract(CAST(c.bytes AS TEXT),'$.description') AS description,
    COALESCE(json_extract(CAST(c.bytes AS TEXT),'$.tags'),'[]') AS tags"
    };
}

const SOURCE: &str = concat!(discovery_columns!(), ",
    (SELECT COUNT(*) FROM json_each(CAST(c.bytes AS TEXT),'$.pads')) AS pad_count,
    json_extract(CAST(pc.bytes AS TEXT),'$.package_family') AS package_family,
    json_extract(CAST(pc.bytes AS TEXT),'$.package_code') AS package_code,
    CASE WHEN json_extract(CAST(pc.bytes AS TEXT),'$.mounting_type') IN
      ('smd','through_hole','mixed','non_component')
      THEN json_extract(CAST(pc.bytes AS TEXT),'$.mounting_type') END AS mounting_technology,
    datum_courtyard_state(json_extract(CAST(c.bytes AS TEXT),'$.courtyard_state'),
        (coalesce(json_extract(CAST(c.bytes AS TEXT),'$.courtyard.closed') AND json_array_length(CAST(c.bytes AS TEXT),'$.courtyard.vertices')>=3,0)
         OR coalesce(json_array_length(CAST(c.bytes AS TEXT),'$.courtyard_boundaries')>0,0)
         OR EXISTS(SELECT 1 FROM json_each(CAST(c.bytes AS TEXT),'$.additional_courtyards') WHERE json_extract(value,'$.closed') AND json_array_length(value,'$.vertices')>=3)
         OR coalesce((SELECT json_array_length(u.boundaries)>0 FROM footprint_courtyard_upgrade u WHERE u.payload_digest=r.payload_digest),0)),
        json_object('body_dimensions_basis',json_extract(CAST(pc.bytes AS TEXT),'$.body_dimensions_basis'),
            'density_class_basis',json_extract(CAST(pc.bytes AS TEXT),'$.density_class_basis'),
            'density_class',json_extract(CAST(pc.bytes AS TEXT),'$.density_class'),
            'body_dimensions',json_extract(CAST(pc.bytes AS TEXT),'$.body_dimensions'))) AS courtyard_state
    FROM revisions r JOIN assets a USING(asset_uuid)
    JOIN content c ON c.digest=r.payload_digest
    LEFT JOIN dependencies d ON d.owner_revision=r.revision_digest AND d.slot=json_array('package') AND d.role='package'
    LEFT JOIN revisions pr ON pr.asset_uuid=d.target_asset AND pr.revision_digest=d.target_revision
    LEFT JOIN content pc ON pc.digest=pr.payload_digest WHERE a.kind='footprint'");

fn with_origin(source: &str, has_triage: bool) -> String {
    if has_triage {
        format!(
            "SELECT f.*,coalesce(t.state,'pending') AS origin_status,t.basis AS origin_basis
            FROM ({source}) f LEFT JOIN asset_triage t ON t.asset_uuid=f.asset_uuid
            AND t.revision_digest=f.revision_digest AND t.criterion='origin'"
        )
    } else {
        format!("SELECT f.*,'pending' AS origin_status,NULL AS origin_basis FROM ({source}) f")
    }
}

/// SQLite lower() only handles ASCII. Apply the same Unicode mapping to the
/// authored vocabulary and to the query terms, without modifying stored text.
pub(super) fn register_search(conn: &Connection) -> Result<(), EngineError> {
    super::courtyard_migration::register(conn)?;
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
    conn.create_scalar_function(
        "datum_courtyard_state",
        3,
        FunctionFlags::SQLITE_UTF8
            | FunctionFlags::SQLITE_DETERMINISTIC
            | FunctionFlags::SQLITE_INNOCUOUS,
        |ctx| {
            let declared = ctx
                .get::<Option<String>>(0)?
                .map(|v| {
                    serde_json::from_value::<crate::pool::courtyard::CourtyardState>(Value::String(
                        v,
                    ))
                })
                .transpose()
                .map_err(|e| rusqlite::Error::UserFunctionError(Box::new(e)))?;
            let definition = crate::pool::courtyard::CourtyardDefinition {
                courtyard_state: declared,
                ..Default::default()
            };
            let package = serde_json::from_str(ctx.get_raw(2).as_str()?)
                .map_err(|e| rusqlite::Error::UserFunctionError(Box::new(e)))?;
            Ok(definition.state(ctx.get(1)?, &package).as_str())
        },
    )?;
    Ok(())
}

fn has_projection(conn: &Connection) -> Result<bool, EngineError> {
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
    if objects == 2 {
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
    }
    Ok(objects == 2)
}

/// Text discovery needs no package geometry or legacy courtyard conversion.
pub(super) fn discovery_source(conn: &Connection) -> Result<String, EngineError> {
    if has_projection(conn)? {
        return Ok("footprint_meta".to_owned());
    }
    Ok(concat!(
        "(",
        discovery_columns!(),
        " FROM revisions r JOIN assets a USING(asset_uuid)
        JOIN content c ON c.digest=r.payload_digest WHERE a.kind='footprint')"
    )
    .into())
}

/// Stores with the earlier discovery-only layout stay readable until maintenance
/// installs the physical fields and their indexes.
pub(super) fn physical_source(conn: &Connection) -> Result<String, EngineError> {
    if !has_projection(conn)? || !has_origin_columns(conn)? || !conn.query_row("SELECT EXISTS(SELECT 1 FROM pragma_table_info('footprint_meta') WHERE name='courtyard_state')",[],|r|r.get::<_,bool>(0))? {
        super::courtyard_migration::ensure_read_view(conn)?;
        return Ok(format!(
            "({})",
            with_origin(SOURCE, super::triage::exists(conn)?)
        ));
    }
    let hooks:i64=conn.query_row("SELECT count(*) FROM sqlite_schema WHERE type='trigger' AND name IN
        ('project_footprint_package','project_origin_insert','project_origin_update','project_origin_delete')",[],|r|r.get(0))?;
    if hooks != 4 {
        return Err(refusal(
            "footprint projection incomplete; refresh search metadata",
        ));
    }
    Ok("footprint_meta".to_owned())
}

pub(super) fn has_origin_columns(conn: &Connection) -> Result<bool, EngineError> {
    Ok(conn.query_row("SELECT EXISTS(SELECT 1 FROM pragma_table_info('footprint_meta') WHERE name='origin_status')",[],|r|r.get(0))?)
}

/// Runs inside the native writer's transaction, including for explicit maintenance
/// of schema-2 stores created before this projection was introduced.
pub(super) fn rebuild(conn: &Connection) -> Result<(), EngineError> {
    super::triage::install(conn)?;
    super::courtyard_migration::install(conn, false)?;
    let all = with_origin(SOURCE, true);
    let one = with_origin(
        &format!(
            "{SOURCE} AND r.asset_uuid=NEW.asset_uuid AND r.revision_digest=NEW.revision_digest"
        ),
        true,
    );
    let update_origin = "UPDATE footprint_meta SET origin_status=NEW.state,origin_basis=NEW.basis
                    WHERE asset_uuid=NEW.asset_uuid AND revision_digest=NEW.revision_digest;";
    let new_row = "SELECT NEW.asset_uuid,NEW.revision_digest,NEW.name,NEW.library_family,
            NEW.description,NEW.tags,NEW.pad_count,NEW.package_family,NEW.package_code,NEW.mounting_technology,NEW.courtyard_state,NEW.origin_status,NEW.origin_basis";
    let differs = format!("EXISTS({new_row} EXCEPT {one})");
    conn.execute_batch(&format!(
        "
        DROP TRIGGER IF EXISTS project_native_footprint;
        DROP TRIGGER IF EXISTS project_footprint_package;
        DROP TRIGGER IF EXISTS project_origin_insert;
        DROP TRIGGER IF EXISTS project_origin_update;
        DROP TRIGGER IF EXISTS project_origin_delete;
        DROP TABLE IF EXISTS footprint_meta;
        CREATE TABLE footprint_meta(
            asset_uuid TEXT NOT NULL,revision_digest TEXT NOT NULL,
            name TEXT,library_family TEXT,description TEXT,tags TEXT NOT NULL,
            pad_count INTEGER NOT NULL CHECK(pad_count>=0),
            package_family TEXT, package_code TEXT,
            mounting_technology TEXT CHECK(mounting_technology IN ('smd','through_hole','mixed','non_component')),
            courtyard_state TEXT NOT NULL CHECK(courtyard_state IN ('waived','unresolved','derived_verified','inherited')),
            origin_status TEXT NOT NULL,origin_basis TEXT,
            PRIMARY KEY(asset_uuid,revision_digest),
            FOREIGN KEY(asset_uuid,revision_digest) REFERENCES revisions(asset_uuid,revision_digest)
        ) WITHOUT ROWID;
        CREATE TABLE IF NOT EXISTS footprint_projection_state(
            singleton INTEGER PRIMARY KEY CHECK(singleton=1), valid INTEGER NOT NULL);
        CREATE INDEX footprint_mounting_pads ON footprint_meta(mounting_technology,pad_count);
        CREATE INDEX footprint_family_code ON footprint_meta(package_family,package_code);
        CREATE INDEX footprint_prefix ON footprint_meta(name COLLATE NOCASE);
        -- During installation content can be a logical view over packed bytes.
        -- The initial SELECT must resolve that view on this connection. Durable
        -- writer triggers apply to subsequent mutations on uncompressed stores.
        INSERT INTO footprint_meta {all};
        INSERT OR REPLACE INTO footprint_projection_state VALUES(1,1);
        CREATE TRIGGER validate_footprint_insert BEFORE INSERT ON footprint_meta WHEN {differs}
        BEGIN SELECT RAISE(ABORT,'footprint projection differs from native revision'); END;
        CREATE TRIGGER invalidate_footprint_edit AFTER UPDATE ON footprint_meta
        WHEN NEW.asset_uuid!=OLD.asset_uuid OR NEW.revision_digest!=OLD.revision_digest OR {differs}
        BEGIN UPDATE footprint_projection_state SET valid=0; END;
        CREATE TRIGGER invalidate_footprint_delete AFTER DELETE ON footprint_meta
        BEGIN UPDATE footprint_projection_state SET valid=0; END;
        CREATE TRIGGER project_native_footprint AFTER INSERT ON revisions
        WHEN (SELECT kind FROM assets WHERE asset_uuid=NEW.asset_uuid)='footprint' BEGIN
            INSERT INTO footprint_meta {one};
        END;
        CREATE TRIGGER project_footprint_package AFTER INSERT ON dependencies
        WHEN NEW.role='package' AND NEW.slot=json_array('package') BEGIN
            UPDATE footprint_meta SET (package_family,package_code,mounting_technology,courtyard_state)=
                (SELECT package_family,package_code,mounting_technology,courtyard_state FROM ({SOURCE}
                  AND r.revision_digest=NEW.owner_revision))
            WHERE revision_digest=NEW.owner_revision AND asset_uuid=
                (SELECT asset_uuid FROM revisions WHERE revision_digest=NEW.owner_revision);
        END;
        CREATE TRIGGER project_origin_insert AFTER INSERT ON asset_triage WHEN NEW.criterion='origin'
        BEGIN {update_origin} END;
        CREATE TRIGGER project_origin_update AFTER UPDATE ON asset_triage WHEN NEW.criterion='origin'
        BEGIN {update_origin} END;
        CREATE TRIGGER project_origin_delete AFTER DELETE ON asset_triage WHEN OLD.criterion='origin'
        BEGIN UPDATE footprint_meta SET origin_status='pending',origin_basis=NULL
            WHERE asset_uuid=OLD.asset_uuid AND revision_digest=OLD.revision_digest; END;"
    ))?;
    Ok(())
}
