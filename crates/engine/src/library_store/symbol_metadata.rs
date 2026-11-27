//! The symbol's descriptive properties remain independently searchable after reopen.
use super::*;
use rusqlite::types::Value as Bind;

const DISCOVERY_PROPERTIES: [(&str, &str); 5] = [
    ("description", "Description"),
    ("keywords", "ki_keywords"),
    ("datasheet", "Datasheet"),
    ("footprint_filters", "ki_fp_filters"),
    ("source_footprint_ref", "Footprint"),
];

fn properties(payload: &str, compact: bool) -> String {
    let fields = if compact { "$[6]" } else { "$.fields" };
    DISCOVERY_PROPERTIES.iter().enumerate().map(|(i,(column,key))| {
        let path = if compact { format!("$[{}]", i+1) } else { format!("$.{column}") };
        format!("coalesce(nullif(json_extract({payload},'{path}'),''),
        (SELECT json_extract(f.value,'$.value') FROM json_each({payload},'{fields}') f
         WHERE json_extract(f.value,'$.key')='{key}' AND nullif(json_extract(f.value,'$.value'),'') IS NOT NULL ORDER BY f.key LIMIT 1)) AS {column}")
    }).collect::<Vec<_>>().join(",")
}

fn source() -> String {
    format!("SELECT r.asset_uuid,r.revision_digest,
      json_extract(cast(c.bytes AS text),'$.name') AS name,
      json_extract(cast(c.bytes AS text),'$.unit') AS unit_ref,
      json_extract(cast(c.bytes AS text),'$.standard_conformance') AS standard_conformance,
      coalesce(json_array_length(cast(c.bytes AS text),'$.pin_anchors'),0) AS pin_count,
      CASE json_type(cast(c.bytes AS text),'$.grid_pitch_conformant')
        WHEN 'true' THEN 1 WHEN 'false' THEN 0 END AS grid_pitch_conformant,
      coalesce(json_extract(cast(c.bytes AS text),'$.style_profile_assertions'),'[]') AS style_profile_assertions,
      {}
      FROM revisions r JOIN assets a USING(asset_uuid) JOIN content c ON c.digest=r.payload_digest
      WHERE a.kind='symbol'",
      properties("cast(c.bytes AS text)", false))
}

const OBJECT:&str="json_object('name',name,'unit_ref',unit_ref,'standard_conformance',standard_conformance,
    'pin_count',pin_count,'grid_pitch_conformant',json(CASE grid_pitch_conformant WHEN 1 THEN 'true' WHEN 0 THEN 'false' END),
    'style_profile_assertions',json(style_profile_assertions),'description',description,'keywords',keywords,
    'datasheet',datasheet,'footprint_filters',footprint_filters,'source_footprint_ref',source_footprint_ref)";

pub(super) fn rebuild(conn: &Connection) -> Result<(), EngineError> {
    let source = source();
    conn.execute_batch(&format!("CREATE TABLE IF NOT EXISTS symbol_meta(
        asset_uuid TEXT NOT NULL,revision_digest TEXT NOT NULL,name TEXT NOT NULL,unit_ref TEXT NOT NULL,
        standard_conformance TEXT,pin_count INTEGER NOT NULL,grid_pitch_conformant INTEGER,
        style_profile_assertions TEXT NOT NULL,description TEXT,keywords TEXT,datasheet TEXT,
        footprint_filters TEXT,source_footprint_ref TEXT, PRIMARY KEY(asset_uuid,revision_digest),
        FOREIGN KEY(asset_uuid,revision_digest) REFERENCES revisions(asset_uuid,revision_digest)) WITHOUT ROWID;
        CREATE INDEX IF NOT EXISTS symbol_name ON symbol_meta(name COLLATE NOCASE);
        CREATE INDEX IF NOT EXISTS symbol_datasheet ON symbol_meta(datasheet);
        CREATE INDEX IF NOT EXISTS symbol_unit ON symbol_meta(unit_ref);
        DROP TRIGGER IF EXISTS project_native_symbol;
        CREATE TRIGGER project_native_symbol AFTER INSERT ON revisions
        WHEN (SELECT kind FROM assets WHERE asset_uuid=NEW.asset_uuid)='symbol' BEGIN
          INSERT INTO symbol_meta {source} AND r.asset_uuid=NEW.asset_uuid AND r.revision_digest=NEW.revision_digest;
        END;
        DROP TRIGGER IF EXISTS protect_symbol_delete;
        DELETE FROM symbol_meta; INSERT INTO symbol_meta {source};
        CREATE TRIGGER IF NOT EXISTS protect_symbol_edit BEFORE UPDATE ON symbol_meta
        BEGIN SELECT RAISE(ABORT,'symbol projection is derived'); END;
        CREATE TRIGGER protect_symbol_delete BEFORE DELETE ON symbol_meta
        BEGIN SELECT RAISE(ABORT,'symbol projection is derived'); END;
        CREATE TRIGGER IF NOT EXISTS validate_symbol_insert BEFORE INSERT ON symbol_meta
        WHEN EXISTS(SELECT NEW.asset_uuid,NEW.revision_digest,NEW.name,NEW.unit_ref,NEW.standard_conformance,
            NEW.pin_count,NEW.grid_pitch_conformant,NEW.style_profile_assertions,NEW.description,NEW.keywords,
            NEW.datasheet,NEW.footprint_filters,NEW.source_footprint_ref EXCEPT {source}
            AND r.asset_uuid=NEW.asset_uuid AND r.revision_digest=NEW.revision_digest)
        BEGIN SELECT RAISE(ABORT,'symbol projection requires exact revision'); END;"))?;
    Ok(())
}

pub(super) fn selected_source(conn: &Connection) -> Result<String, EngineError> {
    let hooks:usize=conn.query_row("SELECT count(*) FROM sqlite_schema WHERE name IN
        ('symbol_meta','project_native_symbol','validate_symbol_insert','protect_symbol_edit','protect_symbol_delete')",[],|r|r.get(0))?;
    match hooks {
        0 => Ok(format!("({})", source())),
        5 => Ok("symbol_meta".into()),
        _ => Err(refusal(
            "incomplete symbol projection; refresh search metadata",
        )),
    }
}

/// Legacy stores lack the typed projection. Parse each visible payload once,
/// retaining only the small descriptive fields while resolving legacy keys.
pub(super) fn picker_source(conn: &Connection) -> Result<String, EngineError> {
    let selected = selected_source(conn)?;
    if selected == "symbol_meta" {
        return Ok(selected);
    }
    let paths = DISCOVERY_PROPERTIES
        .iter()
        .map(|(column, _)| format!("'$.{column}'"))
        .collect::<Vec<_>>()
        .join(",");
    let heads = super::retirement::VISIBLE_HEADS;
    Ok(format!("(WITH compact AS MATERIALIZED (
        SELECT h.asset_uuid,h.revision_digest,jsonb_extract(CAST(c.bytes AS TEXT),
            '$.name',{paths},'$.fields') AS meta
        FROM assets a JOIN {heads} h USING(asset_uuid)
        JOIN revisions r USING(asset_uuid,revision_digest) JOIN content c ON c.digest=r.payload_digest
        WHERE a.kind='symbol')
        SELECT asset_uuid,revision_digest,json_extract(meta,'$[0]') AS name,{}
        FROM compact)", properties("meta",true)))
}

pub(super) fn get(conn: &Connection, reference: &AssetRevisionRef) -> Result<Value, EngineError> {
    super::revision_metadata::get(conn, reference, "symbol_meta", &source(), OBJECT)
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub(super) struct Filter {
    datasheet: Option<String>,
    keywords: Option<String>,
    footprint_filters: Option<String>,
    source_footprint_ref: Option<String>,
    unit_ref: Option<Uuid>,
    pin_count: Option<u32>,
    standard_conformance: Option<String>,
    grid_pitch_conformant: Option<bool>,
}
impl super::electrical_query::ElectricalFilter for Filter {
    const KIND: &'static str = "symbol";
    fn object() -> std::borrow::Cow<'static, str> {
        OBJECT.into()
    }
    fn source(conn: &Connection) -> Result<String, EngineError> {
        selected_source(conn)
    }
    fn bindings(self) -> Vec<(&'static str, Bind)> {
        [
            ("datasheet", self.datasheet.map(Bind::Text)),
            ("keywords", self.keywords.map(Bind::Text)),
            ("footprint_filters", self.footprint_filters.map(Bind::Text)),
            (
                "source_footprint_ref",
                self.source_footprint_ref.map(Bind::Text),
            ),
            ("unit_ref", self.unit_ref.map(|v| Bind::Text(v.to_string()))),
            (
                "pin_count",
                self.pin_count.map(|v| Bind::Integer(i64::from(v))),
            ),
            (
                "standard_conformance",
                self.standard_conformance.map(Bind::Text),
            ),
            (
                "grid_pitch_conformant",
                self.grid_pitch_conformant
                    .map(|v| Bind::Integer(i64::from(v))),
            ),
        ]
        .into_iter()
        .filter_map(|(n, v)| v.map(|v| (n, v)))
        .collect()
    }
}
