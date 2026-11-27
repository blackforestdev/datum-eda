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
fn source(has_triage: bool) -> String {
    let basis = if has_triage {
        "(SELECT basis FROM asset_triage t WHERE t.asset_uuid=r.asset_uuid AND t.revision_digest=r.revision_digest AND t.criterion='qualification')"
    } else {
        "NULL"
    };
    let grade = basis.replace("SELECT basis FROM", "SELECT state FROM");
    let states = "'approved','candidate','disqualified','unqualified','conditional','obsolete','unrecognized'";
    format!("SELECT r.asset_uuid,r.revision_digest,
        CASE WHEN {mpn} THEN nullif(raw_mpn,'') END AS mpn,mpn_basis,
        CASE WHEN {manufacturer} THEN nullif(raw_manufacturer,'') END AS manufacturer,manufacturer_basis,
        CASE WHEN {datasheet} THEN nullif(raw_datasheet,'') END AS datasheet,datasheet_basis,
        mpn_candidate,value,description,entity_ref,package_ref,tags,base_part_ref,
        coalesce(nullif(raw_name,''),CASE WHEN {mpn} THEN nullif(raw_mpn,'') END,value) AS name,CASE WHEN qualification_basis IS NULL THEN
          CASE WHEN authored_state IN ({states}) THEN authored_state ELSE 'unrecognized' END
        WHEN qualification_grade IN ('pending','not_applicable') THEN 'unrecognized'
        WHEN qualification_grade='fail' AND qualification_basis IN ('Approved','Conditional','Nonpreferred') THEN 'unqualified'
        WHEN qualification_basis='Conditional' AND json_type(condition) IS NOT 'object' THEN 'unrecognized'
        ELSE CASE qualification_basis WHEN 'Approved' THEN 'approved' WHEN 'Conditional' THEN 'conditional'
          WHEN 'UnderQualification' THEN 'candidate' WHEN 'Disqualified' THEN 'disqualified'
          WHEN 'Obsolete' THEN 'obsolete' WHEN 'Nonpreferred' THEN 'approved'
          WHEN 'Reference' THEN 'unqualified' WHEN 'QualityHold' THEN 'unqualified'
          WHEN 'Unqualified' THEN 'unqualified' ELSE 'unrecognized' END END AS qualification_state,
        qualification_basis AS qualification_state_basis, preference_rank,
        CASE WHEN qualification_basis='Nonpreferred' THEN 1 ELSE deprecated END AS deprecated_preference,
        CASE WHEN (qualification_grade='pass' AND qualification_basis='Conditional' AND json_type(condition)='object') OR (qualification_basis IS NULL AND authored_state='conditional')
             THEN condition END AS qualification_condition, has_simulation_model,has_node_map,has_pad_map
        FROM (SELECT r.asset_uuid,r.revision_digest,
          coalesce(json_type(p.bytes,'$.simulation')='object',0) AS has_simulation_model,
          coalesce(json_array_length(p.bytes,'$.simulation.positional_map')>0,0) AS has_node_map,
          (json_type(p.bytes,'$.default_pin_pad_map')='text' OR EXISTS(SELECT 1 FROM json_each(p.bytes,'$.pad_map'))) IS TRUE AS has_pad_map,
          p.bytes ->> '$.mpn' AS raw_mpn,p.bytes -> '$.mpn_basis' AS mpn_basis,
          p.bytes ->> '$.manufacturer' AS raw_manufacturer,p.bytes -> '$.manufacturer_basis' AS manufacturer_basis,
          p.bytes ->> '$.datasheet' AS raw_datasheet,p.bytes -> '$.datasheet_basis' AS datasheet_basis,
          p.bytes ->> '$.mpn_candidate' AS mpn_candidate,p.bytes ->> '$.value' AS value,
          p.bytes ->> '$.description' AS description,p.bytes ->> '$.entity' AS entity_ref,
          p.bytes ->> '$.package' AS package_ref,coalesce(p.bytes -> '$.tags','[]') AS tags,
          p.bytes ->> '$.base' AS base_part_ref,
          p.bytes ->> '$.name' AS raw_name,
          p.bytes ->> '$.qualification_state' AS authored_state,{basis} AS qualification_basis,{grade} AS qualification_grade,
          CASE WHEN json_type(p.bytes,'$.preference_rank')='integer' AND p.bytes ->> '$.preference_rank'>0
               THEN p.bytes ->> '$.preference_rank' END AS preference_rank,
          CASE WHEN p.bytes ->> '$.deprecated_preference'=1 THEN 1 ELSE 0 END AS deprecated,
          p.bytes -> '$.qualification_condition' AS condition
          FROM revisions r JOIN assets a USING(asset_uuid)
          JOIN (SELECT digest,cast(bytes AS text) AS bytes FROM content) p ON p.digest=r.payload_digest
          WHERE a.kind='part') r WHERE 1",mpn=confirmed("mpn","raw_mpn"),
          manufacturer=confirmed("manufacturer","raw_manufacturer"),datasheet=accepted_datasheet("raw_datasheet"))
}

pub(super) fn rebuild(conn: &Connection) -> Result<(), EngineError> {
    // Every relation removed here is a disposable exact-revision projection.
    // Older stores used a shorter part_meta layout. Recreate its dependent
    // triggers inside the caller's transaction; never rewrite triage history.
    conn.execute_batch(
        "DROP TRIGGER IF EXISTS project_native_part;
        DROP TRIGGER IF EXISTS project_part_qualification_insert;
        DROP TRIGGER IF EXISTS project_part_qualification_update;
        DROP TRIGGER IF EXISTS project_part_qualification_delete;
        DROP TABLE IF EXISTS part_meta;",
    )?;
    conn.execute_batch(&format!(
        "CREATE TABLE part_meta(
        asset_uuid TEXT NOT NULL,revision_digest TEXT NOT NULL,
        mpn TEXT,mpn_basis TEXT,manufacturer TEXT,manufacturer_basis TEXT,
        datasheet TEXT,datasheet_basis TEXT,mpn_candidate TEXT,value TEXT,description TEXT,
        entity_ref TEXT,package_ref TEXT,tags TEXT NOT NULL,base_part_ref TEXT,
        name TEXT,qualification_state TEXT NOT NULL CHECK(qualification_state IN ('approved','conditional','candidate','unqualified','disqualified','obsolete','unrecognized')),
        qualification_state_basis TEXT,preference_rank INTEGER CHECK(preference_rank>0),
        deprecated_preference INTEGER NOT NULL CHECK(deprecated_preference IN (0,1)),qualification_condition TEXT,has_simulation_model INTEGER NOT NULL,has_node_map INTEGER NOT NULL,has_pad_map INTEGER NOT NULL,
        PRIMARY KEY(asset_uuid,revision_digest),
        CHECK(mpn IS NULL OR {mpn}), CHECK(manufacturer IS NULL OR {manufacturer}),
        CHECK(datasheet IS NULL OR {datasheet})
        ) WITHOUT ROWID;
        CREATE INDEX part_prefix ON part_meta(name COLLATE NOCASE);
        CREATE INDEX part_qualification ON part_meta(qualification_state,preference_rank);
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
        source = source(true)
    ))?;
    for (event, row) in [("insert", "NEW"), ("update", "NEW"), ("delete", "OLD")] {
        conn.execute_batch(&format!("CREATE TRIGGER project_part_qualification_{event}
            AFTER {event} ON asset_triage WHEN {row}.criterion='qualification' BEGIN
              DELETE FROM part_meta WHERE asset_uuid={row}.asset_uuid AND revision_digest={row}.revision_digest;
              INSERT INTO part_meta {} AND r.asset_uuid={row}.asset_uuid AND r.revision_digest={row}.revision_digest;
            END;",source(true)))?;
    }

    Ok(())
}

pub(super) fn get(conn: &Connection, reference: &AssetRevisionRef) -> Result<Value, EngineError> {
    let object = object();
    let current:bool=conn.query_row("SELECT EXISTS(SELECT 1 FROM pragma_table_info('part_meta') WHERE name='has_simulation_model')",[],|r|r.get(0))?;
    let has_triage = super::triage::exists(conn)?;
    if !has_triage && super::triage::authority_expected(conn)? {
        return Err(refusal(
            "authoritative triage records missing; restore the store",
        ));
    }
    let source = source(has_triage);
    if current {
        return super::revision_metadata::get(conn, reference, "part_meta", &source, &object);
    }
    let sql =
        format!("SELECT {object} FROM ({source} AND r.asset_uuid=?1 AND r.revision_digest=?2)");
    let value: String = conn.query_row(
        &sql,
        rusqlite::params![
            reference.asset_id.to_string(),
            reference.revision_id.as_str()
        ],
        |r| r.get(0),
    )?;
    Ok(serde_json::from_str(&value)?)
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

fn object() -> String {
    format!(
        "json_object('mpn',mpn,'mpn_basis',json(mpn_basis),'manufacturer',manufacturer,
        'manufacturer_basis',json(manufacturer_basis),'datasheet',datasheet,
        'confirmed_datasheet',CASE WHEN {} THEN datasheet END,
        'datasheet_basis',json(datasheet_basis),'mpn_candidate',mpn_candidate,'value',value,
        'description',description,'entity_ref',entity_ref,'package_ref',package_ref,
        'tags',json(tags),'base_part_ref',base_part_ref,'name',name,
        'qualification_state',qualification_state,'qualification_state_basis',qualification_state_basis,
        'preference_rank',preference_rank,'deprecated_preference',json(CASE deprecated_preference WHEN 1 THEN 'true' ELSE 'false' END),
        'qualification_condition',json(qualification_condition),
        'has_simulation_model',json(CASE has_simulation_model WHEN 1 THEN 'true' ELSE 'false' END),
        'has_node_map',json(CASE has_node_map WHEN 1 THEN 'true' ELSE 'false' END),
        'has_pad_map',json(CASE has_pad_map WHEN 1 THEN 'true' ELSE 'false' END))",
        confirmed("datasheet", "datasheet")
    )
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub(super) struct Filter {
    mpn: Option<String>,
    manufacturer: Option<String>,
    entity_ref: Option<Uuid>,
    package_ref: Option<Uuid>,
    value: Option<String>,
    qualification_state: Option<crate::pool::part_qualification::QualificationState>,
    preference_rank: Option<i64>,
    deprecated_preference: Option<bool>,
    has_simulation_model: Option<bool>,
    has_node_map: Option<bool>,
    has_pad_map: Option<bool>,
}
impl super::electrical_query::ElectricalFilter for Filter {
    const KIND: &'static str = "part";
    fn object() -> std::borrow::Cow<'static, str> {
        object().into()
    }
    fn source(conn: &Connection) -> Result<String, EngineError> {
        let current:bool=conn.query_row("SELECT EXISTS(SELECT 1 FROM pragma_table_info('part_meta') WHERE name='has_simulation_model')",[],|r|r.get(0))?;
        let triage = super::triage::exists(conn)?;
        if !triage && super::triage::authority_expected(conn)? {
            return Err(refusal("authoritative triage records missing"));
        }
        if current {
            Ok("part_meta".into())
        } else {
            Ok(format!("({})", source(triage)))
        }
    }
    fn bindings(self) -> Vec<(&'static str, rusqlite::types::Value)> {
        use rusqlite::types::Value as Bind;
        [
            (
                "has_simulation_model",
                self.has_simulation_model
                    .map(|v| Bind::Integer(i64::from(v))),
            ),
            (
                "has_node_map",
                self.has_node_map.map(|v| Bind::Integer(i64::from(v))),
            ),
            (
                "has_pad_map",
                self.has_pad_map.map(|v| Bind::Integer(i64::from(v))),
            ),
            ("mpn", self.mpn.map(Bind::Text)),
            ("manufacturer", self.manufacturer.map(Bind::Text)),
            (
                "entity_ref",
                self.entity_ref.map(|v| Bind::Text(v.to_string())),
            ),
            (
                "package_ref",
                self.package_ref.map(|v| Bind::Text(v.to_string())),
            ),
            ("value", self.value.map(Bind::Text)),
            (
                "qualification_state",
                self.qualification_state
                    .map(|v| Bind::Text(v.as_str().into())),
            ),
            ("preference_rank", self.preference_rank.map(Bind::Integer)),
            (
                "deprecated_preference",
                self.deprecated_preference
                    .map(|v| Bind::Integer(i64::from(v))),
            ),
        ]
        .into_iter()
        .filter_map(|(k, v)| v.map(|v| (k, v)))
        .collect()
    }
}
