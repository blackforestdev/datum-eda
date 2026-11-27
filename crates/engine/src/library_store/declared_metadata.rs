//! Exact-revision selection columns for declared native asset kinds.
use super::*;
use crate::substrate::library_asset_resolver::LibraryAssetLimits;
use rusqlite::types::Value as Bind;
use std::collections::BTreeMap;

pub(super) type Filter = BTreeMap<String, String>;

/// Names and domains are product declarations. Request strings never enter SQL.
struct Column {
    name: &'static str,
    choices: &'static [&'static str],
}

pub(super) struct Declaration {
    kind: &'static str,
    columns: &'static [Column],
}

const SURFACES: &[Column] = &[
    Column {
        name: "target_surface",
        choices: &["silkscreen", "copper", "mask", "paste", "documentation"],
    },
    Column {
        name: "placement_context",
        choices: &["board", "sheet"],
    },
];

const DECLARATIONS: &[Declaration] = &[
    Declaration {
        kind: "graphic",
        columns: SURFACES,
    },
    Declaration {
        kind: "sheet_frame",
        columns: SURFACES,
    },
];

pub(super) fn lookup(kind: &str) -> Option<&'static Declaration> {
    DECLARATIONS.iter().find(|entry| entry.kind == kind)
}

impl Declaration {
    fn table(&self) -> String {
        format!("{}_meta", self.kind)
    }

    fn source(&self) -> String {
        let fields = std::iter::once("name")
            .chain(self.columns.iter().map(|c| c.name))
            .map(|key| format!("json_extract(CAST(c.bytes AS TEXT),'$.{key}') AS {key}"))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "SELECT r.asset_uuid,r.revision_digest,{fields} FROM revisions r JOIN assets a USING(asset_uuid) JOIN content c ON c.digest=r.payload_digest WHERE a.kind='{}'",
            self.kind
        )
    }

    fn object(&self) -> String {
        let fields = std::iter::once("name")
            .chain(self.columns.iter().map(|c| c.name))
            .map(|key| format!("'{key}',{key}"))
            .collect::<Vec<_>>()
            .join(",");
        format!("json_object({fields})")
    }

    fn query_source(
        &self,
        conn: &Connection,
        limits: LibraryAssetLimits,
    ) -> Result<String, EngineError> {
        let table = self.table();
        let kind = self.kind;
        let state = format!("{table}_state");
        let installed: usize = conn.query_row(
            "SELECT count(*) FROM sqlite_schema WHERE type='table' AND name IN (?1,?2)",
            [&table, &state],
            |row| row.get(0),
        )?;
        if installed == 0 {
            // The logical content view decodes packed bytes on access. Admit
            // lengths from its header and check the physical BLOB independently.
            let (largest, total, invalid): (usize, usize, bool) = conn.query_row(
                "SELECT coalesce(max(c.byte_length),0), coalesce(sum(c.byte_length),0),
                 coalesce(max(length(raw.bytes)>c.byte_length),0) FROM revisions r
                 JOIN assets a USING(asset_uuid) JOIN content c ON c.digest=r.payload_digest
                 JOIN main.content raw ON raw.digest=c.digest WHERE a.kind=?1",
                [kind],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )?;
            if invalid || largest > limits.blob_bytes || total > limits.total_bytes {
                return Err(refusal(
                    "Legacy selection exceeds host payload budget; refresh search metadata",
                ));
            }
            return Ok(format!("({})", self.source()));
        }
        if installed == 2 {
            let valid:bool = conn.query_row(&format!("SELECT EXISTS(SELECT 1 FROM {state} WHERE singleton=1 AND valid=1)
                AND (SELECT count(*) FROM sqlite_schema WHERE type='trigger' AND name IN
                ('project_native_{kind}','validate_{kind}_insert','invalidate_{kind}_update','invalidate_{kind}_delete'))=4"),[],|r|r.get(0))?;
            if valid {
                return Ok(table);
            }
        }
        Err(refusal(
            "Incomplete declared metadata; refresh search metadata",
        ))
    }

    pub(super) fn get(
        &self,
        conn: &Connection,
        reference: &AssetRevisionRef,
    ) -> Result<Value, EngineError> {
        super::revision_metadata::get(
            conn,
            reference,
            &self.table(),
            &self.source(),
            &self.object(),
        )
    }

    fn install(&self, conn: &Connection) -> Result<(), EngineError> {
        let table = self.table();
        let kind = self.kind;
        let source = self.source();
        let mut columns = String::new();
        let mut indexes = String::new();
        for column in self.columns {
            let key = column.name;
            let allowed = column
                .choices
                .iter()
                .map(|v| format!("'{v}'"))
                .collect::<Vec<_>>()
                .join(",");
            columns.push_str(&format!(",{key} TEXT NOT NULL CHECK({key} IN ({allowed}))"));
            indexes.push_str(&format!(
                "CREATE INDEX IF NOT EXISTS {table}_{key} ON {table}({key},asset_uuid);"
            ));
        }
        let one = format!(
            "{source} AND r.asset_uuid=NEW.asset_uuid AND r.revision_digest=NEW.revision_digest"
        );
        let new_fields = self
            .columns
            .iter()
            .map(|c| format!(",NEW.{}", c.name))
            .collect::<String>();
        conn.execute_batch(&format!("DROP TRIGGER IF EXISTS project_native_{kind};
            DROP TABLE IF EXISTS {table};
            CREATE TABLE {table}(
            asset_uuid TEXT NOT NULL, revision_digest TEXT NOT NULL, name TEXT NOT NULL {columns},
            PRIMARY KEY(asset_uuid,revision_digest), FOREIGN KEY(asset_uuid,revision_digest) REFERENCES revisions(asset_uuid,revision_digest)) WITHOUT ROWID;
            {indexes}
            CREATE TABLE IF NOT EXISTS {table}_state(singleton INTEGER PRIMARY KEY CHECK(singleton=1), valid INTEGER NOT NULL);
            INSERT OR REPLACE INTO {table}_state VALUES(1,1);
            INSERT INTO {table} {source};
            CREATE TRIGGER validate_{kind}_insert AFTER INSERT ON {table}
            WHEN EXISTS(SELECT NEW.asset_uuid,NEW.revision_digest,NEW.name{new_fields} EXCEPT {one})
            BEGIN UPDATE {table}_state SET valid=0; END;
            CREATE TRIGGER invalidate_{kind}_update AFTER UPDATE ON {table} BEGIN UPDATE {table}_state SET valid=0; END;
            CREATE TRIGGER invalidate_{kind}_delete AFTER DELETE ON {table} BEGIN UPDATE {table}_state SET valid=0; END;
            CREATE TRIGGER project_native_{kind} AFTER INSERT ON revisions
            WHEN (SELECT kind FROM assets WHERE asset_uuid=NEW.asset_uuid)='{kind}' BEGIN
            INSERT INTO {table} {one}; END;"))?;
        Ok(())
    }
}

pub(super) fn rebuild(conn: &Connection) -> Result<(), EngineError> {
    for declaration in DECLARATIONS {
        declaration.install(conn)?;
    }
    Ok(())
}

pub(super) fn query(
    conn: &mut Connection,
    kind: &str,
    page: electrical_query::Page<Filter>,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    let declaration = lookup(kind)
        .ok_or_else(|| refusal("No native selection columns declared for this kind"))?;
    electrical_query::run_page(conn, page, limits, kind, |tx, filter| {
        let source = declaration.query_source(tx, limits)?;
        let mut bindings = Vec::new();
        for (key, value) in filter {
            let column = declaration
                .columns
                .iter()
                .find(|c| c.name == key)
                .ok_or_else(|| refusal("Unknown declared selection column"))?;
            if !column.choices.contains(&value.as_str()) {
                return Err(refusal("Unknown value for declared selection column"));
            }
            bindings.push((column.name, Bind::Text(value)));
        }
        Ok((source, declaration.object(), bindings))
    })
}
