//! Typed local authoring transport. Used on the application worker, never the
//! native input thread. The owned companion is distinct from imported sessions.
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    os::unix::{fs::DirBuilderExt, net::UnixStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};
use uuid::Uuid;

#[path = "native_board_delete.rs"]
pub mod board_delete;
#[path = "native_board_rule.rs"]
pub mod board_rule;

#[path = "native_library_client.rs"]
mod library;
pub use library::NativeLibraryEdit;
#[path = "native_library_store_client.rs"]
mod library_store;
#[path = "native_proposal_client.rs"]
mod proposal;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum NativeEditAction {
    MoveText {
        text: Uuid,
        sheet: Uuid,
        x_nm: i64,
        y_nm: i64,
        rotation_deg: Option<i32>,
    },
    Move {
        component: Uuid,
        x_nm: i64,
        y_nm: i64,
    },
    MoveBoardReference {
        component: Uuid,
        reference_element: Uuid,
        local_position: crate::PointNm,
    },
    MoveLabel {
        label: Uuid,
        x_nm: i64,
        y_nm: i64,
    },
    MoveConnectivity {
        object: Uuid,
        wire_edit:
            Option<eda_engine::api::native_write::schematic_wire_edit_adapter::WireEditParams>,
        x_nm: i64,
        y_nm: i64,
    },
    MoveDesign {
        x_nm: i64,
        y_nm: i64,
    },
    MoveSymbols {
        x_nm: i64,
        y_nm: i64,
        rotation_deg: i32,
        mirrored: bool,
    },
    MoveSymbol {
        symbol: Uuid,
        x_nm: i64,
        y_nm: i64,
        #[serde(default)]
        rotation_deg: Option<i32>,
        #[serde(default)]
        mirrored: Option<bool>,
    },
    Undo {
        expected_tip: Uuid,
    },
    Redo {
        expected_tip: Uuid,
    },
    Save,
    Proposal,
    Schematic,
    Library,
    LibraryAcquire,
    BoardTransfer,
    BoardRoute,
    DeleteBoardTrack {
        track: Uuid,
    },
    CreateBoardClearance,
    BoardZone,
    BoardOutline,
    PrepareBoardSources {
        board: Uuid,
    },
}

impl NativeEditAction {
    /// One exhaustive Move classification shared by every queue, view-guard
    /// and commit gate. The match is deliberately total with no wildcard so
    /// a new action variant fails compilation here instead of silently
    /// missing a gate (the run94 MoveConnectivity commit-gate omission).
    pub fn is_move(&self) -> bool {
        match self {
            Self::Move { .. }
            | Self::MoveBoardReference { .. }
            | Self::MoveSymbol { .. }
            | Self::MoveSymbols { .. }
            | Self::MoveDesign { .. }
            | Self::MoveText { .. }
            | Self::MoveLabel { .. }
            | Self::MoveConnectivity { .. } => true,
            Self::Undo { .. }
            | Self::Redo { .. }
            | Self::Save
            | Self::Proposal
            | Self::Schematic
            | Self::Library
            | Self::LibraryAcquire
            | Self::BoardTransfer
            | Self::CreateBoardClearance
            | Self::BoardRoute
            | Self::DeleteBoardTrack { .. }
            | Self::BoardOutline
            | Self::BoardZone
            | Self::PrepareBoardSources { .. } => false,
        }
    }
}
#[derive(Clone, Debug)]
pub struct NativeEditIntent {
    pub clearance_rule: Option<board_rule::BoardClearanceRule>,
    pub project_root: PathBuf,
    pub project_id: Uuid,
    pub expected_revision: String,
    pub expected_tip: Option<Uuid>,
    pub action: NativeEditAction,
    pub request_id: Uuid,
    pub proposal:
        Option<eda_engine::api::native_write::schematic_delete_proposal::NativeProposalAction>,
    pub symbol_group:
        Option<eda_engine::api::native_write::schematic_symbol_move::SymbolMoveSetRequest>,
    pub symbol_alignment:
        Option<eda_engine::api::native_write::schematic_alignment::SymbolAlignmentRequest>,
    pub schematic: Option<crate::schematic_authoring::SchematicEditRequest>,
    pub library: Option<NativeLibraryEdit>,
    pub board_transfer:
        Option<eda_engine::api::native_write::schematic_board_transfer::TransferRequest>,
    pub board_route: Option<eda_engine::api::native_write::board_routing::route::RouteRequest>,
    pub board_zone: Option<crate::workspace_tools::board_zones::NativeZoneEdit>,
    pub board_outline: Option<eda_engine::api::native_write::board_layout::outline::OutlineRequest>,
    pub instance_path: Vec<Uuid>,
    pub library_acquisition:
        Option<eda_engine::api::native_write::library_acquisition::LibraryAcquisitionRequest>,
}
impl NativeEditIntent {
    pub fn new(
        project_root: PathBuf,
        project_id: Uuid,
        expected_revision: String,
        expected_tip: Option<Uuid>,
        action: NativeEditAction,
    ) -> Self {
        Self {
            project_root,
            project_id,
            expected_revision,
            expected_tip,
            action,
            request_id: Uuid::new_v4(),
            schematic: None,
            board_transfer: None,
            clearance_rule: None,
            board_route: None,
            board_zone: None,
            board_outline: None,
            symbol_group: None,
            symbol_alignment: None,
            proposal: None,
            library: None,
            library_acquisition: None,
            instance_path: Vec::new(),
        }
    }

    fn validate_route_payload(&self) -> Result<()> {
        if !matches!(self.action, NativeEditAction::BoardRoute) {
            anyhow::ensure!(
                self.board_route.is_none(),
                "Route payload does not match edit action"
            );
            return Ok(());
        }
        let request = self
            .board_route
            .as_ref()
            .context("Route edit payload missing")?;
        anyhow::ensure!(
            request.basis.project == self.project_id
                && request.basis.revision.0 == self.expected_revision
                && request.basis.tip == self.expected_tip,
            "Route source basis does not match prepared intent"
        );
        anyhow::ensure!(
            self.proposal.is_none()
                && self.schematic.is_none()
                && self.library.is_none()
                && self.library_acquisition.is_none()
                && self.board_transfer.is_none()
                && self.board_zone.is_none()
                && self.symbol_group.is_none()
                && self.symbol_alignment.is_none()
                && self.instance_path.is_empty(),
            "Route intent contains another editor's payload"
        );
        Ok(())
    }
}

#[derive(Debug)]
pub struct NativeEditReceipt {
    pub applied: bool,
    pub reconciled: bool,
    pub proposal_refusal: Option<String>,
    /// Null only when a confirmed Proposal response outlived a failed snapshot.
    /// The worker must recover a fresh description before any model publication.
    pub description: Value,
    pub proposal:
        Option<eda_engine::api::native_write::schematic_delete_proposal::NativeProposalResponse>,
}

pub struct NativeProjectClient {
    child: Child,
    directory: PathBuf,
    socket: PathBuf,
}
impl NativeProjectClient {
    pub fn spawn() -> Result<Self> {
        let binary = crate::cli_bridge::resolve_daemon_companion()?;
        let parent = std::env::var_os("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        let directory = parent.join(format!("datum-native-edit-{}", Uuid::new_v4()));
        std::fs::DirBuilder::new().mode(0o700).create(&directory)?;
        let socket = directory.join("engine.sock");
        let spawned = Command::new(&binary)
            .arg("--socket")
            .arg(&socket)
            .env("DATUM_NATIVE_EDIT_LIFETIME_STDIN", "1")
            // Child retains the pipe writer across temporary worker-thread exits.
            // Process death closes it even when NativeProjectClient::Drop cannot run.
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::inherit())
            .spawn();
        let child = match spawned {
            Ok(child) => child,
            Err(error) => {
                let _ = std::fs::remove_dir(&directory);
                return Err(error).with_context(|| {
                    format!("start native writer companion {}", binary.display())
                });
            }
        };
        let mut client = Self {
            child,
            directory,
            socket,
        };
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            if client.socket.exists() {
                break;
            }
            if let Some(status) = client.child.try_wait()? {
                bail!("native writer companion exited: {status}");
            }
            if Instant::now() >= until {
                bail!("native writer companion did not become available");
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        Ok(client)
    }
    fn call(&self, method: &str, params: Value, id: Uuid) -> Result<Value> {
        let started = Instant::now();
        let mut stream = UnixStream::connect(&self.socket)?;
        stream.set_read_timeout(Some(Duration::from_secs(30)))?;
        stream.set_write_timeout(Some(Duration::from_secs(30)))?;
        serde_json::to_writer(
            &mut stream,
            &json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}),
        )?;
        stream.write_all(b"\n")?;
        stream.flush()?;
        let mut line = String::new();
        BufReader::new(stream).read_line(&mut line)?;
        let mut response: Value =
            serde_json::from_str(&line).context("native writer receipt unavailable")?;
        if std::env::var_os("DATUM_TRACE_TIMING").is_some() {
            crate::trace_protocol_timing(format!(
                "native RPC {method} {}ms",
                started.elapsed().as_millis()
            ));
        }
        if response.get("id") != Some(&json!(id)) {
            bail!("native writer receipt identity mismatch");
        }
        if let Some(error) = response.get("error").filter(|e| !e.is_null()) {
            bail!(
                "{}",
                error
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("native write refused")
            );
        }
        response
            .get_mut("result")
            .map(Value::take)
            .context("native writer result missing")
    }
    /// Best-effort startup preparation, never a durability or write receipt.
    /// Every actual edit still freshly describes and guards the Project. The
    /// describe response is returned so startup can learn the engine's
    /// native-write verb catalog (truthful menu enablement) without a second
    /// round trip; callers that only warm the companion may ignore it.
    pub fn prepare_read(&self, root: &Path) -> Result<Value> {
        self.call(
            "native.describe",
            json!({"project_root":root}),
            Uuid::new_v4(),
        )
    }

    pub fn describe(&self, root: &Path) -> Result<Value> {
        self.describe_snapshot(root, false)
    }
    fn describe_snapshot(&self, root: &Path, include_model: bool) -> Result<Value> {
        let result = self.call(
            "native.describe",
            json!({"project_root":root,"confirm_durable":true,"include_model":include_model}),
            Uuid::new_v4(),
        )?;
        if result.get("durability_confirmed") != Some(&json!(true)) {
            bail!(
                "Native writer companion did not confirm Project durability; use the matching build"
            );
        }
        Ok(result)
    }
    /// One complete existing DesignModel paired with the same fresh durable
    /// response. No persistence or mutation representation is introduced.
    pub fn read_model(
        &self,
        root: &Path,
        expected: &Value,
    ) -> Result<eda_engine::substrate::DesignModel> {
        // A complete model already paired with the operation's fresh durable
        // reconciliation is sufficient for preparation. Publication still
        // requires the worker's final fresh revision/tip/durability check.
        if let Some(snapshot) = expected.get("model") {
            anyhow::ensure!(
                expected.get("durability_confirmed") == Some(&json!(true)),
                "Snapshot durability was not confirmed"
            );
            let model =
                <eda_engine::substrate::DesignModel as serde::Deserialize>::deserialize(snapshot)?;
            validate_read_model(root, expected, expected, &model)?;
            return Ok(model);
        }
        let mut description = self.call(
            "native.describe",
            json!({"project_root":root,"confirm_durable":true,"include_model":true}),
            Uuid::new_v4(),
        )?;
        anyhow::ensure!(
            description.get("durability_confirmed") == Some(&json!(true)),
            "Snapshot durability was not confirmed"
        );
        let model: eda_engine::substrate::DesignModel = serde_json::from_value(
            description
                .get_mut("model")
                .context("Matching complete engine snapshot unavailable")?
                .take(),
        )?;
        validate_read_model(root, expected, &description, &model)?;
        Ok(model)
    }

    pub fn execute(&self, intent: &NativeEditIntent) -> Result<NativeEditReceipt> {
        intent.validate_outline_payload()?;
        intent.validate_zone_payload()?;
        intent.validate_board_rule_payload()?;
        intent.validate_route_payload()?;
        let initial = self.describe(&intent.project_root)?;
        if initial.get("transaction_tip") != Some(&json!(intent.expected_tip)) {
            bail!("Project history changed since the edit began; refresh before editing");
        }
        if initial.get("project_id") != Some(&json!(intent.project_id))
            || initial.get("model_revision").and_then(Value::as_str)
                != Some(intent.expected_revision.as_str())
        {
            bail!("Project changed since the edit began; refresh before editing");
        }
        if let NativeEditAction::Proposal = intent.action {
            return self.execute_proposal(intent);
        }
        if let NativeEditAction::Save = intent.action {
            if initial
                .get("diagnostics")
                .and_then(Value::as_array)
                .is_some_and(|ds| {
                    ds.iter().any(|d| {
                        d.get("code").and_then(Value::as_str).is_some_and(|c| {
                            c.starts_with("journal_") || c == "revision_integrity_unavailable"
                        })
                    })
                })
            {
                bail!("Save not confirmed: Project integrity needs recovery");
            }
            return Ok(NativeEditReceipt {
                applied: false,
                reconciled: false,
                description: initial,
                proposal: None,
                proposal_refusal: None,
            });
        }
        let (verb, params) = match intent.action {
            NativeEditAction::Move {
                component,
                x_nm,
                y_nm,
            } => (
                "datum.pcb.move_component",
                json!({"component":component,"x_nm":x_nm,"y_nm":y_nm}),
            ),
            NativeEditAction::MoveBoardReference {
                component,
                reference_element,
                local_position,
            } => (
                "datum.pcb.move_component",
                json!({"component":component,"reference_element":reference_element,"reference_local_position":local_position}),
            ),
            NativeEditAction::Undo { expected_tip } => {
                ("datum.journal.undo", json!({"expected_tip":expected_tip}))
            }
            NativeEditAction::Redo { expected_tip } => {
                ("datum.journal.redo", json!({"expected_tip":expected_tip}))
            }
            NativeEditAction::Schematic | NativeEditAction::MoveDesign { .. } => intent
                .schematic
                .as_ref()
                .context("Schematic edit payload missing")?
                .verb_params(),
            NativeEditAction::Library => intent
                .library
                .as_ref()
                .context("Library edit payload missing")?
                .verb_params()?,
            NativeEditAction::BoardTransfer => (
                "datum.schematic.transfer_to_pcb",
                serde_json::to_value(
                    intent
                        .board_transfer
                        .as_ref()
                        .context("Transfer review missing")?,
                )?,
            ),
            NativeEditAction::CreateBoardClearance => (
                "datum.project.create_rule",
                json!({"rule":intent.clearance_rule.as_ref().context("Clearance rule missing")?.value()?}),
            ),
            NativeEditAction::BoardRoute => (
                "datum.pcb.draw_track",
                serde_json::to_value(
                    intent
                        .board_route
                        .as_ref()
                        .context("Route edit payload missing")?,
                )?,
            ),
            NativeEditAction::DeleteBoardTrack { track } => (
                eda_engine::api::native_write::board_routing::track_delete::VERB,
                json!({"track":track}),
            ),
            NativeEditAction::BoardOutline => (
                "datum.pcb.set_outline",
                serde_json::to_value(
                    intent
                        .board_outline
                        .as_ref()
                        .context("Outline payload missing")?,
                )?,
            ),
            NativeEditAction::BoardZone => intent
                .board_zone
                .as_ref()
                .context("Zone edit payload missing")?
                .verb_params()?,
            NativeEditAction::PrepareBoardSources { board } => (
                "datum.pcb.prepare_footprint_sources",
                json!({"board":board}),
            ),
            NativeEditAction::LibraryAcquire => (
                "datum.library.acquire",
                serde_json::to_value(
                    intent
                        .library_acquisition
                        .as_ref()
                        .context("Library acquisition payload missing")?,
                )?,
            ),
            NativeEditAction::MoveText {
                text,
                sheet,
                x_nm,
                y_nm,
                rotation_deg,
            } => (
                "datum.schematic.place_text",
                json!({"sheet":sheet,"text":text,"instance_path":intent.instance_path,"x_nm":x_nm,"y_nm":y_nm,"rotation_deg":rotation_deg}),
            ),
            NativeEditAction::MoveLabel { label, x_nm, y_nm } => (
                "datum.schematic.move_label",
                json!({"label":label,"instance_path":intent.instance_path,"x_nm":x_nm,"y_nm":y_nm}),
            ),
            NativeEditAction::MoveConnectivity {
                object,
                x_nm,
                y_nm,
                wire_edit,
            } => (
                "datum.schematic.move",
                json!({"object":object,"instance_path":intent.instance_path,"x_nm":x_nm,"y_nm":y_nm,"wire_edit":wire_edit}),
            ),
            NativeEditAction::MoveSymbols {
                x_nm,
                y_nm,
                rotation_deg,
                mirrored,
            } => {
                if let Some(request) = &intent.symbol_alignment {
                    anyhow::ensure!(
                        intent.symbol_group.is_none(),
                        "Alignment and rigid transform payloads cannot be combined"
                    );
                    (
                        "datum.schematic.align_symbols",
                        serde_json::to_value(request)?,
                    )
                } else {
                    let request = intent
                        .symbol_group
                        .as_ref()
                        .context("Complete Symbol transform payload missing")?;
                    anyhow::ensure!(
                        (
                            request.x_nm,
                            request.y_nm,
                            request.rotation_deg,
                            request.mirrored
                        ) == (x_nm, y_nm, rotation_deg, mirrored),
                        "Symbol transform payload differs from its preview"
                    );
                    (
                        "datum.schematic.move_symbol",
                        serde_json::to_value(request)?,
                    )
                }
            }
            NativeEditAction::MoveSymbol {
                symbol,
                x_nm,
                y_nm,
                rotation_deg,
                mirrored,
            } => (
                "datum.schematic.move_symbol",
                json!({"symbol":symbol,"instance_path":intent.instance_path,"x_nm":x_nm,"y_nm":y_nm,"rotation_deg":rotation_deg,"mirrored":mirrored}),
            ),
            NativeEditAction::Save | NativeEditAction::Proposal => unreachable!(),
        };
        let revision_reason = matches!(intent.action, NativeEditAction::Library)
            .then(|| {
                intent
                    .library
                    .as_ref()
                    .and_then(NativeLibraryEdit::revision_reason)
            })
            .flatten();
        if let Some(reason) = revision_reason {
            anyhow::ensure!(
                !reason.is_empty(),
                "Record the purpose of the library revision"
            );
        }
        let reason = revision_reason
            .map(str::to_owned)
            .unwrap_or_else(|| format!("GUI {verb}; request {}", intent.request_id));
        // Empty-native bootstrap allocates once from this captured gesture seed.
        // The canonical builder and final write envelope must keep that batch ID.
        let batch_id = intent.board_transfer.as_ref().map(|r| r.edit_seed).unwrap_or_else(|| match &intent.schematic {
            Some(crate::schematic_authoring::SchematicEditRequest::DesignEdit {
                edit: eda_engine::api::native_write::design_clipboard_edit::DesignEditIntent::PlaceBundle { edit_seed, .. }, ..
            }) => *edit_seed,
            _ => intent.request_id,
        });
        let result = self.call(
            "native.write",
            json!({"project_root":intent.project_root,
            "verb":verb,"params":params,"actor":"datum-gui","source":"manual","reason":reason,
            "expected_model_revision":intent.expected_revision,"expected_transaction_tip":intent.expected_tip,"batch_id":batch_id}),
            intent.request_id,
        );
        // An error/timeout never means a second attempt. Query the canonical
        // journal after guarded recovery, correlating this exact request.
        let description = self.describe_snapshot(&intent.project_root, true)?;
        let found = description
            .get("transactions")
            .and_then(Value::as_array)
            .is_some_and(|ts| {
                ts.iter().any(|t| {
                    t.get("reason").and_then(Value::as_str) == Some(reason.as_str())
                        && (revision_reason.is_none()
                            || t.get("batch_id") == Some(&json!(batch_id)))
                })
            });
        match result {
            Ok(_) if found => Ok(NativeEditReceipt {
                applied: true,
                reconciled: false,
                description,
                proposal: None,
                proposal_refusal: None,
            }),
            Err(_) if found => Ok(NativeEditReceipt {
                applied: true,
                reconciled: true,
                description,
                proposal: None,
                proposal_refusal: None,
            }),
            Err(error) => Err(error.context("edit not confirmed; no retry was sent")),
            Ok(_) => bail!("edit receipt could not be reconciled against the Project journal"),
        }
    }
}
impl Drop for NativeProjectClient {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

#[cfg(test)]
#[path = "native_edit_client_tests.rs"]
mod tests;

fn validate_read_model(
    root: &Path,
    expected: &Value,
    description: &Value,
    model: &eda_engine::substrate::DesignModel,
) -> Result<()> {
    for key in ["project_id", "model_revision", "transaction_tip"] {
        anyhow::ensure!(
            description.get(key).is_some() && description.get(key) == expected.get(key),
            "Project changed during snapshot read: {key}"
        );
    }
    anyhow::ensure!(
        description.get("project_id") == Some(&json!(model.project.project_id))
            && description.get("model_revision").and_then(Value::as_str)
                == Some(model.model_revision.0.as_str())
            && description.get("transaction_tip")
                == Some(&json!(eda_engine::revision::transaction_tip(
                    &model.journal
                )))
            && description.get("journal_len") == Some(&json!(model.journal.len())),
        "Engine snapshot identity/revision/history mismatch"
    );
    let manifest = model
        .source_shards
        .iter()
        .find(|s| s.kind == eda_engine::substrate::SourceShardKind::ProjectManifest)
        .context("Engine snapshot lacks Project manifest")?;
    anyhow::ensure!(
        manifest.path.canonicalize()? == root.join("project.json").canonicalize()?,
        "Engine snapshot belongs to another Project root"
    );
    Ok(())
}
