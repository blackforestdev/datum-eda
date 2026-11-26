//! Package selection fields derived from one retained native package revision.
use super::*;

const SOURCE: &str = "SELECT r.asset_uuid,r.revision_digest,
    json_extract(cast(c.bytes AS text),'$.name') AS name,
    json_extract(cast(c.bytes AS text),'$.package_family') AS package_family,
    json_extract(cast(c.bytes AS text),'$.package_code') AS package_code,
    json_extract(cast(c.bytes AS text),'$.body_dimensions.x_nm') AS body_length_nm,
    json_extract(cast(c.bytes AS text),'$.body_dimensions.y_nm') AS body_width_nm,
    coalesce(json_extract(cast(c.bytes AS text),'$.body_dimensions.z_nm'),
             json_extract(cast(c.bytes AS text),'$.body_height_nm')) AS body_height_nm,
    (SELECT count(*) FROM json_each(cast(c.bytes AS text),'$.terminals')) AS terminal_count,
    CASE WHEN json_type(cast(c.bytes AS text),'$.pitch_nm')='integer'
         AND typeof(json_extract(cast(c.bytes AS text),'$.pitch_nm'))='integer'
         THEN json_extract(cast(c.bytes AS text),'$.pitch_nm') END AS pitch_nm,
    CASE WHEN json_extract(cast(c.bytes AS text),'$.mounting_type') IN
        ('smd','through_hole','mixed','non_component')
        THEN json_extract(cast(c.bytes AS text),'$.mounting_type') END AS mounting_technology,
    coalesce(json_array_length(cast(c.bytes AS text),'$.models_3d'),0)>0 AS has_3d_model,
    CASE WHEN json_type(cast(c.bytes AS text),'$.description')='text'
         THEN json_extract(cast(c.bytes AS text),'$.description') END AS description,
    coalesce(json_extract(cast(c.bytes AS text),'$.tags'),'[]') AS tags
    FROM revisions r JOIN assets a USING(asset_uuid) JOIN content c ON c.digest=r.payload_digest
    WHERE a.kind='package'";

pub(super) fn rebuild(conn: &Connection) -> Result<(), EngineError> {
    conn.execute_batch(&format!(
        "CREATE TABLE IF NOT EXISTS package_meta(
         asset_uuid TEXT NOT NULL,revision_digest TEXT NOT NULL,name TEXT,
         package_family TEXT,package_code TEXT,body_length_nm INTEGER,body_width_nm INTEGER,
         body_height_nm INTEGER,terminal_count INTEGER NOT NULL,pitch_nm INTEGER,
         mounting_technology TEXT CHECK(mounting_technology IN ('smd','through_hole','mixed','non_component')),
         has_3d_model INTEGER NOT NULL CHECK(has_3d_model IN (0,1)),description TEXT,tags TEXT NOT NULL,
         PRIMARY KEY(asset_uuid,revision_digest),
         FOREIGN KEY(asset_uuid,revision_digest) REFERENCES revisions(asset_uuid,revision_digest)
         ) WITHOUT ROWID;
         CREATE INDEX IF NOT EXISTS package_name ON package_meta(name COLLATE NOCASE);
         CREATE INDEX IF NOT EXISTS package_family_code ON package_meta(package_family,package_code);
         DROP TRIGGER IF EXISTS project_native_package;
         CREATE TRIGGER project_native_package AFTER INSERT ON revisions
         WHEN (SELECT kind FROM assets WHERE asset_uuid=NEW.asset_uuid)='package' BEGIN
           INSERT INTO package_meta {SOURCE}
           AND r.asset_uuid=NEW.asset_uuid AND r.revision_digest=NEW.revision_digest;
         END;
         DELETE FROM package_meta;
         INSERT INTO package_meta {SOURCE};"
    ))?;
    Ok(())
}

/// Exact reads already resolve the sealed payload. Verify the matching projection
/// against that revision so stale fields cannot be returned as engineering facts.
pub(super) fn get(conn: &Connection, reference: &AssetRevisionRef) -> Result<Value, EngineError> {
    super::revision_metadata::get(conn, reference, "package_meta", SOURCE, OBJECT)
}

const OBJECT: &str = "json_object('name',name,'package_family',package_family,
        'package_code',package_code,'body_length_nm',body_length_nm,'body_width_nm',body_width_nm,
        'body_height_nm',body_height_nm,'terminal_count',terminal_count,'pitch_nm',pitch_nm,
        'mounting_technology',mounting_technology,'has_3d_model',has_3d_model,
        'description',description,'tags',json(tags))";

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub(super) struct Filter {
    package_family: Option<String>,
    package_code: Option<String>,
    mounting_technology: Option<String>,
    pitch_nm: Option<i64>,
    terminal_count: Option<u32>,
    has_3d_model: Option<bool>,
}
impl super::electrical_query::ElectricalFilter for Filter {
    const KIND: &'static str = "package";
    fn object() -> std::borrow::Cow<'static, str> {
        OBJECT.into()
    }
    fn source(conn: &Connection) -> Result<String, EngineError> {
        let current: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='package_meta')",
            [],
            |r| r.get(0),
        )?;
        if current {
            Ok("package_meta".into())
        } else {
            Ok(format!("({SOURCE})"))
        }
    }
    fn bindings(self) -> Vec<(&'static str, rusqlite::types::Value)> {
        use rusqlite::types::Value as Bind;
        [
            ("package_family", self.package_family.map(Bind::Text)),
            ("package_code", self.package_code.map(Bind::Text)),
            (
                "mounting_technology",
                self.mounting_technology.map(Bind::Text),
            ),
            ("pitch_nm", self.pitch_nm.map(Bind::Integer)),
            (
                "terminal_count",
                self.terminal_count.map(|v| Bind::Integer(i64::from(v))),
            ),
            (
                "has_3d_model",
                self.has_3d_model.map(|v| Bind::Integer(i64::from(v))),
            ),
        ]
        .into_iter()
        .filter_map(|(k, v)| v.map(|v| (k, v)))
        .collect()
    }
}
