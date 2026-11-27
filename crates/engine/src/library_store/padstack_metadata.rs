//! Physical filters derived from a particular retained Padstack revision.
use super::*;

/// A span of two signed coordinates fits u64. SQLite INTEGER fits only i64;
/// use decimal text for the upper half, keeping equality and JSON reads exact.
fn extent(axis: &str) -> String {
    format!("(SELECT CASE WHEN lo<0 AND hi>9223372036854775807+lo THEN
        printf('%d%09d',hi/1000000000-lo/1000000000+(hi%1000000000-lo%1000000000)/1000000000,
                         (hi%1000000000-lo%1000000000)%1000000000)
        ELSE hi-lo END FROM (SELECT max(json_extract(value,'$.{axis}')) AS hi,
        min(json_extract(value,'$.{axis}')) AS lo FROM json_each(aperture.value,'$.boundary.vertices')))")
}

pub(super) fn source() -> String {
    format!("SELECT r.asset_uuid,r.revision_digest,
    json_extract(cast(c.bytes AS text),'$.name') AS name,
    aperture.key AS shape_kind,
    json_extract(cast(c.bytes AS text),'$.plated') AS plated,
    CASE WHEN json_type(cast(c.bytes AS text),'$.layer_span.blind')='object'
      THEN json_object('blind',json_object('end_layer',json_extract(cast(c.bytes AS text),'$.layer_span.blind.end_layer'),
            'start_layer',json_extract(cast(c.bytes AS text),'$.layer_span.blind.start_layer')))
      ELSE coalesce(json_extract(cast(c.bytes AS text),'$.layer_span'),'pad_layer') END AS layer_span,
    coalesce(json_extract(cast(c.bytes AS text),'$.drill.slot.diameter_nm'),
             json_extract(cast(c.bytes AS text),'$.drill.round.diameter_nm'),
             json_extract(cast(c.bytes AS text),'$.drill_nm')) AS drill_diameter_nm,
    CASE aperture.key
      WHEN 'circle' THEN json_extract(aperture.value,'$.diameter_nm')
      WHEN 'polygon' THEN {width}
      ELSE json_extract(aperture.value,'$.width_nm') END AS width_nm,
    CASE aperture.key
      WHEN 'circle' THEN json_extract(aperture.value,'$.diameter_nm')
      WHEN 'polygon' THEN {height}
      ELSE json_extract(aperture.value,'$.height_nm') END AS height_nm
    FROM revisions r JOIN assets a USING(asset_uuid) JOIN content c ON c.digest=r.payload_digest
    LEFT JOIN json_each(cast(c.bytes AS text),'$.aperture') aperture ON aperture.type='object'
    WHERE a.kind='padstack'", width=extent("x"),height=extent("y"))
}

pub(super) fn rebuild(conn: &Connection) -> Result<(), EngineError> {
    let source = source();
    let one = format!(
        "{source} AND r.asset_uuid=NEW.asset_uuid AND r.revision_digest=NEW.revision_digest"
    );
    conn.execute_batch(&format!(
        "DROP TRIGGER IF EXISTS project_native_padstack;
         DROP TABLE IF EXISTS padstack_meta;
         CREATE TABLE padstack_meta(
         asset_uuid TEXT NOT NULL,revision_digest TEXT NOT NULL,name TEXT NOT NULL,
         shape_kind TEXT,plated INTEGER CHECK(plated IN (0,1)),layer_span TEXT NOT NULL,
         drill_diameter_nm INTEGER CHECK(drill_diameter_nm IS NULL OR typeof(drill_diameter_nm)='integer'),
         width_nm BLOB CHECK(width_nm IS NULL OR typeof(width_nm) IN ('integer','text')),
         height_nm BLOB CHECK(height_nm IS NULL OR typeof(height_nm) IN ('integer','text')),
         PRIMARY KEY(asset_uuid,revision_digest),
         FOREIGN KEY(asset_uuid,revision_digest) REFERENCES revisions(asset_uuid,revision_digest)
         ) WITHOUT ROWID;
         CREATE INDEX IF NOT EXISTS padstack_name ON padstack_meta(name COLLATE NOCASE);
         CREATE INDEX IF NOT EXISTS padstack_shape_drill ON padstack_meta(shape_kind,drill_diameter_nm);
         CREATE TRIGGER protect_padstack_edit BEFORE UPDATE ON padstack_meta
         BEGIN SELECT RAISE(ABORT,'immutable padstack projection; refresh metadata'); END;
         CREATE TRIGGER protect_padstack_delete BEFORE DELETE ON padstack_meta
         BEGIN SELECT RAISE(ABORT,'immutable padstack projection; refresh metadata'); END;
         CREATE TRIGGER validate_padstack_insert BEFORE INSERT ON padstack_meta
         WHEN EXISTS(SELECT NEW.asset_uuid,NEW.revision_digest,NEW.name,NEW.shape_kind,NEW.plated,
           NEW.layer_span,NEW.drill_diameter_nm,NEW.width_nm,NEW.height_nm EXCEPT {one})
         BEGIN SELECT RAISE(ABORT,'padstack projection differs from exact revision'); END;
         CREATE TRIGGER project_native_padstack AFTER INSERT ON revisions
         WHEN (SELECT kind FROM assets WHERE asset_uuid=NEW.asset_uuid)='padstack' BEGIN
           INSERT INTO padstack_meta {one};
         END;
         INSERT INTO padstack_meta {source};"
    ))?;
    Ok(())
}

pub(super) fn get(conn: &Connection, reference: &AssetRevisionRef) -> Result<Value, EngineError> {
    super::revision_metadata::get(conn, reference, "padstack_meta", &source(), OBJECT)
}

pub(super) const OBJECT: &str = "json_object('name',name,'shape_kind',shape_kind,'plated',
         json(CASE plated WHEN 1 THEN 'true' WHEN 0 THEN 'false' ELSE 'null' END),
         'layer_span',json(CASE WHEN json_valid(layer_span) THEN layer_span ELSE json_quote(layer_span) END),
         'drill_diameter_nm',drill_diameter_nm,'width_nm',json(width_nm),'height_nm',json(height_nm))";
