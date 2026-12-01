#![allow(dead_code)]

// eda-engine-daemon: JSON-RPC server over Unix socket.
// Owns engine sessions. MCP server connects here.
// See specs/MCP_API_SPEC.md for the RPC protocol.
//
// Current slice:
// - typed JSON-RPC request/response envelopes
// - in-process dispatcher for a minimal future MCP path
// - no socket transport yet

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};

use anyhow::Result;
use eda_engine::api::{
    ComponentReplacementPolicy, ComponentReplacementScope, Engine,
    PolicyDrivenComponentReplacementInput, ScopedComponentReplacementOverride,
    ScopedComponentReplacementPlanEdit, ScopedComponentReplacementPolicyInput, SetNetClassInput,
    ViolationDomain,
};
use eda_engine::rules::ast::RuleType;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

mod check_run_view;
mod dispatch;
mod native_board_process;
mod native_edit_companion;
mod native_history;
mod native_proposal;
mod preferences_state;
use dispatch::{dispatch_request, dispatch_request_with_preferences};
use native_edit_companion::NativeEditCompanion;
use preferences_state::PreferencesDaemonState;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct JsonRpcRequest {
    jsonrpc: String,
    id: Value,
    method: String,
    params: Value,
}

impl JsonRpcRequest {
    fn to_json(&self) -> Result<String> {
        Ok(serde_json::to_string(self)?)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct JsonRpcResponse {
    jsonrpc: String,
    id: Value,
    result: Option<Value>,
    error: Option<JsonRpcError>,
}

impl JsonRpcResponse {
    fn from_json(payload: &str) -> Result<Self> {
        Ok(serde_json::from_str(payload)?)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct JsonRpcError {
    code: i32,
    message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct OpenProjectParams {
    path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct SearchPoolParams {
    query: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct SymbolFieldsParams {
    symbol_uuid: uuid::Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct UuidParams {
    uuid: uuid::Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ExplainViolationParams {
    domain: ViolationDomain,
    index: Option<usize>,
    fingerprint: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct RunDrcParams {
    rules: Option<Vec<RuleType>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct SaveParams {
    path: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct PolicyDrivenComponentReplacementParams {
    uuid: uuid::Uuid,
    policy: ComponentReplacementPolicy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ApplyComponentReplacementPolicyParams {
    replacements: Vec<PolicyDrivenComponentReplacementParams>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
struct ComponentReplacementScopeParams {
    reference_prefix: Option<String>,
    value_equals: Option<String>,
    current_package_uuid: Option<uuid::Uuid>,
    current_part_uuid: Option<uuid::Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ApplyScopedComponentReplacementPolicyParams {
    scope: ComponentReplacementScopeParams,
    policy: ComponentReplacementPolicy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ApplyScopedComponentReplacementPlanParams {
    plan: eda_engine::api::ScopedComponentReplacementPlan,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct NativeDescribeParams {
    project_root: PathBuf,
    #[serde(default)]
    confirm_durable: bool,
    #[serde(default)]
    include_model: bool,
    #[serde(default)]
    include_library: bool,
    #[serde(default)]
    library_geometry_selection: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RevisionQueryParams {
    project_root: PathBuf,
    query: String,
    as_of_sequence: Option<u64>,
    expected_model_revision: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct NativeWriteParams {
    project_root: PathBuf,
    verb: String,
    #[serde(default)]
    params: Value,
    reason: String,
    actor: Option<String>,
    source: Option<String>,
    expected_model_revision: Option<String>,
    #[serde(default)]
    dry_run: bool,
    #[serde(default)]
    batch_id: Option<uuid::Uuid>,
    #[serde(default)]
    expected_transaction_tip: Option<uuid::Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct GetScopedComponentReplacementPlanParams {
    scope: ComponentReplacementScopeParams,
    policy: ComponentReplacementPolicy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ScopedComponentReplacementOverrideParams {
    component_uuid: uuid::Uuid,
    target_package_uuid: uuid::Uuid,
    target_part_uuid: uuid::Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct EditScopedComponentReplacementPlanParams {
    plan: eda_engine::api::ScopedComponentReplacementPlan,
    exclude_component_uuids: Vec<uuid::Uuid>,
    overrides: Vec<ScopedComponentReplacementOverrideParams>,
}

fn open_project(engine: &mut Engine, path: &Path) -> Result<Value> {
    let report = engine.import(path)?;
    Ok(json!({
        "kind": report.kind.as_str(),
        "source": report.source.display().to_string(),
        "counts": report.counts,
        "warnings": report.warnings,
        "metadata": report.metadata,
    }))
}

fn success_response(id: Value, result: Value) -> JsonRpcResponse {
    JsonRpcResponse {
        jsonrpc: "2.0".into(),
        id,
        result: Some(result),
        error: None,
    }
}

fn error_response(id: Value, code: i32, message: &str) -> JsonRpcResponse {
    JsonRpcResponse {
        jsonrpc: "2.0".into(),
        id,
        result: None,
        error: Some(JsonRpcError {
            code,
            message: message.into(),
        }),
    }
}

fn serialized_success_response<T: Serialize>(id: Value, payload: T) -> JsonRpcResponse {
    match serde_json::to_value(payload) {
        Ok(result) => success_response(id, result),
        Err(err) => error_response(id, -32603, &format!("failed to serialize result: {err}")),
    }
}

fn main() {
    if let Err(err) =
        eda_engine::api::native_write::library_assets::initialize_library_service_from_environment()
    {
        eprintln!("eda-engine-daemon: library host policy: {err}");
        std::process::exit(1);
    }
    match parse_socket_arg() {
        Some(path) => {
            let owned_companion =
                std::env::var("DATUM_NATIVE_EDIT_LIFETIME_STDIN").as_deref() == Ok("1");
            if let Err(err) = serve_socket(&path, owned_companion) {
                eprintln!("eda-engine-daemon: {err:#}");
                std::process::exit(1);
            }
        }
        None => {
            eprintln!("usage: eda-engine-daemon --socket /path/to/eda.sock");
            std::process::exit(1);
        }
    }
}

fn parse_socket_arg() -> Option<PathBuf> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--socket" {
            return args.next().map(PathBuf::from);
        }
    }
    None
}

fn serve_socket(path: &Path, owned_companion: bool) -> Result<()> {
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    let listener = UnixListener::bind(path)?;
    let companion = owned_companion
        .then(|| NativeEditCompanion::watch_stdin(path))
        .transpose()?;
    let mut engine = Engine::new()?;
    let mut preferences = PreferencesDaemonState::open_installed()?;

    for stream in listener.incoming() {
        let stream = stream?;
        if let Some(companion) = &companion
            && !companion.register_connection(&stream)?
        {
            break;
        }
        let result = handle_client_inner(
            &mut engine,
            Some(&mut preferences),
            stream,
            companion.as_ref(),
        );
        if let Some(companion) = &companion {
            companion.clear_connection();
            if companion.stopped() {
                // EOF may close the reply socket during a completed operation.
                break;
            }
        }
        if let Err(error) = result {
            // A caller may abandon a response after its operation committed.
            // Keep the companion available without replaying that operation.
            let disconnected = error.downcast_ref::<std::io::Error>().is_some_and(|error| {
                matches!(
                    error.kind(),
                    std::io::ErrorKind::BrokenPipe
                        | std::io::ErrorKind::ConnectionReset
                        | std::io::ErrorKind::ConnectionAborted
                )
            });
            if !disconnected {
                return Err(error);
            }
        }
    }

    Ok(())
}

fn handle_client(engine: &mut Engine, stream: UnixStream) -> Result<()> {
    handle_client_inner(engine, None, stream, None)
}

fn handle_client_with_preferences(
    engine: &mut Engine,
    preferences: &mut PreferencesDaemonState,
    stream: UnixStream,
) -> Result<()> {
    handle_client_inner(engine, Some(preferences), stream, None)
}

fn handle_client_inner(
    engine: &mut Engine,
    mut preferences: Option<&mut PreferencesDaemonState>,
    mut stream: UnixStream,
    companion: Option<&NativeEditCompanion>,
) -> Result<()> {
    let reader_stream = stream.try_clone()?;
    let mut reader = BufReader::new(reader_stream);
    let mut line = String::new();

    loop {
        line.clear();
        let read = reader.read_line(&mut line)?;
        if read == 0 || companion.is_some_and(NativeEditCompanion::stopped) {
            break;
        }

        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let response = match serde_json::from_str::<JsonRpcRequest>(trimmed) {
            Ok(request) => match preferences.as_deref_mut() {
                Some(preferences) => {
                    dispatch_request_with_preferences(engine, preferences, request)
                }
                None => dispatch_request(engine, request),
            },
            Err(err) => error_response(json!(null), -32700, &format!("parse error: {err}")),
        };
        let encoded = serde_json::to_string(&response)?;
        stream.write_all(encoded.as_bytes())?;
        stream.write_all(b"\n")?;
        stream.flush()?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn kicad_fixture_path(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../engine/testdata/import/kicad")
            .join(name)
    }

    fn eagle_fixture_path(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../engine/testdata/import/eagle")
            .join(name)
    }

    fn temp_socket_path(name: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time should be valid")
            .as_nanos();
        std::env::temp_dir().join(format!("{}_{}_{}.sock", name, std::process::id(), unique))
    }

    fn read_json_line(stream: UnixStream) -> JsonRpcResponse {
        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        reader.read_line(&mut line).expect("response should read");
        JsonRpcResponse::from_json(&line).expect("response should parse")
    }

    #[path = "main_tests_dispatch_followups_transport.rs"]
    mod dispatch_followups_transport;
    #[path = "main_tests_dispatch_replacements.rs"]
    mod dispatch_replacements;
    #[path = "main_tests_mutation_basics.rs"]
    mod mutation_basics;
    #[path = "main_tests_native_write.rs"]
    mod native_write;
    #[path = "main_tests_query_check.rs"]
    mod query_check;
    #[path = "main_tests_query_check_runs.rs"]
    mod query_check_runs;
    #[path = "main_tests_revision.rs"]
    mod revision;
    #[path = "main_tests_session_pool.rs"]
    mod session_pool;
    #[path = "main_tests_session_pool_replacements.rs"]
    mod session_pool_replacements;
}

mod native_write;
