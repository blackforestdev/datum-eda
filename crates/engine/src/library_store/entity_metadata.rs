//! Rebuildable Entity selection facts. Gate swapping requires a shared nonzero group.
use super::*;
use rusqlite::types::Value as Bind;

const SOURCE: &str = "SELECT r.asset_uuid,r.revision_digest,
  json_extract(cast(c.bytes AS text),'$.name') AS name,
  json_extract(cast(c.bytes AS text),'$.prefix') AS refdes_prefix,
  (SELECT count(*) FROM json_each(cast(c.bytes AS text),'$.gates')) AS gate_count,
  EXISTS(SELECT 1 FROM json_each(cast(c.bytes AS text),'$.gates') gate
    WHERE json_extract(gate.value,'$.swap_group')>0
    GROUP BY json_extract(gate.value,'$.swap_group') HAVING count(*)>1) AS has_gate_swap
  FROM revisions r JOIN assets a USING(asset_uuid) JOIN content c ON c.digest=r.payload_digest
  WHERE a.kind='entity'";

pub(super) fn rebuild(conn: &Connection) -> Result<(), EngineError> {
    conn.execute_batch(&format!("CREATE TABLE IF NOT EXISTS entity_meta(
        asset_uuid TEXT NOT NULL,revision_digest TEXT NOT NULL,
        name TEXT NOT NULL,refdes_prefix TEXT NOT NULL,gate_count INTEGER NOT NULL,has_gate_swap INTEGER NOT NULL CHECK(has_gate_swap IN(0,1)),
        PRIMARY KEY(asset_uuid,revision_digest),FOREIGN KEY(asset_uuid,revision_digest) REFERENCES revisions(asset_uuid,revision_digest)
        ) WITHOUT ROWID;
        CREATE INDEX IF NOT EXISTS entity_name ON entity_meta(name COLLATE NOCASE);
        CREATE INDEX IF NOT EXISTS entity_refdes_prefix ON entity_meta(refdes_prefix);
        CREATE INDEX IF NOT EXISTS entity_gate_swap ON entity_meta(has_gate_swap,gate_count);
        DROP TRIGGER IF EXISTS project_native_entity;
        CREATE TRIGGER project_native_entity AFTER INSERT ON revisions
        WHEN (SELECT kind FROM assets WHERE asset_uuid=NEW.asset_uuid)='entity' BEGIN
          INSERT INTO entity_meta {SOURCE} AND r.asset_uuid=NEW.asset_uuid AND r.revision_digest=NEW.revision_digest;
        END;
        DROP TRIGGER IF EXISTS protect_entity_delete;
        DROP TRIGGER IF EXISTS validate_entity_insert;
        CREATE TRIGGER validate_entity_insert BEFORE INSERT ON entity_meta
          WHEN EXISTS(SELECT NEW.asset_uuid,NEW.revision_digest,NEW.name,NEW.refdes_prefix,NEW.gate_count,NEW.has_gate_swap
            EXCEPT {SOURCE} AND r.asset_uuid=NEW.asset_uuid AND r.revision_digest=NEW.revision_digest)
          BEGIN SELECT RAISE(ABORT,'entity projection differs from exact revision'); END;
        DELETE FROM entity_meta;INSERT INTO entity_meta {SOURCE};
        CREATE TRIGGER IF NOT EXISTS protect_entity_edit BEFORE UPDATE ON entity_meta
          BEGIN SELECT RAISE(ABORT,'entity projection is derived'); END;
        CREATE TRIGGER protect_entity_delete BEFORE DELETE ON entity_meta
          BEGIN SELECT RAISE(ABORT,'entity projection is derived'); END;"))?;
    Ok(())
}

pub(super) fn get(conn: &Connection, reference: &AssetRevisionRef) -> Result<Value, EngineError> {
    super::revision_metadata::get(conn, reference, "entity_meta", SOURCE, OBJECT)
}

const OBJECT: &str = "json_object('name',name,'refdes_prefix',refdes_prefix,'gate_count',gate_count,'has_gate_swap',json(CASE has_gate_swap WHEN 1 THEN 'true' ELSE 'false' END))";

fn selected_source(conn: &Connection) -> Result<String, EngineError> {
    let hooks:usize=conn.query_row("SELECT count(*) FROM sqlite_schema WHERE name IN ('entity_meta','project_native_entity','validate_entity_insert','protect_entity_edit','protect_entity_delete')",[],|r|r.get(0))?;
    match hooks {
        0 => Ok(format!("({SOURCE})")),
        5 => Ok("entity_meta".into()),
        _ => Err(refusal(
            "incomplete entity projection; refresh search metadata",
        )),
    }
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub(super) struct Filter {
    gate_count: Option<u32>,
    has_gate_swap: Option<bool>,
    refdes_prefix: Option<String>,
}
impl super::electrical_query::ElectricalFilter for Filter {
    const KIND: &'static str = "entity";
    fn object() -> std::borrow::Cow<'static, str> {
        OBJECT.into()
    }
    fn source(conn: &Connection) -> Result<String, EngineError> {
        selected_source(conn)
    }
    fn bindings(self) -> Vec<(&'static str, Bind)> {
        [
            (
                "gate_count",
                self.gate_count.map(|v| Bind::Integer(i64::from(v))),
            ),
            (
                "has_gate_swap",
                self.has_gate_swap.map(|v| Bind::Integer(i64::from(v))),
            ),
            ("refdes_prefix", self.refdes_prefix.map(Bind::Text)),
        ]
        .into_iter()
        .filter_map(|(n, v)| v.map(|v| (n, v)))
        .collect()
    }
}
