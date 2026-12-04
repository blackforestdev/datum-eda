//! Common operation description for detached and attached native editors.
use super::*;
use eda_engine::api::native_write::{
    WriteProvenance,
    registry::{NativeWriteContext, find_native_write_verb},
};
use eda_engine::substrate::{CommitSource, DesignModel, OperationBatch};

pub(super) struct WriteRequest {
    pub(super) verb: &'static str,
    pub(super) params: Value,
    pub(super) reason: String,
    pub(super) batch_id: Uuid,
}

impl NativeEditIntent {
    pub(super) fn library_revision_reason(&self) -> Option<&str> {
        if matches!(self.action, NativeEditAction::Library) {
            self.library
                .as_ref()
                .and_then(NativeLibraryEdit::revision_reason)
        } else {
            None
        }
    }

    pub fn validate_working_basis(&self, model: &DesignModel) -> Result<()> {
        anyhow::ensure!(
            model.project.project_id == self.project_id
                && model.model_revision.0 == self.expected_revision
                && eda_engine::revision::transaction_tip(&model.journal) == self.expected_tip,
            "Project changed since the edit began"
        );
        Ok(())
    }

    pub fn prepare_working_batch(&self, model: &DesignModel) -> Result<OperationBatch> {
        self.validate_working_basis(model)?;
        self.validate_outline_payload()?;
        self.validate_zone_payload()?;
        self.validate_board_rule_payload()?;
        self.validate_route_payload()?;
        let request = self.write_request()?;
        let builder = find_native_write_verb(request.verb)
            .context("Action unavailable in this working Project")?;
        let context = NativeWriteContext {
            model,
            project_root: &self.project_root,
        };
        let provenance = WriteProvenance::new("datum-gui", CommitSource::Manual, request.reason);
        let mut prepared = (builder.build)(&context, provenance, request.params)?;
        if request.verb == "datum.schematic.transfer_to_pcb" {
            anyhow::ensure!(
                request.batch_id == prepared.batch.batch_id,
                "PCB transfer request identity changed"
            );
        }
        prepared.batch.batch_id = request.batch_id;
        Ok(prepared.batch)
    }

    pub(super) fn write_request(&self) -> Result<WriteRequest> {
        let intent = self;
        let (verb, params) = match intent.action {
            NativeEditAction::Move {
                component,
                x_nm,
                y_nm,
                quarter_turns,
            } => {
                let mut params = json!({"component":component,"x_nm":x_nm,"y_nm":y_nm});
                if quarter_turns != 0 {
                    params["clockwise_quarter_turns"] = json!(quarter_turns);
                }
                ("datum.pcb.move_component", params)
            }
            NativeEditAction::RotateBoardReference {
                component,
                reference_element,
            } => (
                "datum.pcb.move_component",
                json!({"component":component,"reference_element":reference_element,"reference_transform":"rotate_clockwise"}),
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
            NativeEditAction::Save
            | NativeEditAction::Proposal
            | NativeEditAction::BoardProcess { .. } => {
                bail!("This action has a separate Project handler")
            }
        };
        let revision_reason = intent.library_revision_reason();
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
        Ok(WriteRequest {
            verb,
            params,
            reason,
            batch_id,
        })
    }
}
