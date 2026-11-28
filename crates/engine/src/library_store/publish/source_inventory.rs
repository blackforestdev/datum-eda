//! Preserve refusal metadata and the source identities superseded by shipped revisions.
use super::*;
use rusqlite::OptionalExtension;

#[derive(Clone, Copy)]
pub(in crate::library_store) enum Inventory {
    Legacy,
    Compact,
    Shipped,
}

impl Inventory {
    pub(in crate::library_store) fn read(conn: &Connection) -> Result<Option<Self>, EngineError> {
        let shipped = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='release_superseded_sources')",
            [],
            |row| row.get::<_, bool>(0),
        )?;
        if shipped {
            return Ok(Some(Self::Shipped));
        }
        if migration::receipt::exists(conn)? {
            return Ok(Some(Self::Compact));
        }
        let legacy: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='migration_job')",
            [],
            |row| row.get(0),
        )?;
        if legacy
            && conn
                .query_row(
                    "SELECT phase FROM migration_job WHERE singleton=1",
                    [],
                    |row| row.get::<_, String>(0),
                )
                .optional()?
                .as_deref()
                == Some("complete")
            && generation(conn)? > 0
        {
            return Ok(Some(Self::Legacy));
        }
        Ok(None)
    }

    pub(in crate::library_store) fn refusals(self) -> &'static str {
        match self {
            Self::Legacy => {
                "(SELECT entry,refusal FROM migration_inventory WHERE status='refused')"
            }
            Self::Compact | Self::Shipped => "source_refusals",
        }
    }

    // Publication pins one exact shipped revision at a time. Workspace search uses
    // the same identity derivation across all selected footprints in a single query.
    fn keys(self, one_revision: bool) -> String {
        let pin = if one_revision {
            " AND h.asset_uuid=?1 AND h.revision_digest=?2"
        } else {
            ""
        };
        if matches!(self, Self::Shipped) {
            return format!(
                "SELECT locator,fingerprint FROM release_superseded_sources
                JOIN workspace_heads h USING(asset_uuid,revision_digest) WHERE 1=1{pin}"
            );
        }
        format!("WITH RECURSIVE lineage(asset_uuid,revision_digest) AS (
            SELECT h.asset_uuid,h.revision_digest FROM workspace_heads h JOIN assets a USING(asset_uuid)
            WHERE a.kind='footprint' AND h.generation>1{pin}
            UNION SELECT l.asset_uuid,p.parent_revision FROM lineage l JOIN revision_parents p
                ON p.owner_revision=l.revision_digest AND p.parent_asset=l.asset_uuid)
            SELECT DISTINCT json_extract(source.value,'$.locator') AS locator,
                json_extract(source.value,'$.retained_blob') AS fingerprint
            FROM lineage l CROSS JOIN revisions r ON r.revision_digest=l.revision_digest AND r.asset_uuid=l.asset_uuid
            JOIN records p ON p.digest=r.provenance_digest JOIN content c ON c.digest=p.raw_content_digest,
                json_each(c.bytes,'$.sources') source
            WHERE json_extract(c.bytes,'$.origin_kind')='migration'
                AND json_type(source.value,'$.locator')='text'
                AND json_type(source.value,'$.retained_blob')='text'")
    }

    pub(in crate::library_store) fn picker_keys(self) -> String {
        format!(
            "SELECT json_array(locator,fingerprint) FROM ({})",
            self.keys(false)
        )
    }
}

pub(super) fn copy<'a>(
    src: &Connection,
    dst: &Connection,
    footprints: impl Iterator<Item = &'a AssetRevisionRef>,
) -> Result<(), EngineError> {
    let Some(inventory) = Inventory::read(src)? else {
        return Ok(());
    };
    dst.execute_batch("CREATE TABLE source_refusals(entry TEXT NOT NULL,refusal TEXT);
        CREATE TABLE release_superseded_sources(asset_uuid TEXT NOT NULL,revision_digest TEXT NOT NULL,
            locator TEXT NOT NULL,fingerprint TEXT NOT NULL,
            PRIMARY KEY(asset_uuid,revision_digest,locator,fingerprint),
            FOREIGN KEY(asset_uuid,revision_digest) REFERENCES revisions(asset_uuid,revision_digest));")?;
    // A legacy entry can contain importer details. Copy only the picker fields.
    let mut refused = src.prepare(&format!("SELECT json_object(
        'kind',json_extract(entry,'$.kind'),'name',json_extract(entry,'$.name'),
        'source_key',json_extract(entry,'$.source_key'),'source_kind',json_extract(entry,'$.source_kind'),
        'locator',json_extract(entry,'$.locator'),'source_fingerprint',json_extract(entry,'$.source_fingerprint')),refusal
        FROM {}", inventory.refusals()))?;
    let mut insert = dst.prepare("INSERT INTO source_refusals VALUES(?1,?2)")?;
    let mut rows = refused.query([])?;
    while let Some(row) = rows.next()? {
        insert.execute(params![
            row.get::<_, String>(0)?,
            row.get::<_, Option<String>>(1)?
        ])?;
    }
    let mut keys = src.prepare(&inventory.keys(true))?;
    let mut insert_key =
        dst.prepare("INSERT INTO release_superseded_sources VALUES(?1,?2,?3,?4)")?;
    for reference in footprints {
        let id = reference.asset_id.to_string();
        let digest = reference.revision_id.as_str();
        let mut rows = keys.query(params![id, digest])?;
        while let Some(row) = rows.next()? {
            insert_key.execute(params![
                id,
                digest,
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?
            ])?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_source_keys_bind_locator_and_fingerprint_to_the_shipped_revision() {
        let src = Connection::open_in_memory().unwrap();
        src.execute_batch("CREATE TABLE cutover_receipt(singleton INTEGER PRIMARY KEY);
            CREATE TABLE source_refusals(entry TEXT,refusal TEXT);
            CREATE TABLE workspace_heads(asset_uuid TEXT,revision_digest TEXT,generation INTEGER);
            CREATE TABLE assets(asset_uuid TEXT,kind TEXT);
            CREATE TABLE revisions(asset_uuid TEXT,revision_digest TEXT,provenance_digest TEXT);
            CREATE TABLE revision_parents(owner_revision TEXT,parent_asset TEXT,parent_revision TEXT);
            CREATE TABLE records(digest TEXT,raw_content_digest TEXT);
            CREATE TABLE content(digest TEXT,bytes TEXT);").unwrap();
        let reference = AssetRevisionRef {
            asset_id: Uuid::new_v4(),
            revision_id: AssetDigest::parse(format!("sha256:{}", "a".repeat(64))).unwrap(),
        };
        let id = reference.asset_id.to_string();
        let rev = reference.revision_id.as_str();
        src.execute("INSERT INTO assets VALUES(?1,'footprint')", [&id])
            .unwrap();
        src.execute(
            "INSERT INTO workspace_heads VALUES(?1,?2,2)",
            params![id, rev],
        )
        .unwrap();
        src.execute(
            "INSERT INTO revision_parents VALUES(?1,?2,'parent')",
            params![rev, id],
        )
        .unwrap();
        src.execute(
            "INSERT INTO revisions VALUES(?1,'parent','provenance')",
            [&id],
        )
        .unwrap();
        src.execute_batch(r#"INSERT INTO records VALUES('provenance','record');
            INSERT INTO content VALUES('record','{"origin_kind":"migration","sources":[{"locator":"same","retained_blob":"repaired"}]}');"#).unwrap();
        for (locator, fingerprint) in [
            ("same", "repaired"),
            ("same", "still-refused"),
            ("different", "repaired"),
        ] {
            let entry = json!({"kind":"footprint","name":"part","source_kind":"installed_footprints",
                "source_key":locator,"locator":locator,"source_fingerprint":fingerprint,"source_bytes":"must not ship"});
            src.execute(
                "INSERT INTO source_refusals VALUES(?1,'unavailable')",
                [entry.to_string()],
            )
            .unwrap();
        }
        let dst = Connection::open_in_memory().unwrap();
        dst.execute_batch("CREATE TABLE workspace_heads(asset_uuid TEXT,revision_digest TEXT,generation INTEGER);
            CREATE TABLE revisions(asset_uuid TEXT,revision_digest TEXT,PRIMARY KEY(asset_uuid,revision_digest));").unwrap();
        dst.execute("INSERT INTO revisions VALUES(?1,?2)", params![id, rev])
            .unwrap();
        dst.execute(
            "INSERT INTO workspace_heads VALUES(?1,?2,1)",
            params![id, rev],
        )
        .unwrap();
        copy(&src, &dst, std::iter::once(&reference)).unwrap();
        let inventory = Inventory::read(&dst).unwrap().unwrap();
        let query = format!("SELECT json_extract(entry,'$.locator'),json_extract(entry,'$.source_fingerprint')
            FROM source_refusals WHERE json_array(json_extract(entry,'$.locator'),json_extract(entry,'$.source_fingerprint'))
                NOT IN ({}) ORDER BY 1",inventory.picker_keys());
        let visible = |db: &Connection| {
            db.prepare(&query)
                .unwrap()
                .query_map([], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                })
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap()
        };
        assert_eq!(
            visible(&dst),
            vec![
                ("different".to_string(), "repaired".to_string()),
                ("same".to_string(), "still-refused".to_string())
            ]
        );
        assert_eq!(dst.query_row("SELECT count(*) FROM source_refusals WHERE json_type(entry,'$.source_bytes') IS NOT NULL",[],|r|r.get::<_,u64>(0)).unwrap(),0);
        dst.execute("UPDATE workspace_heads SET revision_digest='other'", [])
            .unwrap();
        assert_eq!(visible(&dst).len(), 3);
    }
}
