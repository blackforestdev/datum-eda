//! Schema2 operations use normalized SQL facts, not whole-catalog manifests.
use super::*;
use crate::substrate::library_asset_resolver::LibraryAssetLimits;

pub(crate) mod context;
mod definitions;
pub(crate) mod history;
pub(super) mod history_metadata;
pub(crate) mod identities;
mod legacy;
mod prospective;
pub(crate) mod query;
mod remap;
mod search;
mod upstream;
mod write;

pub(crate) use context::owner as contextual_owner;
pub(crate) use identities::{occupied as identity_occupied, owned as identity_owned};
pub(crate) use prospective::{admit_padstack_edit, validate_definition_plan};
pub(crate) use write::{affected, current, retry};

pub(super) fn request(
    conn: &mut Connection,
    request: Request,
    value: &Value,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    match request {
        Request::Publish { .. } => unreachable!(),
        Request::PreviewDefinition {
            expected_generation,
            base,
            definition,
            ..
        } => super::authoring::preview(conn, expected_generation, base, definition),
        Request::Retire {
            request_id,
            expected_generation,
            asset,
            ..
        } => super::retirement::retire(conn, request_id, expected_generation, asset, value),
        Request::RecordTriage {
            request_id,
            expected_generation,
            asset,
            finding,
            ..
        } => super::triage::record(
            conn,
            request_id,
            expected_generation,
            &asset,
            finding,
            value,
            limits,
        ),
        Request::QueryProperties { query, .. } => super::property_query::run(conn, query, limits),
        Request::QueryDeclared { kind, query, .. } => {
            super::declared_metadata::query(conn, &kind, query, limits)
        }
        Request::QueryParts { query, .. } => super::electrical_query::run(conn, query, limits),
        Request::QueryPackages { query, .. } => super::electrical_query::run(conn, query, limits),
        Request::QueryUnits { query, .. } => super::electrical_query::run(conn, query, limits),
        Request::QueryEntities { query, .. } => super::electrical_query::run(conn, query, limits),
        Request::QuerySymbols { query, .. } => super::electrical_query::run(conn, query, limits),
        Request::QueryPadstacks { query, .. } => super::padstack_query::run(conn, query, limits),
        Request::QueryFootprints { query, .. } => super::footprint_query::run(conn, query, limits),
        Request::CoalescePlan { .. } => super::coalesce::plan(conn, limits),
        Request::Inspect { .. } => query::inspect(conn, limits),
        Request::Search {
            query,
            offset,
            limit,
            expected_generation,
            kind,
            include_unavailable,
            ..
        } => query::search_kind(
            conn,
            &query,
            offset,
            limit,
            expected_generation,
            kind.as_deref(),
            include_unavailable,
            limits,
        ),
        Request::Get { asset, .. } => super::query::get(conn, &asset, limits),
        Request::History {
            asset_id,
            offset,
            limit,
            expected_generation,
            ..
        } => query::history(
            conn,
            asset_id,
            offset.unwrap_or(0),
            limit.unwrap_or(limits.files),
            expected_generation,
            limits,
        ),
        Request::Resolve {
            roots,
            expected_generation,
            ..
        } => resolve(conn, &roots, expected_generation, limits),
        Request::Backup {
            destination,
            store_id,
            upgrade_courtyard_projection,
        } => super::backup::backup(conn, &destination, store_id, upgrade_courtyard_projection),
        other => write::request(conn, other, value, limits),
    }
}

pub(super) fn resolve(
    conn: &mut Connection,
    roots: &[AssetRevisionRef],
    expected: u64,
    limits: LibraryAssetLimits,
) -> Result<Value, EngineError> {
    let tx = conn.transaction()?;
    if generation(&tx)? != expected {
        return Err(refusal("stale selected SQL closure generation"));
    }
    let snapshot = super::closure::resolve(&tx, roots, limits)?;
    let assets=snapshot.assets.iter().map(|(reference,asset)|{
        Ok(json!({"asset":reference,"kind":asset.revision().kind,"revision":asset.revision(),"provenance":asset.provenance(),"payload_json":std::str::from_utf8(asset.payload().raw_bytes()).map_err(|_|refusal("SQL payload is not UTF-8"))?}))
    }).collect::<Result<Vec<Value>,EngineError>>()?;
    let mut report = response(&tx)?;
    report["roots"] = json!(snapshot.manifest.roots);
    report["closure_digest"] = json!(snapshot.manifest.closure_digest);
    report["assets"] = json!(assets);
    tx.commit()?;
    Ok(report)
}
