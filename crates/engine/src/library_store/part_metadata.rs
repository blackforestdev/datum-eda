//! Rebuildable purchasing fields for exact Part revisions.
use super::*;

/// A corroborated identity needs a named issuer and locator, including on
/// rebuilds from legacy content that predates native purchasing validation.
fn confirmed(field: &str, value: &str) -> String {
    let basis = format!("{field}_basis");
    // SQLite trim defaults to ASCII space. Match the Unicode White_Space set
    // used by str::trim when deciding whether the issuer and locator are blank.
    let evidence = |key: &str| {
        format!("json_type({basis},'$.evidence.{key}')='text'
        AND length(trim(json_extract({basis},'$.evidence.{key}'),char(9,10,11,12,13,32,133,160,5760,8192,8193,8194,8195,8196,8197,8198,8199,8200,8201,8202,8232,8233,8239,8287,12288)))>0")
    };
    format!("coalesce(coalesce(json_extract({basis},'$.kind'),json_extract({basis},'$'))='authored'
        OR (json_extract({basis},'$.kind')='corroborated' AND json_extract({basis},'$.evidence.field')='{field}' AND json_type({basis},'$.evidence.value')='text' AND json_extract({basis},'$.evidence.value')={value} AND {issuer} AND {locator}),0)",
        issuer=evidence("issuer"),locator=evidence("locator"))
}
fn accepted_datasheet(value: &str) -> String {
    format!(
        "({} OR coalesce(json_extract(datasheet_basis,'$.kind'),json_extract(datasheet_basis,'$'),'')='derived')",
        confirmed("datasheet", value)
    )
}

/// Sealed revisions retain legacy unverified strings. A typed purchasing
/// identity is populated only when its source supports that assertion.
fn source() -> String {
    format!("SELECT r.asset_uuid,r.revision_digest,
        CASE WHEN {mpn} THEN nullif(raw_mpn,'') END AS mpn,mpn_basis,
        CASE WHEN {manufacturer} THEN nullif(raw_manufacturer,'') END AS manufacturer,manufacturer_basis,
        CASE WHEN {datasheet} THEN nullif(raw_datasheet,'') END AS datasheet,datasheet_basis,
        mpn_candidate,value,description,entity_ref,package_ref,tags,base_part_ref
        FROM (SELECT r.asset_uuid,r.revision_digest,
          p.bytes ->> '$.mpn' AS raw_mpn,p.bytes -> '$.mpn_basis' AS mpn_basis,
          p.bytes ->> '$.manufacturer' AS raw_manufacturer,p.bytes -> '$.manufacturer_basis' AS manufacturer_basis,
          p.bytes ->> '$.datasheet' AS raw_datasheet,p.bytes -> '$.datasheet_basis' AS datasheet_basis,
          p.bytes ->> '$.mpn_candidate' AS mpn_candidate,p.bytes ->> '$.value' AS value,
          p.bytes ->> '$.description' AS description,p.bytes ->> '$.entity' AS entity_ref,
          p.bytes ->> '$.package' AS package_ref,coalesce(p.bytes -> '$.tags','[]') AS tags,
          p.bytes ->> '$.base' AS base_part_ref
          FROM revisions r JOIN assets a USING(asset_uuid)
          JOIN (SELECT digest,cast(bytes AS text) AS bytes FROM content) p ON p.digest=r.payload_digest
          WHERE a.kind='part') r WHERE 1",mpn=confirmed("mpn","raw_mpn"),
          manufacturer=confirmed("manufacturer","raw_manufacturer"),datasheet=accepted_datasheet("raw_datasheet"))
}

pub(super) fn rebuild(conn: &Connection) -> Result<(), EngineError> {
    conn.execute_batch(&format!(
        "CREATE TABLE IF NOT EXISTS part_meta(
        asset_uuid TEXT NOT NULL,revision_digest TEXT NOT NULL,
        mpn TEXT,mpn_basis TEXT,manufacturer TEXT,manufacturer_basis TEXT,
        datasheet TEXT,datasheet_basis TEXT,mpn_candidate TEXT,value TEXT,description TEXT,
        entity_ref TEXT,package_ref TEXT,tags TEXT NOT NULL,base_part_ref TEXT,
        PRIMARY KEY(asset_uuid,revision_digest),
        CHECK(mpn IS NULL OR {mpn}), CHECK(manufacturer IS NULL OR {manufacturer}),
        CHECK(datasheet IS NULL OR {datasheet})
        ) WITHOUT ROWID;
        CREATE INDEX IF NOT EXISTS part_mpn ON part_meta(mpn);
        CREATE INDEX IF NOT EXISTS part_manufacturer ON part_meta(manufacturer);
        DROP TRIGGER IF EXISTS project_native_part;
        CREATE TRIGGER project_native_part AFTER INSERT ON revisions
        WHEN (SELECT kind FROM assets WHERE asset_uuid=NEW.asset_uuid)='part' BEGIN
          INSERT INTO part_meta {source} AND r.asset_uuid=NEW.asset_uuid
          AND r.revision_digest=NEW.revision_digest;
        END;
        DELETE FROM part_meta;
        INSERT INTO part_meta {source};",
        mpn = confirmed("mpn", "mpn"),
        manufacturer = confirmed("manufacturer", "manufacturer"),
        datasheet = accepted_datasheet("datasheet"),
        source = source()
    ))?;
    Ok(())
}

pub(super) fn get(conn: &Connection, reference: &AssetRevisionRef) -> Result<Value, EngineError> {
    let object = format!(
        "json_object('mpn',mpn,'mpn_basis',json(mpn_basis),'manufacturer',manufacturer,
        'manufacturer_basis',json(manufacturer_basis),'datasheet',datasheet,
        'confirmed_datasheet',CASE WHEN {} THEN datasheet END,
        'datasheet_basis',json(datasheet_basis),'mpn_candidate',mpn_candidate,'value',value,
        'description',description,'entity_ref',entity_ref,'package_ref',package_ref,
        'tags',json(tags),'base_part_ref',base_part_ref)",
        confirmed("datasheet", "datasheet")
    );
    super::revision_metadata::get(conn, reference, "part_meta", &source(), &object)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_admission_and_projection_agree_on_corroborating_evidence() {
        let conn = Connection::open_in_memory().unwrap();
        let statement = format!(
            "SELECT {} FROM (SELECT ?1 AS mpn,?2 AS mpn_basis)",
            confirmed("mpn", "mpn")
        );
        for (basis, expected) in [
            (json!("authored"), true),
            (json!("derived"), false),
            (json!("corroborated"), false),
            (
                json!({"kind":"corroborated","evidence":{"issuer":"M","locator":"P","field":"mpn","value":"other"}}),
                false,
            ),
            (
                json!({"kind":"corroborated","evidence":{"issuer":"\u{2003}","locator":"P","field":"mpn","value":"X"}}),
                false,
            ),
            (
                json!({"kind":"corroborated","evidence":{"issuer":"M","locator":"P","field":"mpn","value":"X"}}),
                true,
            ),
        ] {
            let raw = json!({"mpn":"X","mpn_basis":basis});
            assert_eq!(
                super::super::purchasing::validate(None, &raw).is_ok(),
                expected
            );
            let projected: bool = conn
                .query_row(
                    &statement,
                    rusqlite::params!["X", basis.to_string()],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(projected, expected);
        }
    }
}
