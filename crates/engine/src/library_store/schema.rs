//! Explicit native-store identity and transactional schema creation.
use super::*;
use crate::library_assets::{
    Actor, PROFILE, RecordDomain, encode_metadata,
    manifest::{LibraryDiscovery, LibraryReleaseManifest},
};

const APPLICATION_ID: i64 = 0x44544c42;
pub(super) const REVISION_HISTORY: &str =
    "CREATE INDEX revision_history ON revisions(asset_uuid,revision_digest)";
const DDL: &str = r#"
CREATE TABLE store_metadata(singleton INTEGER PRIMARY KEY CHECK(singleton=1),
 store_uuid TEXT NOT NULL, role TEXT NOT NULL CHECK(role IN ('workspace','installed')),
 schema_version INTEGER NOT NULL CHECK(schema_version IN (1,2)), profile TEXT NOT NULL,
 generation INTEGER NOT NULL CHECK(generation>=0), catalog TEXT NOT NULL,
 initialization_id TEXT NOT NULL);
CREATE TABLE content(digest TEXT PRIMARY KEY, media_type TEXT NOT NULL,
 byte_length INTEGER NOT NULL CHECK(byte_length>=0), bytes BLOB NOT NULL,
 CHECK(length(bytes)=byte_length));
CREATE TABLE records(digest TEXT PRIMARY KEY, type TEXT NOT NULL,
 raw_content_digest TEXT NOT NULL REFERENCES content(digest));
CREATE TABLE assets(asset_uuid TEXT PRIMARY KEY, kind TEXT NOT NULL);
CREATE TABLE revisions(asset_uuid TEXT NOT NULL REFERENCES assets(asset_uuid),
 revision_digest TEXT NOT NULL UNIQUE REFERENCES records(digest),
 payload_digest TEXT NOT NULL REFERENCES content(digest),
 provenance_digest TEXT NOT NULL REFERENCES records(digest),
 payload_schema INTEGER NOT NULL, PRIMARY KEY(asset_uuid,revision_digest));
CREATE TABLE dependencies(owner_revision TEXT NOT NULL REFERENCES records(digest),
 slot TEXT NOT NULL, role TEXT NOT NULL, target_asset TEXT NOT NULL,
 target_revision TEXT NOT NULL, PRIMARY KEY(owner_revision,slot),
 FOREIGN KEY(target_asset,target_revision) REFERENCES revisions(asset_uuid,revision_digest)
 DEFERRABLE INITIALLY DEFERRED);
CREATE TABLE revision_parents(owner_revision TEXT NOT NULL REFERENCES records(digest),
 ordinal INTEGER NOT NULL, parent_asset TEXT NOT NULL, parent_revision TEXT NOT NULL,
 PRIMARY KEY(owner_revision,ordinal), UNIQUE(owner_revision,parent_revision));
CREATE TABLE workspace_heads(asset_uuid TEXT PRIMARY KEY,
 revision_digest TEXT NOT NULL,
 FOREIGN KEY(asset_uuid,revision_digest) REFERENCES revisions(asset_uuid,revision_digest));
CREATE TABLE collection_members(collection_uuid TEXT NOT NULL, asset_uuid TEXT NOT NULL,
 revision_digest TEXT NOT NULL, PRIMARY KEY(collection_uuid,asset_uuid),
 FOREIGN KEY(asset_uuid,revision_digest) REFERENCES revisions(asset_uuid,revision_digest));
CREATE TABLE properties(asset_uuid TEXT NOT NULL, revision_digest TEXT NOT NULL,
 key TEXT NOT NULL, ordinal INTEGER NOT NULL, type TEXT NOT NULL, unit TEXT,
 value TEXT NOT NULL, PRIMARY KEY(asset_uuid,revision_digest,key,ordinal),
 FOREIGN KEY(asset_uuid,revision_digest) REFERENCES revisions(asset_uuid,revision_digest));
CREATE TABLE library_transactions(transaction_uuid TEXT PRIMARY KEY, request_hash TEXT NOT NULL,
 operation TEXT NOT NULL, expected_generation INTEGER NOT NULL, new_generation INTEGER NOT NULL,
 before_catalog TEXT NOT NULL, after_catalog TEXT NOT NULL, result TEXT NOT NULL,
 request TEXT NOT NULL);

"#;

pub(super) const SEARCH_DOCUMENT_SCHEMA: &str = r#"CREATE TABLE search_documents(asset_uuid TEXT PRIMARY KEY, revision_digest TEXT NOT NULL,
 generation INTEGER NOT NULL, name TEXT NOT NULL, description TEXT NOT NULL, text TEXT NOT NULL,
 FOREIGN KEY(asset_uuid,revision_digest) REFERENCES revisions(asset_uuid,revision_digest));
CREATE INDEX search_name ON search_documents(name);"#;

/// Catalog read-acceleration indexes on core tables, created idempotently.
///
/// A kind-scoped catalog listing drives off `assets` filtered by `kind`
/// (v2::search::all_kinds literal-kind branch, "start at asset kind"); without
/// this index that is a full `assets` scan. PM071: a catalog read's cost must
/// scale with its working set, not the store size, so the listing answers
/// through an index. Applied from both `schema_v2::install_tables` (a fresh or
/// upgraded schema2 store) and `search_metadata::refresh` (an existing schema2
/// store, via the explicit RefreshSearchMetadata maintenance verb) — the same
/// idempotent-at-install-and-refresh shape as the `*_meta` search indexes, never
/// an implicit startup or search write.
pub(super) fn ensure_catalog_indexes(conn: &Connection) -> Result<(), EngineError> {
    conn.execute_batch("CREATE INDEX IF NOT EXISTS asset_kind ON assets(kind);")?;
    Ok(())
}

/// Probe only the singleton identity when resolving a packaged catalog on startup.
pub(crate) fn verify_installed_v2(path: &Path) -> Result<(), EngineError> {
    if !std::fs::symlink_metadata(path)?.is_file() {
        return Err(refusal("installed library must be a regular SQLite file"));
    }
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    conn.busy_timeout(std::time::Duration::ZERO)?;
    let id: String = conn.query_row(
        "SELECT substr(store_uuid,1,36) FROM store_metadata
         WHERE singleton=1 AND role='installed' AND schema_version=2 AND length(store_uuid)=36",
        [],
        |row| row.get(0),
    )?;
    let id = id
        .parse()
        .map_err(|_| refusal("invalid SQL library UUID"))?;
    verify(&conn, id, false)
}

pub(super) fn verify(conn: &Connection, id: Uuid, write: bool) -> Result<(), EngineError> {
    let app: i64 = conn.pragma_query_value(None, "application_id", |r| r.get(0))?;
    let version: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    if app != APPLICATION_ID || !matches!(version, 1 | 2) {
        return Err(refusal("unsupported native library store identity/schema"));
    }
    conn.pragma_update(None, "foreign_keys", true)?;
    let foreign: i64 = conn.pragma_query_value(None, "foreign_keys", |r| r.get(0))?;
    let (actual, role, schema, profile): (String, String, i64, String) = conn.query_row(
        "SELECT store_uuid,role,schema_version,profile FROM store_metadata WHERE singleton=1",
        [],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
    )?;
    if actual != id.to_string()
        || schema != version
        || profile != PROFILE
        || foreign != 1
        || !matches!(role.as_str(), "workspace" | "installed")
    {
        return Err(refusal("library store UUID/role/profile mismatch"));
    }
    if write {
        if role != "workspace" {
            return Err(refusal("installed library store is read-only"));
        }
        let journal: String = conn.pragma_query_value(None, "journal_mode", |r| r.get(0))?;
        if journal != "delete" {
            return Err(refusal("library writer requires DELETE durability"));
        }
        conn.pragma_update(None, "synchronous", "FULL")?;
        let sync: i64 = conn.pragma_query_value(None, "synchronous", |r| r.get(0))?;
        if sync != 2 {
            return Err(refusal("library writer requires FULL durability"));
        }
    }
    Ok(())
}

pub(super) fn initialize(
    path: &Path,
    request_id: Uuid,
    id: Uuid,
    collection: Uuid,
    requested_version: Option<u32>,
) -> Result<Value, EngineError> {
    if requested_version.is_some_and(|v| !matches!(v, 1 | 2)) {
        return Err(refusal("unsupported library initialization schema"));
    }
    if path.exists() {
        let conn = open(path, id, true)?;
        if requested_version.is_some_and(|v| v as i64 != schema_v2::version(&conn).unwrap_or(0)) {
            return Err(refusal(
                "existing library schema differs; use explicit upgrade rather than initialize",
            ));
        }
        let init: String =
            conn.query_row("SELECT initialization_id FROM store_metadata", [], |r| {
                r.get(0)
            })?;
        let value = response(&conn)?;
        if init != request_id.to_string() || value["catalog"]["collection_id"] != json!(collection)
        {
            return Err(refusal("initialization retry differs from existing store"));
        }
        return Ok(value);
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let stage = parent.join(format!(
        ".datum-library-initialize-{}.sqlite",
        Uuid::new_v4()
    ));
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&stage)?;
    file.sync_all()?;
    drop(file);
    let result = (|| {
        let mut conn = Connection::open_with_flags(&stage, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        super::footprint_metadata::register_search(&conn)?;
        conn.pragma_update(None, "journal_mode", "DELETE")?;
        conn.pragma_update(None, "synchronous", "FULL")?;
        conn.pragma_update(None, "foreign_keys", true)?;
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        tx.execute_batch(DDL)?;
        tx.execute_batch(SEARCH_DOCUMENT_SCHEMA)?;
        tx.pragma_update(None, "application_id", APPLICATION_ID)?;
        tx.pragma_update(None, "user_version", 1)?;
        let manifest = LibraryReleaseManifest {
            schema_version: 1,
            collection_id: collection,
            release_id: request_id,
            publisher: Actor {
                recorded_id: None,
                display_name: None,
                verification_evidence: vec![],
            },
            profile: PROFILE.into(),
            roots: vec![],
            closure_digest: AssetDigest::record(
                RecordDomain::Closure,
                &encode_metadata(&Vec::<AssetRevisionRef>::new())?,
            ),
            objects: vec![],
            blobs: vec![],
            publication_record_refs: vec![],
            extensions: None,
        };
        let bytes = encode_metadata(&manifest)?;
        writer::retain_record(
            &tx,
            manifest.fingerprint()?.as_str(),
            "release-manifest",
            &bytes,
        )?;
        let catalog = LibraryDiscovery {
            schema_version: 1,
            collection_id: collection,
            profile: PROFILE.into(),
            manifest_ref: manifest.fingerprint()?,
        };
        tx.execute(
            "INSERT INTO store_metadata VALUES(1,?1,'workspace',1,?2,0,?3,?4)",
            rusqlite::params![
                id.to_string(),
                PROFILE,
                canonical_text(&catalog)?,
                request_id.to_string()
            ],
        )?;
        if requested_version.unwrap_or(2) == 2 {
            schema_v2::install_tables(&tx)?;
            schema_v2::seal_heads(&tx, 0)?;
            tx.pragma_update(None, "user_version", 2)?;
        } else {
            tx.execute_batch(REVISION_HISTORY)?;
        }
        tx.commit()?;
        verify(&conn, id, true)?;
        let value = response(&conn)?;
        drop(conn);
        std::fs::File::open(&stage)?.sync_all()?;
        match std::fs::hard_link(&stage, path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                // A concurrent identical initialization may already be published.
                let other = open(path, id, true)?;
                let init: String =
                    other.query_row("SELECT initialization_id FROM store_metadata", [], |r| {
                        r.get(0)
                    })?;
                let current = response(&other)?;
                if init != request_id.to_string()
                    || current["catalog"]["collection_id"] != json!(collection)
                {
                    return Err(refusal(
                        "another library store already owns the initialization path",
                    ));
                }
                return Ok(current);
            }
            Err(error) => return Err(error.into()),
        }
        std::fs::File::open(parent).and_then(|directory|directory.sync_all()).map_err(|error|
            EngineError::Operation(format!("library initialization outcome uncertain after publication for request {request_id}, store {id}; retry the identical initialization to reconcile: {error}")))?;
        Ok(value)
    })();
    let _ = std::fs::remove_file(&stage);
    // Ambiguous completion must be reconciled by the stable initialization ID.
    // Never delete a possibly committed authored database after an I/O error.
    result
}
