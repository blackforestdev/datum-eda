//! Authoritative local engineering library, distinct from project persistence.
use crate::{
    error::EngineError,
    library_assets::{AssetDigest, AssetRevisionRef},
    substrate::library_asset_operations::refusal,
};
use rusqlite::{Connection, OpenFlags};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use uuid::Uuid;

mod backup;
mod query;
pub(crate) mod reader;
mod schema;
#[cfg(test)]
mod tests;
mod writer;

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    Initialize {
        request_id: Uuid,
        store_id: Uuid,
        collection_id: Uuid,
    },
    Import {
        request_id: Uuid,
        store_id: Uuid,
        expected_generation: u64,
        candidate: PathBuf,
    },
    Inspect {
        store_id: Uuid,
    },
    Search {
        store_id: Uuid,
        query: String,
        offset: usize,
        limit: usize,
        expected_generation: Option<u64>,
    },
    Get {
        store_id: Uuid,
        asset: AssetRevisionRef,
    },
    History {
        store_id: Uuid,
        asset_id: Uuid,
    },
    Revise {
        request_id: Uuid,
        store_id: Uuid,
        expected_generation: u64,
        base: AssetRevisionRef,
        payload_json: String,
        actor: String,
        purpose: String,
        changed_at: Option<String>,
    },
    Undo {
        request_id: Uuid,
        store_id: Uuid,
        expected_generation: u64,
        transaction_id: Uuid,
    },
    Redo {
        request_id: Uuid,
        store_id: Uuid,
        expected_generation: u64,
        transaction_id: Uuid,
    },
    Backup {
        store_id: Uuid,
        destination: PathBuf,
    },
}

#[cfg(test)]
fn request(path: &Path, value: Value) -> Result<Value, EngineError> {
    request_with_source(path, value, crate::substrate::CommitSource::Test)
}

pub(crate) fn request_with_source(
    path: &Path,
    mut value: Value,
    source: crate::substrate::CommitSource,
) -> Result<Value, EngineError> {
    // The transport cannot raise the trusted host resource policy.
    let limits = crate::substrate::library_asset_resolver::server_policy()?;
    let request: Request = serde_json::from_value(value.clone())?;
    let mutation = matches!(
        &request,
        Request::Initialize { .. }
            | Request::Import { .. }
            | Request::Revise { .. }
            | Request::Undo { .. }
            | Request::Redo { .. }
    );
    if mutation
        && matches!(
            source,
            crate::substrate::CommitSource::Tool | crate::substrate::CommitSource::Assistant
        )
    {
        return Err(refusal(
            "automated library writes require reviewed proposal support; direct workspace commit is unsupported",
        ));
    }
    value["commit_source"] = serde_json::to_value(source)?;
    if let Request::Initialize {
        request_id,
        store_id,
        collection_id,
    } = request
    {
        return schema::initialize(path, request_id, store_id, collection_id);
    }
    let (id, write) = match &request {
        Request::Import { store_id, .. }
        | Request::Revise { store_id, .. }
        | Request::Undo { store_id, .. }
        | Request::Redo { store_id, .. } => (*store_id, true),
        Request::Inspect { store_id }
        | Request::Search { store_id, .. }
        | Request::Get { store_id, .. }
        | Request::History { store_id, .. }
        | Request::Backup { store_id, .. } => (*store_id, false),
        Request::Initialize { .. } => unreachable!(),
    };
    let mut conn = open(path, id, write)?;
    match request {
        Request::Import {
            request_id,
            expected_generation,
            candidate,
            ..
        } => writer::import(
            &mut conn,
            request_id,
            expected_generation,
            &candidate,
            &value,
            limits,
        ),
        Request::Revise {
            request_id,
            expected_generation,
            base,
            payload_json,
            actor,
            purpose,
            changed_at,
            ..
        } => writer::revise(
            &mut conn,
            request_id,
            expected_generation,
            base,
            payload_json,
            actor,
            purpose,
            changed_at,
            &value,
            limits,
        ),
        Request::Undo {
            request_id,
            expected_generation,
            transaction_id,
            ..
        } => writer::restore(
            &mut conn,
            request_id,
            expected_generation,
            transaction_id,
            false,
            &value,
            limits,
        ),
        Request::Redo {
            request_id,
            expected_generation,
            transaction_id,
            ..
        } => writer::restore(
            &mut conn,
            request_id,
            expected_generation,
            transaction_id,
            true,
            &value,
            limits,
        ),
        Request::Inspect { .. } => query::inspect(&mut conn, limits),
        Request::Search {
            query,
            offset,
            limit,
            expected_generation,
            ..
        } => query::search(
            &mut conn,
            &query,
            offset,
            limit,
            expected_generation,
            limits,
        ),
        Request::Get { asset, .. } => query::get(&mut conn, &asset, limits),
        Request::History { asset_id, .. } => query::history(&mut conn, asset_id, limits),
        Request::Backup { destination, .. } => backup::backup(&conn, &destination, id),
        Request::Initialize { .. } => unreachable!(),
    }
}

pub(crate) fn open(path: &Path, id: Uuid, write: bool) -> Result<Connection, EngineError> {
    let metadata = std::fs::symlink_metadata(path)?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(refusal(
            "library store must be an explicit regular SQLite file",
        ));
    }
    let flags = if write {
        OpenFlags::SQLITE_OPEN_READ_WRITE
    } else {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    };
    let conn = Connection::open_with_flags(path, flags | OpenFlags::SQLITE_OPEN_NO_MUTEX)?;
    // Fail-fast locking is cancellable by the caller; never sleep on a viewport.
    conn.busy_timeout(std::time::Duration::ZERO)?;
    schema::verify(&conn, id, write)?;
    Ok(conn)
}

fn generation(conn: &Connection) -> Result<u64, EngineError> {
    Ok(conn.query_row(
        "SELECT generation FROM store_metadata WHERE singleton=1",
        [],
        |r| r.get(0),
    )?)
}

/// Stored portable metadata uses the same canonical bytes as file exchange.
fn canonical_text<T: serde::Serialize>(value: &T) -> Result<String, EngineError> {
    String::from_utf8(crate::library_assets::encode_metadata(value)?)
        .map_err(|_| refusal("canonical library metadata is not UTF-8"))
}

fn response(conn: &Connection) -> Result<Value, EngineError> {
    let (store_id, catalog): (String, String) = conn.query_row(
        "SELECT store_uuid,catalog FROM store_metadata WHERE singleton=1",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    Ok(
        json!({"store_id":store_id,"generation":generation(conn)?,"catalog":serde_json::from_str::<Value>(&catalog)?}),
    )
}
