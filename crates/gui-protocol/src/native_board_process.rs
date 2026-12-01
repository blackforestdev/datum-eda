//! Guarded board process queries and accepted preview submission.
use super::*;
use crate::board_process_form::{ProcessReview, ProcessSettings};

#[derive(Clone, Debug)]
pub struct AdoptedReview {
    pub inspection: ProcessReview,
    pub preview: ProcessReview,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ProcessAction {
    Inspect,
    Preview {
        settings: ProcessSettings,
    },
    Adopt {
        settings: ProcessSettings,
        review_hash: String,
        request_id: Uuid,
    },
    Apply {
        settings: ProcessSettings,
        review_hash: String,
        request_id: Uuid,
    },
}
impl NativeProjectClient {
    pub fn board_process(
        &self,
        root: &Path,
        revision: &str,
        tip: Option<Uuid>,
        action: ProcessAction,
    ) -> Result<ProcessReview> {
        let id = match &action {
            ProcessAction::Apply { request_id, .. } | ProcessAction::Adopt { request_id, .. } => {
                *request_id
            }
            _ => Uuid::new_v4(),
        };
        let result = self.call(
            "native.board_process",
            json!({"project_root":root,
            "expected_model_revision":revision,"expected_transaction_tip":tip,"action":action}),
            id,
        )?;
        Ok(serde_json::from_value(result)?)
    }

    pub(super) fn apply_board_process(
        &self,
        intent: &NativeEditIntent,
    ) -> Result<NativeEditReceipt> {
        let (settings, review_hash) = intent
            .board_process
            .clone()
            .context("Preview the process change before applying")?;
        anyhow::ensure!(!review_hash.is_empty(), "Qualified process preview missing");
        let request_id = intent.request_id;
        let adopting = matches!(
            intent.action,
            NativeEditAction::BoardProcess { adopt: true }
        );
        let action = if adopting {
            ProcessAction::Adopt {
                settings,
                review_hash,
                request_id,
            }
        } else {
            ProcessAction::Apply {
                settings,
                review_hash,
                request_id,
            }
        };
        let result = self.board_process(
            &intent.project_root,
            &intent.expected_revision,
            intent.expected_tip,
            action,
        )?;
        let description = self.describe_snapshot(&intent.project_root, true)?;
        anyhow::ensure!(
            result.project_id == intent.project_id
                && result.transaction_tip.is_some()
                && result.transaction_tip != intent.expected_tip
                && description["project_id"] == json!(result.project_id)
                && description["transaction_tip"] == json!(result.transaction_tip)
                && description["model_revision"] == json!(result.model_revision),
            "Process applied but the project changed during confirmation; refresh the board"
        );
        let board_process = if adopting {
            let inspection = self.board_process(
                &intent.project_root,
                &result.model_revision,
                result.transaction_tip,
                ProcessAction::Inspect,
            )?;
            Some(AdoptedReview {
                inspection,
                preview: result,
            })
        } else {
            None
        };
        Ok(NativeEditReceipt {
            board_process,
            applied: true,
            reconciled: false,
            description,
            proposal: None,
            proposal_refusal: None,
        })
    }
}
