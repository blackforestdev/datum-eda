//! Physical indexes for a schema-2 workspace. Journal and raw record rows are
//! independent of the access path used to look up revision-owned features.
use super::*;
use rusqlite::OptionalExtension;

const OWNED_FEATURES: &str =
    "CREATE TABLE owned_features(owner_revision TEXT NOT NULL REFERENCES records(digest),
 feature_uuid TEXT NOT NULL,role TEXT NOT NULL,
 PRIMARY KEY(owner_revision,feature_uuid,role))";
const FEATURE_LOOKUP: &str =
    "CREATE INDEX owned_feature_identity ON owned_features(feature_uuid,owner_revision)";

pub(super) fn install_owned_features(conn: &Connection) -> Result<(), EngineError> {
    conn.execute_batch(&format!("{OWNED_FEATURES} WITHOUT ROWID; {FEATURE_LOOKUP}"))?;
    Ok(())
}

/// Only the newly created backup stage passes through here. Recognize the
/// historical DDL exactly so extensions and unfamiliar schemas are preserved.
pub(in crate::library_store) fn compact_backup(conn: &Connection) -> Result<bool, EngineError> {
    let duplicate: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='index' AND sql=?1)
         AND NOT EXISTS(SELECT 1 FROM sqlite_schema WHERE name!='revision_history'
            AND instr(lower(sql),'revision_history')>0)
         AND EXISTS(SELECT 1 FROM pragma_index_list('revisions') AS pk WHERE origin='pk'
          AND NOT EXISTS(SELECT seqno,cid,desc,coll FROM pragma_index_xinfo(pk.name) WHERE key=1
              EXCEPT SELECT seqno,cid,desc,coll FROM pragma_index_xinfo('revision_history') WHERE key=1)
          AND NOT EXISTS(SELECT seqno,cid,desc,coll FROM pragma_index_xinfo('revision_history') WHERE key=1
              EXCEPT SELECT seqno,cid,desc,coll FROM pragma_index_xinfo(pk.name) WHERE key=1))",
        [schema::REVISION_HISTORY], |r| r.get(0),
    )?;
    if duplicate {
        conn.execute_batch("DROP INDEX revision_history")?;
    }
    let ddl: Option<String> = conn
        .query_row(
            "SELECT sql FROM sqlite_schema WHERE type='table' AND name='owned_features'",
            [],
            |r| r.get(0),
        )
        .optional()?;
    if ddl.as_deref() != Some(OWNED_FEATURES) {
        return Ok(duplicate);
    }
    let expected: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE sql=?1)
         AND NOT EXISTS(SELECT 1 FROM sqlite_schema
            WHERE (tbl_name='owned_features' OR instr(lower(sql),'owned_features')>0)
              AND name NOT IN ('owned_features','owned_feature_identity','sqlite_autoindex_owned_features_1'))",
        [FEATURE_LOOKUP], |r| r.get(0),
    )?;
    if !expected {
        return Ok(duplicate);
    }

    conn.execute_batch(
        "DROP INDEX owned_feature_identity;
        ALTER TABLE owned_features RENAME TO backup_prior_owned_features;",
    )?;
    install_owned_features(conn)?;
    conn.execute_batch(
        "INSERT INTO owned_features(owner_revision,feature_uuid,role)
        SELECT owner_revision,feature_uuid,role FROM backup_prior_owned_features
        ORDER BY owner_revision,feature_uuid,role;
        DROP TABLE backup_prior_owned_features;",
    )?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library_store::tests::{fixture, request};

    fn physical_state(conn: &Connection) -> (bool, bool) {
        conn.query_row(
            "SELECT wr, EXISTS(SELECT 1 FROM sqlite_schema WHERE name='revision_history')
             FROM pragma_table_list WHERE schema='main' AND name='owned_features'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap()
    }

    #[test]
    fn editable_backup_preserves_legacy_rows_raw_payload_and_undo() {
        let f = fixture();
        let unit_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(
            "../test-harness/testdata/library/native_authored_baseline_v1/pool/units/20000000-0000-4000-8000-000000000001.json",
        );
        let payload = std::fs::read_to_string(unit_path).unwrap();
        let fields: Value = serde_json::from_str(&payload).unwrap();
        let unit: Uuid = serde_json::from_value(fields["uuid"].clone()).unwrap();
        let pin = fields["pins"].as_object().unwrap().keys().next().unwrap();
        request(
            &f.db,
            json!({"action":"create","store_id":f.store,
            "request_id":Uuid::new_v4(),"expected_generation":1,"kind":"unit",
            "actor":"designer","purpose":"Save unit","payload_json":payload}),
        )
        .unwrap();
        let mut source = open(&f.db, f.store, true).unwrap();
        assert_eq!(physical_state(&source), (true, false));
        let current = v2::current(&source, unit).unwrap().unwrap();
        let tx = source.transaction().unwrap();
        tx.execute_batch(
            "DROP INDEX owned_feature_identity;
            ALTER TABLE owned_features RENAME TO features_to_seed;",
        )
        .unwrap();
        tx.execute_batch(OWNED_FEATURES).unwrap();
        tx.execute_batch(
            "INSERT INTO owned_features SELECT * FROM features_to_seed;
            DROP TABLE features_to_seed;",
        )
        .unwrap();
        tx.execute_batch(FEATURE_LOOKUP).unwrap();
        tx.execute_batch(schema::REVISION_HISTORY).unwrap();
        tx.commit().unwrap();
        let destination = f.root.join("compacted-backup.sqlite");
        let report = request(
            &f.db,
            json!({"action":"backup","store_id":f.store,"destination":destination}),
        )
        .unwrap();
        assert_eq!(physical_state(&source), (false, true));
        let copy = open(&destination, f.store, false).unwrap();
        assert_eq!(physical_state(&copy), (true, false));
        let qualified: bool = copy
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM owned_features
            WHERE owner_revision=?1 AND feature_uuid=?2 AND role='pins')",
                params![current.revision_id.as_str(), pin],
                |r| r.get(0),
            )
            .unwrap();
        assert!(qualified);
        drop(copy);
        let get = request(
            &destination,
            json!({"action":"get","store_id":f.store,"asset":f.asset}),
        )
        .unwrap();
        assert_eq!(get["payload_json"].as_str().unwrap().as_bytes(), f.payload);
        let restored = request(
            &destination,
            json!({"action":"undo","store_id":f.store,
            "expected_generation":report["generation"],"request_id":Uuid::new_v4(),
            "transaction_id":report["undo_transaction_id"]}),
        )
        .unwrap();
        assert_eq!(
            restored["redo_transaction_id"],
            report["undo_transaction_id"]
        );
        assert_eq!(
            generation(&source).unwrap(),
            report["generation"].as_u64().unwrap()
        );
    }
}
