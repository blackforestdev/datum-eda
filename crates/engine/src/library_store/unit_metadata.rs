//! Logical Unit facts from immutable native revisions, including sparse swap groups.
use super::*;

use rusqlite::types::Value as Bind;

const SOURCE: &str = "SELECT r.asset_uuid,r.revision_digest,
    json_extract(cast(c.bytes AS text),'$.name') AS name,
    (SELECT count(*) FROM json_each(cast(c.bytes AS text),'$.pins')) AS pin_count,
    (SELECT count(DISTINCT json_extract(pin.value,'$.swap_group'))
     FROM json_each(cast(c.bytes AS text),'$.pins') pin
     WHERE json_extract(pin.value,'$.swap_group')>0) AS swap_group_count,
    EXISTS(SELECT 1 FROM json_each(cast(c.bytes AS text),'$.pins') pin
        WHERE json_array_length(pin.value,'$.alternates')>0) AS has_alternate_functions,
    (SELECT json_group_object(direction,n) FROM (
        SELECT coalesce(json_extract(pin.value,'$.electrical_type'),json_extract(pin.value,'$.direction')) AS direction,count(*) AS n
        FROM json_each(cast(c.bytes AS text),'$.pins') pin GROUP BY direction
        ORDER BY direction)) AS electrical_type_histogram
    FROM revisions r JOIN assets a USING(asset_uuid) JOIN content c ON c.digest=r.payload_digest
    WHERE a.kind='unit'";
const OBJECT: &str = "json_object('name',name,'pin_count',pin_count,'swap_group_count',swap_group_count,
    'has_alternate_functions',json(CASE has_alternate_functions WHEN 1 THEN 'true' ELSE 'false' END),
    'electrical_type_histogram',json(electrical_type_histogram))";

pub(super) fn rebuild(conn: &Connection) -> Result<(), EngineError> {
    conn.execute_batch(&format!("DROP TRIGGER IF EXISTS protect_unit_delete;
        CREATE TABLE IF NOT EXISTS unit_meta(asset_uuid TEXT NOT NULL,revision_digest TEXT NOT NULL,
        name TEXT NOT NULL,pin_count INTEGER NOT NULL,swap_group_count INTEGER NOT NULL,
        has_alternate_functions INTEGER NOT NULL CHECK(has_alternate_functions IN (0,1)),
        electrical_type_histogram TEXT NOT NULL,PRIMARY KEY(asset_uuid,revision_digest),
        FOREIGN KEY(asset_uuid,revision_digest) REFERENCES revisions(asset_uuid,revision_digest)) WITHOUT ROWID;
        CREATE INDEX IF NOT EXISTS unit_name ON unit_meta(name COLLATE NOCASE);
        CREATE INDEX IF NOT EXISTS unit_swap_groups ON unit_meta(swap_group_count);
        CREATE INDEX IF NOT EXISTS unit_alternates ON unit_meta(has_alternate_functions);
        CREATE INDEX IF NOT EXISTS unit_pin_count ON unit_meta(pin_count);
        DROP TRIGGER IF EXISTS project_native_unit;
        CREATE TRIGGER project_native_unit AFTER INSERT ON revisions
        WHEN (SELECT kind FROM assets WHERE asset_uuid=NEW.asset_uuid)='unit' BEGIN
           INSERT INTO unit_meta {SOURCE} AND r.asset_uuid=NEW.asset_uuid AND r.revision_digest=NEW.revision_digest;
        END;
        CREATE TRIGGER IF NOT EXISTS validate_unit_insert BEFORE INSERT ON unit_meta
        WHEN EXISTS(SELECT NEW.asset_uuid,NEW.revision_digest,NEW.name,NEW.pin_count,NEW.swap_group_count,
            NEW.has_alternate_functions,NEW.electrical_type_histogram EXCEPT {SOURCE}
            AND r.asset_uuid=NEW.asset_uuid AND r.revision_digest=NEW.revision_digest)
        BEGIN SELECT RAISE(ABORT,'unit projection requires exact revision'); END;
        DELETE FROM unit_meta; INSERT INTO unit_meta {SOURCE};
        CREATE TRIGGER IF NOT EXISTS protect_unit_edit BEFORE UPDATE ON unit_meta
        BEGIN SELECT RAISE(ABORT,'unit projection is derived'); END;
        CREATE TRIGGER protect_unit_delete BEFORE DELETE ON unit_meta
        BEGIN SELECT RAISE(ABORT,'unit projection is derived'); END;"))?;
    Ok(())
}

pub(super) fn get(conn: &Connection, reference: &AssetRevisionRef) -> Result<Value, EngineError> {
    super::revision_metadata::get(conn, reference, "unit_meta", SOURCE, OBJECT)
}

fn selected_source(conn: &Connection) -> Result<String, EngineError> {
    let hooks:usize=conn.query_row("SELECT count(*) FROM sqlite_schema WHERE name IN ('unit_meta','project_native_unit','validate_unit_insert','protect_unit_edit','protect_unit_delete')",[],|r|r.get(0))?;
    match hooks {
        0 => Ok(format!("({SOURCE})")),
        5 => Ok("unit_meta".into()),
        _ => Err(refusal(
            "incomplete unit projection; refresh search metadata",
        )),
    }
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub(super) struct Filter {
    pin_count: Option<u32>,
    swap_group_count: Option<u32>,
    has_alternate_functions: Option<bool>,
}
impl super::electrical_query::ElectricalFilter for Filter {
    const KIND: &'static str = "unit";
    fn object() -> std::borrow::Cow<'static, str> {
        OBJECT.into()
    }
    fn source(conn: &Connection) -> Result<String, EngineError> {
        selected_source(conn)
    }
    fn bindings(self) -> Vec<(&'static str, Bind)> {
        [
            (
                "pin_count",
                self.pin_count.map(|v| Bind::Integer(i64::from(v))),
            ),
            (
                "swap_group_count",
                self.swap_group_count.map(|v| Bind::Integer(i64::from(v))),
            ),
            (
                "has_alternate_functions",
                self.has_alternate_functions
                    .map(|v| Bind::Integer(i64::from(v))),
            ),
        ]
        .into_iter()
        .filter_map(|(n, v)| v.map(|v| (n, v)))
        .collect()
    }
}
