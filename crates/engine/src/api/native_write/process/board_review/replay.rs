//! Receipt reconciliation authenticates the original qualified action and full operation content.
use super::*;
use crate::substrate::{
    TransactionKind, TransactionRecord, process_operations::placed::before_openings,
};

pub(super) fn verify(
    model: &DesignModel,
    request: &Request,
    tx: &TransactionRecord,
    settings: &Settings,
    hash: &str,
) -> Result<(), EngineError> {
    let invalid = || refusal("committed request differs from the reviewed process action");
    if tx.transaction_kind != TransactionKind::Normal
        || tx.before_model_revision.0 != request.expected_model_revision
    {
        return Err(invalid());
    }
    let prior = &model.journal[..model.journal.len().checked_sub(1).ok_or_else(invalid)?];
    let start = match request.expected_transaction_tip {
        Some(tip) => {
            prior
                .iter()
                .position(|entry| entry.transaction_id == tip)
                .ok_or_else(invalid)?
                + 1
        }
        None => 0,
    };
    let after = model.materialized_source_shard_value(SourceShardKind::BoardRoot)?;
    match (&request.action, tx.operations.as_slice()) {
        (
            Action::Adopt { .. },
            [
                Operation::Process {
                    operation:
                        ProcessOperation::AdoptCapability {
                            board_id,
                            preimage,
                            capability,
                        },
                },
            ],
        ) => {
            let before: Value = serde_json::from_str(preimage)?;
            let mut predicted = before.clone();
            predicted["process_source_capability"] = serde_json::to_value(capability)?;
            if start != prior.len() || capability != &settings.capability || predicted != after {
                return Err(invalid());
            }
            let plan = plan_from_board(
                model,
                Some(settings),
                request.expected_transaction_tip,
                before,
                &request.expected_model_revision,
            )?;
            if plan.board_id != *board_id || plan.result["review_hash"] != hash {
                return Err(invalid());
            }
        }
        (
            Action::Apply { request_id, .. },
            [
                Operation::Process {
                    operation: ProcessOperation::SetPlacedOpenings { board_id, changes },
                },
                Operation::SetProposalMetadata { proposal_id, .. },
            ],
        ) => {
            let proposal = model.proposals.get(request_id).ok_or_else(invalid)?;
            if proposal_id!=request_id || proposal.applied_transaction_id!=Some(tx.transaction_id) || proposal.status!=ProposalStatus::Applied || prior[start..].is_empty()
                || !prior[start..].iter().all(|entry|entry.operations.iter().all(|op|matches!(op,Operation::CreateProposalMetadata{proposal_id,..}|Operation::SetProposalMetadata{proposal_id,..} if proposal_id==request_id))) {return Err(invalid());}
            let before = before_openings(after, changes)?;
            let plan = plan_from_board(
                model,
                Some(settings),
                request.expected_transaction_tip,
                before,
                &request.expected_model_revision,
            )?;
            if plan.board_id != *board_id
                || plan.changes != *changes
                || plan.result["review_hash"] != hash
            {
                return Err(invalid());
            }
        }
        _ => return Err(invalid()),
    }
    Ok(())
}
