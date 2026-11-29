//! Explicit library-only upgrade. Portable and project profiles do not change.
use super::*;
use crate::substrate::library_asset_resolver::LibraryAssetLimits;
use rusqlite::{OptionalExtension, params};

pub(crate) fn version(conn: &Connection) -> Result<i64, EngineError> {
    Ok(conn.pragma_query_value(None, "user_version", |r| r.get(0))?)
}

pub(super) fn upgrade(
    conn: &mut Connection,
    id: Uuid,
    expected: u64,
    value: &Value,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    if version(conn)? == 2 {
        let prior: Option<String> = conn
            .query_row(
                "SELECT request_hash FROM schema_transitions WHERE request_id=?1",
                [id.to_string()],
                |r| r.get(0),
            )
            .optional()?;
        if prior.as_deref() != Some(AssetDigest::blob(canonical_text(value)?.as_bytes()).as_str()) {
            return Err(refusal("store is already schema2; upgrade request differs"));
        }
        return response(conn);
    }
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    if generation(&tx)? != expected {
        return Err(refusal("stale library schema upgrade generation"));
    }
    // The bounded proving-store baseline is verified once at explicit upgrade.
    // No sealed records, payload bytes, UUIDs or legacy transactions are rewritten.
    let (_, snapshot) = reader::snapshot(&tx, limits)?;
    install_tables(&tx)?;
    for (reference, asset) in &snapshot.assets {
        super::v2::identities::retain(&tx, reference, asset)?;
        super::v2::context::retain(&tx, reference, asset)?;
    }
    let mut old = tx.prepare(
        "SELECT transaction_uuid,request FROM library_transactions ORDER BY new_generation",
    )?;
    for row in old.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
        let (id, request) = row?;
        let id = id
            .parse()
            .map_err(|_| refusal("invalid retained transaction UUID"))?;
        let request: Value = serde_json::from_str(&request)?;
        super::v2::history::advance(&tx, id, &request)?;
    }
    drop(old);
    // Review metadata is small and separate from engineering payload/history.
    let mut statement =
        tx.prepare("SELECT digest FROM records WHERE type='review' ORDER BY digest")?;
    let rows = statement.query_map([], |r| r.get::<_, String>(0))?;
    let mut used = 0;
    for row in rows {
        let digest = row?;
        let bytes = reader::read(
            &tx,
            "records",
            &digest,
            limits.metadata_bytes,
            &mut used,
            limits.total_bytes,
        )?;
        let review: crate::library_assets::review::AssetReview =
            crate::library_assets::decode_metadata(&bytes, limits.metadata_bytes)?;
        if review.fingerprint()?.as_str() != digest {
            return Err(refusal("review digest mismatch during schema upgrade"));
        }
        tx.execute(
            "INSERT INTO review_subjects VALUES(?1,?2,?3)",
            params![
                digest,
                review.subject.asset_id.to_string(),
                review.subject.revision_id.as_str()
            ],
        )?;
    }
    drop(statement);
    seal_heads(&tx, expected)?;
    tx.execute(
        "INSERT INTO schema_transitions VALUES(?1,?2,1,2)",
        params![
            id.to_string(),
            AssetDigest::blob(canonical_text(value)?.as_bytes()).as_str()
        ],
    )?;
    tx.pragma_update(None, "user_version", 2)?;
    tx.commit()?;
    response(conn)
}

/// Stream only exact IDs/revisions. No catalog-sized JSON allocation or payload
/// decoding is involved in the authoritative generation witness.
pub(crate) fn refs_digest(
    conn: &Connection,
    roots: bool,
) -> Result<(AssetDigest, u64), EngineError> {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    hash.update(b"datum.library.closure.v1\n[");
    let sql = if roots {
        "SELECT asset_uuid,revision_digest FROM collection_members ORDER BY asset_uuid,revision_digest"
    } else {
        // Heads have one revision per primary key. A sequential table read
        // avoids a random page lookup for every UUID in a large imported store.
        "SELECT asset_uuid,revision_digest FROM workspace_heads NOT INDEXED ORDER BY asset_uuid"
    };
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    let mut count = 0u64;
    let mut bytes = Vec::new();
    for row in rows {
        let (asset_id, revision_id) = row?;
        let reference = AssetRevisionRef {
            asset_id: asset_id
                .parse()
                .map_err(|_| refusal("invalid SQL asset identity"))?,
            revision_id: AssetDigest::parse(revision_id)?,
        };
        // AssetRevisionRef contains two validated strings, declared in canonical
        // key order. Reuse its serialization buffer across the ordered stream.
        bytes.clear();
        serde_json::to_writer(&mut bytes, &reference)?;
        if count != 0 {
            hash.update(b",");
        }
        hash.update(&bytes);
        count += 1;
    }
    hash.update(b"]\n");
    Ok((
        AssetDigest::parse(format!("sha256:{:x}", hash.finalize()))?,
        count,
    ))
}

pub(crate) fn seal_heads(conn: &Connection, generation: u64) -> Result<(), EngineError> {
    let (heads, count) = refs_digest(conn, false)?;
    let (roots, root_count) = refs_digest(conn, true)?;
    conn.execute(
        "INSERT OR REPLACE INTO head_state VALUES(1,?1,?2,?3,?4,?5)",
        params![
            generation,
            heads.as_str(),
            roots.as_str(),
            count,
            root_count
        ],
    )?;
    Ok(())
}

pub(crate) fn install_tables(conn: &Connection) -> Result<(), EngineError> {
    conn.execute_batch(r#"
ALTER TABLE store_metadata RENAME TO store_metadata_v1;
CREATE TABLE store_metadata(singleton INTEGER PRIMARY KEY CHECK(singleton=1),
 store_uuid TEXT NOT NULL,role TEXT NOT NULL CHECK(role IN ('workspace','installed')),
 schema_version INTEGER NOT NULL CHECK(schema_version=2),profile TEXT NOT NULL,
 generation INTEGER NOT NULL CHECK(generation>=0),catalog TEXT NOT NULL,initialization_id TEXT NOT NULL);
INSERT INTO store_metadata SELECT singleton,store_uuid,role,2,profile,generation,catalog,initialization_id FROM store_metadata_v1;
DROP TABLE store_metadata_v1;
ALTER TABLE workspace_heads ADD COLUMN generation INTEGER NOT NULL DEFAULT 0;
UPDATE workspace_heads SET generation=(SELECT generation FROM store_metadata);
CREATE TABLE head_state(singleton INTEGER PRIMARY KEY CHECK(singleton=1),
 generation INTEGER NOT NULL,heads_digest TEXT NOT NULL,roots_digest TEXT NOT NULL,
 head_count INTEGER NOT NULL,root_count INTEGER NOT NULL);
CREATE TABLE schema_transitions(request_id TEXT PRIMARY KEY,request_hash TEXT NOT NULL,previous_version INTEGER NOT NULL,new_version INTEGER NOT NULL);
CREATE TABLE workspace_transactions(transaction_uuid TEXT PRIMARY KEY,request_hash TEXT NOT NULL,
 operation TEXT NOT NULL,expected_generation INTEGER NOT NULL,new_generation INTEGER NOT NULL,
 before_heads TEXT NOT NULL,after_heads TEXT NOT NULL,result TEXT NOT NULL,request TEXT NOT NULL);
CREATE UNIQUE INDEX retired_asset_identity ON workspace_transactions(json_extract(result,'$.asset.asset_id')) WHERE operation='retire';
CREATE TABLE review_subjects(record_digest TEXT PRIMARY KEY REFERENCES records(digest),
 asset_uuid TEXT NOT NULL,revision_digest TEXT NOT NULL);
CREATE INDEX review_subject_lookup ON review_subjects(asset_uuid,revision_digest);
CREATE INDEX active_reverse_dependencies ON dependencies(target_asset,target_revision,owner_revision);
CREATE INDEX active_collection_lookup ON collection_members(asset_uuid,revision_digest);
CREATE TABLE owned_features(owner_revision TEXT NOT NULL REFERENCES records(digest),
 feature_uuid TEXT NOT NULL,role TEXT NOT NULL,
 PRIMARY KEY(owner_revision,feature_uuid,role));
CREATE INDEX owned_feature_identity ON owned_features(feature_uuid,owner_revision);
CREATE TABLE contextual_users(owner_revision TEXT PRIMARY KEY REFERENCES records(digest),target_part TEXT NOT NULL);
CREATE INDEX contextual_part_users ON contextual_users(target_part,owner_revision);
CREATE TABLE library_history(singleton INTEGER PRIMARY KEY CHECK(singleton=1),cursor INTEGER NOT NULL,tip INTEGER NOT NULL);
INSERT INTO library_history VALUES(1,0,0);
CREATE TABLE library_timeline(position INTEGER PRIMARY KEY,transaction_uuid TEXT NOT NULL UNIQUE);
"#)?;
    super::footprint_metadata::rebuild(conn)?;
    super::declared_metadata::rebuild(conn)?;
    super::package_metadata::rebuild(conn)?;
    super::padstack_metadata::rebuild(conn)?;
    super::unit_metadata::rebuild(conn)?;
    super::entity_metadata::rebuild(conn)?;
    super::symbol_metadata::rebuild(conn)?;
    super::part_metadata::rebuild(conn)?;
    super::schema::ensure_catalog_indexes(conn)
}
