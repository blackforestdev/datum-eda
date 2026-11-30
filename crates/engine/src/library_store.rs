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

mod authoring;
mod backup;
mod closure;
mod coalesce;
mod courtyard_migration;
mod declared_metadata;
mod electrical_query;
mod entity_metadata;
mod footprint_metadata;
mod footprint_query;
mod migration;
mod package_metadata;
mod packed_payloads;
mod padstack_metadata;
mod padstack_query;
mod part_metadata;
mod property_query;
mod publish;
mod purchasing;
mod relationships;
pub(crate) fn part_identity(raw: &Value, field: &str) -> Option<String> {
    purchasing::confirmed_identity(raw, field)
}
mod query;
pub(crate) mod reader;
mod retirement;
mod revision_metadata;
mod revision_sequence;
pub(crate) mod schema;
mod schema_v2;
mod search_metadata;
pub(crate) mod search_reader;
mod selected_import;
mod symbol_metadata;
mod triage;
mod unit_metadata;
mod v2;
mod writer;

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    Publish {
        store_id: Uuid,
        expected_generation: u64,
        roots: Vec<AssetRevisionRef>,
        destination: PathBuf,
        #[serde(default)]
        compress_kinds: Vec<crate::library_assets::AssetKind>,
    },
    RefreshSearchMetadata {
        store_id: Uuid,
        expected_generation: u64,
    },
    PreviewDefinition {
        store_id: Uuid,
        expected_generation: u64,
        base: Option<AssetRevisionRef>,
        definition: crate::api::native_write::library_gui::LibraryDefinitionRequest,
    },
    CommitDefinition {
        request_id: Uuid,
        store_id: Uuid,
        expected_generation: u64,
        base: Option<AssetRevisionRef>,
        definition: crate::api::native_write::library_gui::LibraryDefinitionRequest,
        expected_preview_digest: AssetDigest,
        actor: String,
        purpose: String,
        changed_at: Option<String>,
        #[serde(rename = "revision_note")]
        _revision_note: Option<String>,
    },
    Create {
        request_id: Uuid,
        store_id: Uuid,
        expected_generation: u64,
        kind: crate::library_assets::AssetKind,
        payload_json: String,
        actor: String,
        purpose: String,
        changed_at: Option<String>,
        #[serde(rename = "revision_note")]
        _revision_note: Option<String>,
    },
    /// Collapse provenance-keyed padstacks onto content-class survivors in one
    /// journaled transaction (PM068 §3). `aliases` are the board-pinned padstack
    /// ids retained with their original payload for placed-board pins.
    Coalesce {
        request_id: Uuid,
        store_id: Uuid,
        expected_generation: u64,
        actor: String,
        purpose: String,
        changed_at: Option<String>,
        #[serde(default)]
        aliases: Vec<Uuid>,
    },
    MigrationBegin {
        store_id: Uuid,
        job_id: Uuid,
        sources: Vec<migration::Source>,
        actor: String,
        purpose: String,
    },
    MigrationStep {
        store_id: Uuid,
        job_id: Uuid,
        max_items: usize,
    },
    MigrationStatus {
        store_id: Uuid,
        job_id: Uuid,
    },
    MigrationFinish {
        store_id: Uuid,
        job_id: Uuid,
        destination: PathBuf,
    },
    MigrationPreflight {
        sources: Vec<migration::Source>,
        actor: String,
        purpose: String,
    },
    Describe {
        #[serde(default)]
        include_source_coverage: bool,
    },
    Initialize {
        request_id: Uuid,
        store_id: Uuid,
        collection_id: Uuid,
        schema_version: Option<u32>,
    },
    Upgrade {
        request_id: Uuid,
        store_id: Uuid,
        expected_generation: u64,
    },
    Resolve {
        store_id: Uuid,
        roots: Vec<AssetRevisionRef>,
        expected_generation: u64,
    },
    RetainUpstream {
        request_id: Uuid,
        store_id: Uuid,
        expected_generation: u64,
        candidate: PathBuf,
        selection: selected_import::Selection,
        previous: Vec<AssetRevisionRef>,
    },
    Import {
        request_id: Uuid,
        store_id: Uuid,
        expected_generation: u64,
        candidate: PathBuf,
        selection: Option<selected_import::Selection>,
    },
    Inspect {
        store_id: Uuid,
    },
    Retire {
        request_id: Uuid,
        store_id: Uuid,
        expected_generation: u64,
        asset: AssetRevisionRef,
    },
    RecordTriage {
        store_id: Uuid,
        request_id: Uuid,
        expected_generation: u64,
        asset: AssetRevisionRef,
        finding: triage::Finding,
    },
    QueryProperties {
        store_id: Uuid,
        query: property_query::Query,
    },
    QueryDeclared {
        store_id: Uuid,
        kind: String,
        query: electrical_query::Page<declared_metadata::Filter>,
    },
    QueryParts {
        store_id: Uuid,
        query: electrical_query::Page<part_metadata::Filter>,
    },
    QueryPackages {
        store_id: Uuid,
        query: electrical_query::Page<package_metadata::Filter>,
    },
    QueryUnits {
        store_id: Uuid,
        query: electrical_query::Page<unit_metadata::Filter>,
    },
    QueryEntities {
        store_id: Uuid,
        query: electrical_query::Page<entity_metadata::Filter>,
    },
    QuerySymbols {
        store_id: Uuid,
        query: electrical_query::Page<symbol_metadata::Filter>,
    },
    QueryPadstacks {
        store_id: Uuid,
        query: padstack_query::Query,
    },
    /// Read-only: group head padstacks by content address and report the
    /// collapse the Coalesce/Remap mutation would perform (PM068 §3, A1).
    CoalescePlan {
        store_id: Uuid,
    },
    QueryFootprints {
        store_id: Uuid,
        query: footprint_query::Query,
    },
    Search {
        store_id: Uuid,
        query: String,
        offset: usize,
        limit: usize,
        expected_generation: Option<u64>,
        kind: Option<String>,
        #[serde(default = "include_unavailable_by_default")]
        include_unavailable: bool,
    },
    Get {
        store_id: Uuid,
        asset: AssetRevisionRef,
    },
    History {
        store_id: Uuid,
        asset_id: Uuid,
        offset: Option<usize>,
        limit: Option<usize>,
        expected_generation: Option<u64>,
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
        #[serde(rename = "revision_note")]
        _revision_note: Option<String>,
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
        #[serde(default)]
        upgrade_courtyard_projection: bool,
    },
}

fn include_unavailable_by_default() -> bool {
    true
}

pub(crate) fn request_with_source(
    path: &Path,
    mut value: Value,
    source: crate::substrate::CommitSource,
) -> Result<Value, EngineError> {
    // The transport cannot raise the trusted host resource policy.
    let request: Request = serde_json::from_value(value.clone())?;
    if let Request::MigrationPreflight {
        sources,
        actor,
        purpose,
    } = &request
    {
        if !matches!(
            source,
            crate::substrate::CommitSource::Cli
                | crate::substrate::CommitSource::Manual
                | crate::substrate::CommitSource::Test
        ) {
            return Err(refusal(
                "migration preflight requires a trusted host/user configuration origin",
            ));
        }
        return serde_json::to_value(migration::preflight(sources, actor, purpose)?)
            .map_err(EngineError::from);
    }
    if let Request::Describe {
        include_source_coverage,
    } = &request
    {
        let raw = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let app: i64 = raw.pragma_query_value(None, "application_id", |r| r.get(0))?;
        if app != 0x44544c42 {
            return Err(refusal("not a native SQL library store"));
        }
        let (id, size): (String, u64) = raw.query_row(
            "SELECT substr(store_uuid,1,37),length(store_uuid) FROM store_metadata",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        if size != 36 {
            return Err(refusal("invalid SQL library UUID size"));
        }
        let id = id
            .parse()
            .map_err(|_| refusal("invalid SQL library UUID"))?;
        drop(raw);
        let conn = open(path, id, false)?;
        let mut result = response(&conn)?;
        if *include_source_coverage {
            result["source_coverage"] = migration::published_source_coverage(&conn)?;
        }
        return Ok(result);
    }
    let limits = crate::substrate::library_asset_resolver::server_policy()?;
    let mutation = matches!(
        &request,
        Request::Initialize { .. }
            | Request::Retire { .. }
            | Request::RecordTriage { .. }
            | Request::RefreshSearchMetadata { .. }
            | Request::CommitDefinition { .. }
            | Request::Create { .. }
            | Request::Coalesce { .. }
            | Request::MigrationBegin { .. }
            | Request::MigrationStep { .. }
            | Request::MigrationFinish { .. }
            | Request::Upgrade { .. }
            | Request::RetainUpstream { .. }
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
        schema_version,
    } = request
    {
        return schema::initialize(path, request_id, store_id, collection_id, schema_version);
    }
    let (id, write) = match &request {
        Request::Upgrade { store_id, .. }
        | Request::RefreshSearchMetadata { store_id, .. }
        | Request::Retire { store_id, .. }
        | Request::RecordTriage { store_id, .. }
        | Request::CommitDefinition { store_id, .. }
        | Request::Create { store_id, .. }
        | Request::Coalesce { store_id, .. }
        | Request::MigrationBegin { store_id, .. }
        | Request::MigrationStep { store_id, .. }
        | Request::MigrationFinish { store_id, .. }
        | Request::RetainUpstream { store_id, .. }
        | Request::Import { store_id, .. }
        | Request::Revise { store_id, .. }
        | Request::Undo { store_id, .. }
        | Request::Redo { store_id, .. } => (*store_id, true),
        Request::Inspect { store_id }
        | Request::PreviewDefinition { store_id, .. }
        | Request::MigrationStatus { store_id, .. }
        | Request::Publish { store_id, .. }
        | Request::Resolve { store_id, .. }
        | Request::QueryProperties { store_id, .. }
        | Request::QueryParts { store_id, .. }
        | Request::QueryDeclared { store_id, .. }
        | Request::QueryPackages { store_id, .. }
        | Request::QueryUnits { store_id, .. }
        | Request::QueryEntities { store_id, .. }
        | Request::QuerySymbols { store_id, .. }
        | Request::QueryPadstacks { store_id, .. }
        | Request::QueryFootprints { store_id, .. }
        | Request::CoalescePlan { store_id }
        | Request::Search { store_id, .. }
        | Request::Get { store_id, .. }
        | Request::History { store_id, .. }
        | Request::Backup { store_id, .. } => (*store_id, false),
        Request::Initialize { .. } => unreachable!(),
        Request::Describe { .. } | Request::MigrationPreflight { .. } => unreachable!(),
    };
    let mut conn = open(path, id, write)?;
    if let Request::Publish {
        expected_generation,
        roots,
        destination,
        compress_kinds,
        ..
    } = &request
    {
        return publish::publish(
            &mut conn,
            *expected_generation,
            roots,
            destination,
            compress_kinds,
            limits,
        );
    }
    if let Request::RefreshSearchMetadata {
        expected_generation,
        ..
    } = request
    {
        return search_metadata::refresh(&mut conn, expected_generation, limits);
    }
    if let Request::Upgrade {
        request_id,
        expected_generation,
        ..
    } = &request
    {
        return schema_v2::upgrade(&mut conn, *request_id, *expected_generation, &value, limits);
    }
    let version: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    if matches!(
        &request,
        Request::MigrationBegin { .. }
            | Request::MigrationStep { .. }
            | Request::MigrationStatus { .. }
            | Request::MigrationFinish { .. }
    ) {
        if version != 2 {
            return Err(refusal("migration needs a new schema2 private destination"));
        }
        return match request {
            Request::MigrationBegin {
                job_id,
                sources,
                actor,
                purpose,
                ..
            } => migration::begin(&mut conn, job_id, &sources, &actor, &purpose),
            Request::MigrationStep {
                job_id, max_items, ..
            } => migration::step(&mut conn, job_id, max_items, limits),
            Request::MigrationStatus { job_id, .. } => migration::status(&conn, job_id),
            Request::MigrationFinish {
                job_id,
                store_id,
                destination,
            } => migration::finish(&mut conn, job_id, store_id, &destination, limits),
            _ => unreachable!(),
        };
    }
    if version == 2 {
        return v2::request(&mut conn, request, &value, limits);
    }
    match request {
        Request::Publish { .. } => unreachable!(),
        Request::Create { .. }
        | Request::CommitDefinition { .. }
        | Request::PreviewDefinition { .. } => Err(refusal(
            "explicitly upgrade the native library before definition authoring",
        )),
        Request::MigrationBegin { .. }
        | Request::MigrationStep { .. }
        | Request::MigrationStatus { .. }
        | Request::MigrationFinish { .. } => unreachable!(),
        Request::Resolve {
            roots,
            expected_generation,
            ..
        } => v2::resolve(&mut conn, &roots, expected_generation, limits),
        Request::RetainUpstream { .. } => {
            Err(refusal("Retaining upstream revisions requires schema2"))
        }
        Request::Import {
            selection: Some(_), ..
        } => Err(refusal(
            "selected SQL import requires a schema2 destination",
        )),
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
            kind,
            ..
        } if kind.is_none() => query::search(
            &mut conn,
            &query,
            offset,
            limit,
            expected_generation,
            limits,
        ),
        Request::Get { asset, .. } => query::get(&mut conn, &asset, limits),
        Request::Retire { .. } => Err(refusal("retirement requires a schema2 store")),
        Request::RecordTriage { .. } => Err(refusal("triage requires a schema2 store")),
        Request::QueryProperties { .. } => {
            Err(refusal("selected property queries require schema2"))
        }
        Request::QueryDeclared { .. }
        | Request::QueryParts { .. }
        | Request::QueryPackages { .. } => Err(refusal("typed metadata queries require schema2")),
        Request::QueryUnits { .. }
        | Request::QuerySymbols { .. }
        | Request::QueryEntities { .. } => {
            Err(refusal("electrical metadata queries require schema2"))
        }
        Request::QueryPadstacks { .. } => Err(refusal("typed padstack queries require schema2")),
        Request::QueryFootprints { .. } => Err(refusal("typed footprint queries require schema2")),
        Request::CoalescePlan { .. } | Request::Coalesce { .. } => {
            Err(refusal("padstack coalesce requires a schema2 store"))
        }
        Request::Search { .. } => Err(refusal(
            "kind-filtered search requires explicit SQL schema2 upgrade",
        )),
        Request::History { asset_id, .. } => query::history(&mut conn, asset_id, limits),
        Request::Backup {
            destination,
            upgrade_courtyard_projection,
            ..
        } => backup::backup(&conn, &destination, id, upgrade_courtyard_projection),
        Request::Initialize { .. } => unreachable!(),
        Request::Upgrade { .. } | Request::RefreshSearchMetadata { .. } => unreachable!(),
        Request::Describe { .. } | Request::MigrationPreflight { .. } => unreachable!(),
    }
}

pub(crate) fn open(path: &Path, id: Uuid, write: bool) -> Result<Connection, EngineError> {
    let flags = if write {
        OpenFlags::SQLITE_OPEN_READ_WRITE
    } else {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    };
    open_verified(path, id, flags, write)
}

fn open_verified(
    path: &Path,
    id: Uuid,
    flags: OpenFlags,
    workspace_write: bool,
) -> Result<Connection, EngineError> {
    let metadata = std::fs::symlink_metadata(path)?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(refusal(
            "library store must be an explicit regular SQLite file",
        ));
    }
    let conn = Connection::open_with_flags(path, flags | OpenFlags::SQLITE_OPEN_NO_MUTEX)?;
    // Fail-fast locking is cancellable by the caller; never sleep on a viewport.
    conn.busy_timeout(std::time::Duration::ZERO)?;
    schema::verify(&conn, id, workspace_write)?;
    packed_payloads::install_reader(&conn)?;
    footprint_metadata::register_search(&conn)?;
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
    let (store_id, catalog, role): (String, String, String) = conn.query_row(
        "SELECT store_uuid,catalog,role FROM store_metadata WHERE singleton=1",
        [],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    let version = schema_v2::version(conn)?;
    let mut result = json!({"store_id":store_id,"role":role,"generation":generation(conn)?,"schema_version":version,"catalog":serde_json::from_str::<Value>(&catalog)?});
    if version == 2 {
        result["catalog_scope"] = json!("retained_legacy_exchange_baseline_only");
        let (heads, roots, retired, retired_roots): (u64,u64,u64,u64) = conn.query_row(
            "WITH retired(id) AS (SELECT json_extract(result,'$.asset.asset_id') FROM workspace_transactions WHERE operation='retire')
             SELECT head_count, root_count,
             (SELECT count(*) FROM retired JOIN workspace_heads ON asset_uuid=id),
             (SELECT count(*) FROM retired JOIN collection_members ON asset_uuid=id) FROM head_state",
            [], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)))?;
        result["active_assets"] = json!(heads - retired);
        result["root_count"] = json!(roots - retired_roots);
        result["retired_selected_assets"] = json!(retired);
        result["retained_root_count"] = json!(roots);
        let (undo, redo) = v2::history::hints(conn)?;
        result["undo_transaction_id"] = json!(undo);
        result["redo_transaction_id"] = json!(redo);
    }
    Ok(result)
}

#[cfg(test)]
mod coalesce_apply_tests;
#[cfg(test)]
mod kind_index_tests;
#[cfg(test)]
mod tests;
