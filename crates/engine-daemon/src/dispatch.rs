use eda_engine::substrate::{Operation, ProjectResolver};

use super::check_run_view::{
    daemon_drc_check_run_view, daemon_erc_check_run_view, explain_drc_finding_by_fingerprint,
    explain_erc_finding_by_fingerprint,
};
use super::preferences_state::{
    HostPreferenceAuthorizationParams, HostPreferenceProductParams, McpPreferenceProductParams,
    McpProjectGenesisParams, PreferencesDaemonState,
};
use super::*;
#[path = "library_store.rs"]
mod library_store;

pub(super) fn dispatch_request(engine: &mut Engine, request: JsonRpcRequest) -> JsonRpcResponse {
    dispatch_request_inner(engine, None, request)
}

pub(super) fn dispatch_request_with_preferences(
    engine: &mut Engine,
    preferences: &mut PreferencesDaemonState,
    request: JsonRpcRequest,
) -> JsonRpcResponse {
    dispatch_request_inner(engine, Some(preferences), request)
}

fn dispatch_request_inner(
    engine: &mut Engine,
    preferences: Option<&mut PreferencesDaemonState>,
    request: JsonRpcRequest,
) -> JsonRpcResponse {
    if request.jsonrpc != "2.0" {
        return error_response(request.id, -32600, "invalid jsonrpc version");
    }

    if request.method == "preferences.mcp_product" {
        let Some(preferences) = preferences else {
            return error_response(request.id, -32601, "preferences service is unavailable");
        };
        let raw_params = request.params.clone();
        return match serde_json::from_value::<McpPreferenceProductParams>(request.params) {
            Ok(params) => match preferences.execute_mcp(params.request, params.actor) {
                Ok(response) => serialized_success_response(request.id, response),
                Err(message) => error_response(request.id, -32602, &message),
            },
            // A decode failure (e.g. serde deny_unknown_fields) otherwise falls
            // through to a bare JSON-RPC -32602 with no symbolic code. Surface the
            // supported-schema contract's structured invalid_request (unknown field
            // in a supported schema) or unsupported_schema_version instead.
            Err(err) => serialized_success_response(
                request.id,
                preferences
                    .product_decode_rejection(&raw_params, &format!("invalid params: {err}")),
            ),
        };
    }

    if request.method == "preferences.host_product" {
        let Some(preferences) = preferences else {
            return error_response(request.id, -32601, "preferences service is unavailable");
        };
        let raw_params = request.params.clone();
        return match serde_json::from_value::<HostPreferenceProductParams>(request.params) {
            Ok(params) => match preferences.execute_host(params.request, params.actor) {
                Ok(response) => serialized_success_response(request.id, response),
                Err(message) => error_response(request.id, -32602, &message),
            },
            // Like the MCP route: surface the product service's symbolic decode rejection
            // (unknown field in a supported schema / unsupported schema version) instead of a
            // bare JSON-RPC -32602 with no typed code.
            Err(err) => serialized_success_response(
                request.id,
                preferences
                    .product_decode_rejection(&raw_params, &format!("invalid params: {err}")),
            ),
        };
    }

    if request.method == "project.genesis" {
        let Some(preferences) = preferences else {
            return error_response(request.id, -32601, "Project genesis service is unavailable");
        };
        return match serde_json::from_value::<McpProjectGenesisParams>(request.params) {
            Ok(params) => match preferences.execute_project_genesis(params.request, params.actor) {
                Ok(response) => serialized_success_response(request.id, response),
                Err(message) => error_response(request.id, -32602, &message),
            },
            Err(err) => error_response(request.id, -32602, &format!("invalid params: {err}")),
        };
    }

    if request.method == "preferences.authorize_mcp" {
        let Some(preferences) = preferences else {
            return error_response(request.id, -32601, "Preferences service is unavailable");
        };
        return match serde_json::from_value::<HostPreferenceAuthorizationParams>(request.params) {
            Ok(params) => match preferences.authorize_mcp_apply(params.request, params.actor) {
                Ok(response) => serialized_success_response(request.id, response),
                Err(message) => error_response(request.id, -32602, &message),
            },
            Err(err) => error_response(request.id, -32602, &format!("invalid params: {err}")),
        };
    }

    match request.method.as_str() {
        "open_project" => match serde_json::from_value::<OpenProjectParams>(request.params) {
            Ok(params) => match open_project(engine, &params.path) {
                Ok(report) => serialized_success_response(request.id, report),
                Err(err) => error_response(request.id, -32000, &err.to_string()),
            },
            Err(err) => error_response(request.id, -32602, &format!("invalid params: {err}")),
        },
        "close_project" => {
            engine.close_project();
            success_response(request.id, json!({"closed": true}))
        }
        // FENCE: `save` is imported-session KiCad write-back only — part of the
        // one-time converter (decision 011). It persists the in-memory imported
        // board back to KiCad text plus sidecars and is never a public mutation
        // surface for native projects; native writes commit through
        // `native.write` (single journaled commit path).
        "save" => match serde_json::from_value::<SaveParams>(request.params) {
            Ok(params) => {
                let saved = match params.path {
                    Some(path) => engine.save(&path).map(|_| path),
                    None => engine.save_to_original(),
                };
                match saved {
                    Ok(path) => {
                        success_response(request.id, json!({"path": path.display().to_string()}))
                    }
                    Err(err) => error_response(request.id, -32027, &err.to_string()),
                }
            }
            Err(err) => error_response(request.id, -32602, &format!("invalid params: {err}")),
        },
        "undo" => match engine.undo() {
            Ok(result) => serialized_success_response(request.id, result),
            Err(err) => error_response(request.id, -32029, &err.to_string()),
        },
        "redo" => match engine.redo() {
            Ok(result) => serialized_success_response(request.id, result),
            Err(err) => error_response(request.id, -32030, &err.to_string()),
        },
        "search_pool" => match serde_json::from_value::<SearchPoolParams>(request.params) {
            Ok(params) => match engine.search_pool(&params.query) {
                Ok(parts) => serialized_success_response(request.id, parts),
                Err(err) => error_response(request.id, -32019, &err.to_string()),
            },
            Err(err) => error_response(request.id, -32602, &format!("invalid params: {err}")),
        },
        "get_part" => match serde_json::from_value::<UuidParams>(request.params) {
            Ok(params) => match engine.get_part(&params.uuid) {
                Ok(part) => serialized_success_response(request.id, part),
                Err(err) => error_response(request.id, -32024, &err.to_string()),
            },
            Err(err) => error_response(request.id, -32602, &format!("invalid params: {err}")),
        },
        "get_package" => match serde_json::from_value::<UuidParams>(request.params) {
            Ok(params) => match engine.get_package(&params.uuid) {
                Ok(package) => serialized_success_response(request.id, package),
                Err(err) => error_response(request.id, -32025, &err.to_string()),
            },
            Err(err) => error_response(request.id, -32602, &format!("invalid params: {err}")),
        },
        "get_package_change_candidates" => {
            match serde_json::from_value::<UuidParams>(request.params) {
                Ok(params) => match engine.get_package_change_candidates(&params.uuid) {
                    Ok(report) => serialized_success_response(request.id, report),
                    Err(err) => error_response(request.id, -32031, &err.to_string()),
                },
                Err(err) => error_response(request.id, -32602, &format!("invalid params: {err}")),
            }
        }
        "get_part_change_candidates" => {
            match serde_json::from_value::<UuidParams>(request.params) {
                Ok(params) => match engine.get_part_change_candidates(&params.uuid) {
                    Ok(report) => serialized_success_response(request.id, report),
                    Err(err) => error_response(request.id, -32042, &err.to_string()),
                },
                Err(err) => error_response(request.id, -32602, &format!("invalid params: {err}")),
            }
        }
        "get_component_replacement_plan" => {
            match serde_json::from_value::<UuidParams>(request.params) {
                Ok(params) => match engine.get_component_replacement_plan(&params.uuid) {
                    Ok(report) => serialized_success_response(request.id, report),
                    Err(err) => error_response(request.id, -32043, &err.to_string()),
                },
                Err(err) => error_response(request.id, -32602, &format!("invalid params: {err}")),
            }
        }
        "get_scoped_component_replacement_plan" => {
            match serde_json::from_value::<GetScopedComponentReplacementPlanParams>(request.params)
            {
                Ok(params) => match engine.get_scoped_component_replacement_plan(
                    ScopedComponentReplacementPolicyInput {
                        scope: ComponentReplacementScope {
                            reference_prefix: params.scope.reference_prefix,
                            value_equals: params.scope.value_equals,
                            current_package_uuid: params.scope.current_package_uuid,
                            current_part_uuid: params.scope.current_part_uuid,
                        },
                        policy: params.policy,
                    },
                ) {
                    Ok(report) => serialized_success_response(request.id, report),
                    Err(err) => error_response(request.id, -32049, &err.to_string()),
                },
                Err(err) => error_response(request.id, -32602, &format!("invalid params: {err}")),
            }
        }
        "edit_scoped_component_replacement_plan" => {
            match serde_json::from_value::<EditScopedComponentReplacementPlanParams>(request.params)
            {
                Ok(params) => match engine.edit_scoped_component_replacement_plan(
                    params.plan,
                    ScopedComponentReplacementPlanEdit {
                        exclude_component_uuids: params.exclude_component_uuids,
                        overrides: params
                            .overrides
                            .into_iter()
                            .map(|item| ScopedComponentReplacementOverride {
                                component_uuid: item.component_uuid,
                                target_package_uuid: item.target_package_uuid,
                                target_part_uuid: item.target_part_uuid,
                            })
                            .collect(),
                    },
                ) {
                    Ok(report) => serialized_success_response(request.id, report),
                    Err(err) => error_response(request.id, -32051, &err.to_string()),
                },
                Err(err) => error_response(request.id, -32602, &format!("invalid params: {err}")),
            }
        }
        // FENCE — terminally frozen imported-session compatibility arms.
        //
        // The four arms below (`apply_component_replacement_policy`,
        // `apply_scoped_component_replacement_policy`,
        // `apply_scoped_component_replacement_plan`, `set_net_class`) mutate the
        // legacy in-memory imported-board `api::Engine` without the substrate
        // commit()/journal path. They are kept only for imported-session
        // compatibility inside the one-time converter (decision 011); no
        // journaled equivalent will be built for them and they die with the
        // converter session. They are fenced hidden on the MCP side by
        // `NON_JOURNALED_DAEMON_WRITE_METHODS` (tools_catalog_data.py), locked
        // two-directionally by scripts/check_daemon_write_parity.py.
        //
        // The eleven retired sibling arms (move_component, rotate_component,
        // flip_component, set_value, set_reference, assign_part, set_package,
        // set_package_with_part, replace_component, replace_components,
        // apply_component_replacement_plan) were removed once their canonical
        // journaled replacements shipped (datum.pcb.* / datum.proposal.*).
        "apply_component_replacement_policy" => {
            match serde_json::from_value::<ApplyComponentReplacementPolicyParams>(request.params) {
                Ok(params) => match engine.apply_component_replacement_policy(
                    params
                        .replacements
                        .into_iter()
                        .map(|item| PolicyDrivenComponentReplacementInput {
                            uuid: item.uuid,
                            policy: item.policy,
                        })
                        .collect(),
                ) {
                    Ok(result) => serialized_success_response(request.id, result),
                    Err(err) => error_response(request.id, -32045, &err.to_string()),
                },
                Err(err) => error_response(request.id, -32602, &format!("invalid params: {err}")),
            }
        }
        "apply_scoped_component_replacement_policy" => {
            match serde_json::from_value::<ApplyScopedComponentReplacementPolicyParams>(
                request.params,
            ) {
                Ok(params) => match engine.apply_scoped_component_replacement_policy(
                    ScopedComponentReplacementPolicyInput {
                        scope: ComponentReplacementScope {
                            reference_prefix: params.scope.reference_prefix,
                            value_equals: params.scope.value_equals,
                            current_package_uuid: params.scope.current_package_uuid,
                            current_part_uuid: params.scope.current_part_uuid,
                        },
                        policy: params.policy,
                    },
                ) {
                    Ok(result) => serialized_success_response(request.id, result),
                    Err(err) => error_response(request.id, -32046, &err.to_string()),
                },
                Err(err) => error_response(request.id, -32602, &format!("invalid params: {err}")),
            }
        }
        "apply_scoped_component_replacement_plan" => {
            match serde_json::from_value::<ApplyScopedComponentReplacementPlanParams>(
                request.params,
            ) {
                Ok(params) => match engine.apply_scoped_component_replacement_plan(params.plan) {
                    Ok(result) => serialized_success_response(request.id, result),
                    Err(err) => error_response(request.id, -32047, &err.to_string()),
                },
                Err(err) => error_response(request.id, -32602, &format!("invalid params: {err}")),
            }
        }
        "set_net_class" => match serde_json::from_value::<SetNetClassInput>(request.params) {
            Ok(params) => match engine.set_net_class(params) {
                Ok(result) => serialized_success_response(request.id, result),
                Err(err) => error_response(request.id, -32048, &err.to_string()),
            },
            Err(err) => error_response(request.id, -32602, &format!("invalid params: {err}")),
        },
        "get_board_summary" => match engine.get_board_summary() {
            Ok(summary) => serialized_success_response(request.id, summary),
            Err(err) => error_response(request.id, -32004, &err.to_string()),
        },
        "get_components" => match engine.get_components() {
            Ok(components) => serialized_success_response(request.id, components),
            Err(err) => error_response(request.id, -32008, &err.to_string()),
        },
        "get_netlist" => match engine.get_netlist() {
            Ok(nets) => serialized_success_response(request.id, nets),
            Err(err) => error_response(request.id, -32021, &err.to_string()),
        },
        "get_schematic_summary" => match engine.get_schematic_summary() {
            Ok(summary) => serialized_success_response(request.id, summary),
            Err(err) => error_response(request.id, -32005, &err.to_string()),
        },
        "get_sheets" => match engine.get_sheets() {
            Ok(sheets) => serialized_success_response(request.id, sheets),
            Err(err) => error_response(request.id, -32018, &err.to_string()),
        },
        "get_labels" => match engine.get_labels(None) {
            Ok(labels) => serialized_success_response(request.id, labels),
            Err(err) => error_response(request.id, -32009, &err.to_string()),
        },
        "get_symbols" => match engine.get_symbols(None) {
            Ok(symbols) => serialized_success_response(request.id, symbols),
            Err(err) => error_response(request.id, -32014, &err.to_string()),
        },
        "get_symbol_fields" => match serde_json::from_value::<SymbolFieldsParams>(request.params) {
            Ok(params) => match engine.get_symbol_fields(&params.symbol_uuid) {
                Ok(fields) => serialized_success_response(request.id, fields),
                Err(err) => error_response(request.id, -32022, &err.to_string()),
            },
            Err(err) => error_response(request.id, -32602, &format!("invalid params: {err}")),
        },
        "get_ports" => match engine.get_ports(None) {
            Ok(ports) => serialized_success_response(request.id, ports),
            Err(err) => error_response(request.id, -32010, &err.to_string()),
        },
        "get_buses" => match engine.get_buses(None) {
            Ok(buses) => serialized_success_response(request.id, buses),
            Err(err) => error_response(request.id, -32012, &err.to_string()),
        },
        "get_bus_entries" => match engine.get_bus_entries(None) {
            Ok(entries) => serialized_success_response(request.id, entries),
            Err(err) => error_response(request.id, -32023, &err.to_string()),
        },
        "get_noconnects" => match engine.get_noconnects(None) {
            Ok(noconnects) => serialized_success_response(request.id, noconnects),
            Err(err) => error_response(request.id, -32015, &err.to_string()),
        },
        "get_hierarchy" => match engine.get_hierarchy() {
            Ok(hierarchy) => serialized_success_response(request.id, hierarchy),
            Err(err) => error_response(request.id, -32013, &err.to_string()),
        },
        "get_net_info" => match engine.get_net_info() {
            Ok(nets) => serialized_success_response(request.id, nets),
            Err(err) => error_response(request.id, -32006, &err.to_string()),
        },
        "get_unrouted" => match engine.get_unrouted() {
            Ok(airwires) => serialized_success_response(request.id, airwires),
            Err(err) => error_response(request.id, -32016, &err.to_string()),
        },
        "get_schematic_net_info" => match engine.get_schematic_net_info() {
            Ok(nets) => serialized_success_response(request.id, nets),
            Err(err) => error_response(request.id, -32011, &err.to_string()),
        },
        "get_check_report" => match engine.get_check_report() {
            Ok(report) => serialized_success_response(request.id, report),
            Err(err) => error_response(request.id, -32001, &err.to_string()),
        },
        "get_connectivity_diagnostics" => match engine.get_connectivity_diagnostics() {
            Ok(diagnostics) => serialized_success_response(request.id, diagnostics),
            Err(err) => error_response(request.id, -32003, &err.to_string()),
        },
        "get_design_rules" => match engine.get_design_rules() {
            Ok(rules) => serialized_success_response(request.id, rules),
            Err(err) => error_response(request.id, -32020, &err.to_string()),
        },
        "run_erc" => match engine.run_erc_prechecks() {
            Ok(findings) => success_response(request.id, daemon_erc_check_run_view(&findings)),
            Err(err) => error_response(request.id, -32002, &err.to_string()),
        },
        "run_drc" => match serde_json::from_value::<RunDrcParams>(request.params) {
            Ok(params) => {
                match engine.run_drc(params.rules.as_deref().unwrap_or(default_drc_rules())) {
                    Ok(report) => success_response(request.id, daemon_drc_check_run_view(&report)),
                    Err(err) => error_response(request.id, -32017, &err.to_string()),
                }
            }
            Err(err) => error_response(request.id, -32602, &format!("invalid params: {err}")),
        },
        "explain_violation" => {
            match serde_json::from_value::<ExplainViolationParams>(request.params) {
                Ok(params) => explain_violation_response(engine, request.id, params),
                Err(err) => error_response(request.id, -32602, &format!("invalid params: {err}")),
            }
        }
        "native.describe" => match serde_json::from_value::<NativeDescribeParams>(request.params) {
            Ok(params) => native_describe_response(
                engine,
                request.id,
                &params.project_root,
                params.confirm_durable,
                params.include_model,
                params.include_library,
                params.library_geometry_selection,
            ),
            Err(err) => error_response(request.id, -32602, &format!("invalid params: {err}")),
        },
        "library.store" => library_store::response(engine, request.id, request.params),
        "native.proposal" => super::native_proposal::response(engine, request.id, request.params),
        "native.board_process" => {
            super::native_board_process::response(engine, request.id, request.params)
        }
        "native.write" => match super::native_write::parse_params(request.params) {
            Ok(params) => super::native_write::native_write_response(engine, request.id, params),
            Err(err) => error_response(request.id, -32602, &format!("invalid params: {err}")),
        },
        "revision.catalog" => serialized_success_response(
            request.id,
            eda_engine::api::native_write::revision::revision_public_catalog(),
        ),
        "revision.query" => match serde_json::from_value::<RevisionQueryParams>(request.params) {
            Ok(params) => revision_query_response(request.id, params),
            Err(err) => error_response(request.id, -32602, &format!("invalid params: {err}")),
        },
        _ => error_response(request.id, -32601, "method not found"),
    }
}

fn revision_query_response(request_id: Value, params: RevisionQueryParams) -> JsonRpcResponse {
    let model = match ProjectResolver::new(&params.project_root).resolve() {
        Ok(model) => model,
        Err(err) => return error_response(request_id, -32070, &err.to_string()),
    };
    let request = eda_engine::api::native_write::revision::RevisionQueryRequest {
        project_id: model.project.project_id,
        query: params.query,
        as_of_sequence: params.as_of_sequence,
        expected_model_revision: params.expected_model_revision,
    };
    match eda_engine::api::native_write::revision::query_revision_authority(
        &params.project_root,
        &request,
    ) {
        Ok(response) => serialized_success_response(request_id, response),
        Err(err) => error_response(request_id, -32070, &err.to_string()),
    }
}

fn explain_violation_response(
    engine: &mut Engine,
    request_id: Value,
    params: ExplainViolationParams,
) -> JsonRpcResponse {
    if let Some(fingerprint) = params.fingerprint.as_deref() {
        return match params.domain {
            ViolationDomain::Erc => match engine.run_erc_prechecks() {
                Ok(findings) => match explain_erc_finding_by_fingerprint(&findings, fingerprint) {
                    Some(explanation) => success_response(request_id, explanation),
                    None => error_response(
                        request_id,
                        -32026,
                        &format!("erc finding fingerprint `{fingerprint}` was not found"),
                    ),
                },
                Err(err) => error_response(request_id, -32026, &err.to_string()),
            },
            ViolationDomain::Drc => match engine.run_drc(default_drc_rules()) {
                Ok(report) => match explain_drc_finding_by_fingerprint(&report, fingerprint) {
                    Some(explanation) => success_response(request_id, explanation),
                    None => error_response(
                        request_id,
                        -32026,
                        &format!("drc finding fingerprint `{fingerprint}` was not found"),
                    ),
                },
                Err(err) => error_response(request_id, -32026, &err.to_string()),
            },
        };
    }
    let Some(index) = params.index else {
        return error_response(
            request_id,
            -32602,
            "invalid params: explain_violation requires either fingerprint or index",
        );
    };
    match engine.explain_violation(params.domain, index) {
        Ok(explanation) => serialized_success_response(request_id, explanation),
        Err(err) => error_response(request_id, -32026, &err.to_string()),
    }
}

/// `native.describe`: resolve the native project at `project_root` and report
/// the stale-guard anchor a `native.write` client needs (current
/// `model_revision`), plus the manifest name and journal length.
fn native_describe_response(
    engine: &mut Engine,
    request_id: Value,
    project_root: &Path,
    confirm_durable: bool,
    include_model: bool,
    include_library: bool,
    library_geometry_selection: Option<Value>,
) -> JsonRpcResponse {
    let resolved = if confirm_durable {
        engine.confirm_native_project_durable(project_root)
    } else {
        engine.read_native_project(project_root)
    };
    match resolved {
        Ok(model) => {
            let mut description = json!({
                "project_root": project_root.display().to_string(),
                "project_id": model.project.project_id,
                "project_name": model.project.name,
                "model_revision": model.model_revision.0,
                "journal_len": model.journal.len(),
                "durability_confirmed": confirm_durable,
                "transaction_tip": eda_engine::revision::transaction_tip(&model.journal),
                "diagnostics": model.diagnostics,
                "transactions": model.journal.iter().map(|t| json!({
                    "batch_id":t.batch_id,"transaction_id":t.transaction_id,
                    "reason":t.provenance.reason,"after_model_revision":t.after_model_revision.0
                })).collect::<Vec<_>>(),
                // Capability discovery: enumerate the existing native-write verb registry so a
                // GUI/agent client can learn the available operations for the one write path.
                // `target` is the domain segment of the `datum.<domain>.<verb>` id taxonomy
                // (e.g. `datum.project.set_name` -> `project`); the registry carries no per-verb
                // param schema, so none is reported (no schema invention).
                "native_write_verbs": eda_engine::api::native_write::registry::native_write_verbs()
                    .iter()
                    .map(|verb| json!({
                        "id": verb.id,
                        "target": verb.id.split('.').nth(1).unwrap_or(verb.id),
                    }))
                    .collect::<Vec<_>>(),
            });
            if include_model {
                let snapshot = match serde_json::to_value(&*model) {
                    Ok(snapshot) => snapshot,
                    Err(error) => return error_response(request_id, -32060, &error.to_string()),
                };
                description["model"] = snapshot;
            }
            if include_library {
                let context = eda_engine::api::native_write::registry::NativeWriteContext {
                    model: &model,
                    project_root,
                };
                description["library"] =
                    match eda_engine::api::native_write::library_assets::inspect_local_library(
                        &context,
                    ) {
                        Ok(snapshot) => snapshot,
                        Err(error) => {
                            return error_response(request_id, -32060, &error.to_string());
                        }
                    };
            }
            if let Some(selection) = library_geometry_selection {
                let context = eda_engine::api::native_write::registry::NativeWriteContext {
                    model: &model,
                    project_root,
                };
                description["library_geometry_selection"] =
                    match eda_engine::api::native_write::library_assets::inspect_geometry_selection(
                        &context, selection,
                    ) {
                        Ok(geometry) => geometry,
                        Err(error) => {
                            return error_response(request_id, -32060, &error.to_string());
                        }
                    };
            }
            success_response(request_id, description)
        }
        Err(err) => error_response(request_id, -32060, &err.to_string()),
    }
}

/// The serialized `kind` tag of one operation, for dry-run previews.
pub(super) fn operation_kind(operation: &Operation) -> String {
    serde_json::to_value(operation)
        .ok()
        .and_then(|value| {
            value
                .get("kind")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .unwrap_or_else(|| "unknown".to_string())
}

fn default_drc_rules() -> &'static [RuleType] {
    &[
        RuleType::Connectivity,
        RuleType::ClearanceCopper,
        RuleType::TrackWidth,
        RuleType::ViaHole,
        RuleType::ViaAnnularRing,
        RuleType::SilkClearance,
        RuleType::BoardEdge,
        RuleType::ProcessAperture,
    ]
}
