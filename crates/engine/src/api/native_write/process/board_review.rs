//! Inspect, preview, separately adopt, and apply a reviewed project-local opening rule.
use super::{build_adopt_process_capability, refusal};
use crate::{
    api::native_write::{BatchComposer, WriteProvenance, commit_prepared},
    board::{PlacedPackage, Stackup, StackupLayerType},
    error::EngineError,
    pool::{
        PadstackMaskPolicy, PadstackPastePolicy,
        process::{ConcreteProcessBasis, ProcessSourceCapability},
    },
    substrate::{
        CommitSource, DesignModel, Operation, ProposalCreateRequest, ProposalSource,
        ProposalStatus, SourceShardKind, apply_accepted_proposal,
        component_pad_source::{
            ComponentPadSource,
            process::{FrozenProcessSnapshot, reviewed::capture_review},
        },
        create_draft_proposal_from_batch,
        library_asset_resolver::placement_text::References,
        process_operations::{ProcessOperation, capability_from_board, placed::PadProcessChange},
        review_proposal_status,
    },
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::PathBuf;
use uuid::Uuid;
mod display;
mod replay;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub mask_expansion_nm: i64,
    pub paste_reduction_nm: i64,
    pub basis: String,
    pub capability: ProcessSourceCapability,
}
impl Settings {
    fn declared(&self) -> Result<ConcreteProcessBasis, EngineError> {
        if self.mask_expansion_nm < 0 || self.paste_reduction_nm < 0 || self.basis.trim().is_empty()
        {
            return Err(refusal(
                "enter a declared basis and nonnegative per-edge amounts",
            ));
        }
        Ok(ConcreteProcessBasis {
            mask: PadstackMaskPolicy::ExpansionNm(self.mask_expansion_nm),
            paste: PadstackPastePolicy::ExpansionNm(-self.paste_reduction_nm),
            paste_ratio_ppm: 0,
            declared_basis: self.basis.clone(),
            provenance: json!({"source":"project_placement_review","basis":self.basis,"mask_expansion_nm_per_edge":self.mask_expansion_nm,"paste_reduction_nm_per_edge":self.paste_reduction_nm}),
        })
    }
}
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Inspect,
    Preview {
        settings: Settings,
    },
    Adopt {
        settings: Settings,
        review_hash: String,
        request_id: Uuid,
    },
    Apply {
        settings: Settings,
        review_hash: String,
        request_id: Uuid,
    },
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub project_root: PathBuf,
    expected_model_revision: String,
    expected_transaction_tip: Option<Uuid>,
    action: Action,
}
struct Plan {
    result: Value,
    board_id: Uuid,
    changes: Vec<PadProcessChange>,
}

/// Inspect or preview mask and paste openings on the supplied generation.
pub fn review(model: &DesignModel, settings: Option<&Settings>) -> Result<Value, EngineError> {
    Ok(make_plan(model, settings)?.result)
}

fn make_plan(model: &DesignModel, settings: Option<&Settings>) -> Result<Plan, EngineError> {
    plan_at_tip(
        model,
        settings,
        crate::revision::transaction_tip(&model.journal),
    )
}
fn plan_at_tip(
    model: &DesignModel,
    settings: Option<&Settings>,
    tip: Option<Uuid>,
) -> Result<Plan, EngineError> {
    let board = model.materialized_source_shard_value(SourceShardKind::BoardRoot)?;
    plan_from_board(model, settings, tip, board, &model.model_revision.0)
}
fn plan_from_board(
    model: &DesignModel,
    settings: Option<&Settings>,
    tip: Option<Uuid>,
    board: Value,
    revision: &str,
) -> Result<Plan, EngineError> {
    let stackup: Stackup = serde_json::from_value(board["stackup"].clone())?;
    let capability = capability_from_board(&board)?;
    let basis = settings.map(Settings::declared).transpose()?;
    if let Some(settings) = settings {
        settings.capability.validate(&stackup)?;
        if capability
            .as_ref()
            .is_some_and(|current| current != &settings.capability)
        {
            return Err(refusal("review must use adopted layer associations"));
        }
    }
    let layers=stackup.layers.iter().filter_map(|l|Some(json!({"id":l.id,"name":l.name,"kind":match l.layer_type{StackupLayerType::Copper=>"copper",StackupLayerType::SolderMask=>"mask",StackupLayerType::Paste=>"paste",_=>return None}}))).collect::<Vec<_>>();
    let mut rows = Vec::new();
    let mut changes = Vec::new();
    let mut refs = if settings.is_some() {
        Some(References::new(model)?)
    } else {
        None
    };
    let mut display = if settings.is_none() {
        crate::substrate::component_pad_source::process::board_display::BoardDisplayOpenings::new(
            model, &board,
        )
    } else {
        None
    };
    if let Some(packages) = board["component_pads"].as_object() {
        for (key, raws) in packages {
            let pose: Option<PlacedPackage> = board["packages"]
                .get(key)
                .cloned()
                .map(serde_json::from_value)
                .transpose()?;
            for raw in raws
                .as_array()
                .ok_or_else(|| refusal("invalid component pads"))?
            {
                let Some(pose) = &pose else {
                    let id: Uuid = serde_json::from_value(raw["uuid"].clone())?;
                    rows.push(json!({"pad_id":id,"reference":key,"pad_name":raw["name"].as_str().unwrap_or(""),"reason":"Legacy pad group has no authenticated placement or footprint binding","mask":"Unresolved","paste":"Unresolved","mask_layers":[],"paste_layers":[]}));
                    continue;
                };
                let pad: ComponentPadSource = serde_json::from_value(raw.clone())?;
                let saved = pad
                    .source_binding
                    .as_ref()
                    .and_then(|b| b.process_snapshot.as_ref());
                let mut row = json!({"pad_id":pad.uuid,"reference":pose.reference,"pad_name":pad.name,"reason":null,"mask":"Unresolved","paste":"Unresolved","mask_layers":[],"paste_layers":[]});
                let mut resolve = || -> Result<Option<FrozenProcessSnapshot>, EngineError> {
                    if let (Some(rule), Some(basis), Some(refs)) =
                        (settings, basis.as_ref(), refs.as_mut())
                    {
                        let proposed = capture_review(
                            model,
                            &board,
                            &pad,
                            pose,
                            &rule.capability,
                            basis,
                            refs,
                        )?;
                        proposed.project(&pad, pose)?;
                        if saved != Some(&proposed) {
                            changes.push(PadProcessChange::new(
                                pose,
                                &pad,
                                basis,
                                proposed.clone(),
                            )?);
                        }
                        Ok(Some(proposed))
                    } else {
                        Ok(saved.cloned())
                    }
                };
                match resolve().and_then(|s| match s {
                    Some(snapshot) => snapshot.project(&pad, pose).map(Some),
                    None => display.as_mut().map(|d| d.geometry(&pad, pose)).transpose(),
                }) {
                    Ok(Some(g)) => {
                        row["mask"] = json!(display::opening(
                            &g.effective.mask,
                            &g.membership.mask_layers
                        ));
                        row["paste"] = json!(display::opening(
                            &g.effective.paste,
                            &g.membership.paste_layers
                        ));
                        row["mask_layers"] = json!(g.membership.mask_layers);
                        row["paste_layers"] = json!(g.membership.paste_layers);
                        if let Some(basis) = g.effective.resolved_basis.as_ref() {
                            for key in ["mask", "paste"] {
                                row[key] = json!(format!(
                                    "{} · {}",
                                    row[key].as_str().unwrap_or_default(),
                                    basis.declared_basis
                                ));
                            }
                        }
                    }
                    Ok(None) => {
                        let explanation =
                            crate::substrate::component_pad_source::process::inspection::inspect(
                                model, &board, &pad, pose,
                            )
                            .map(|report| {
                                report["proposed_current_error"]
                                    .as_str()
                                    .unwrap_or(
                                        "No process snapshot is recorded for this placed pad",
                                    )
                                    .to_owned()
                            })
                            .unwrap_or_else(|error| error.to_string());
                        row["reason"] = json!(explanation);
                    }
                    Err(error) => row["reason"] = json!(error.to_string()),
                }
                rows.push(row);
            }
        }
    }
    let hash = if settings.is_some()
        && !changes.is_empty()
        && rows.iter().all(|row| row["reason"].is_null())
    {
        Some(crate::substrate::sha256_hex(&serde_json::to_vec(&(
            model.project.project_id,
            revision,
            tip,
            settings,
            &changes,
            &rows,
        ))?))
    } else {
        None
    };
    Ok(Plan {
        board_id: serde_json::from_value(board["uuid"].clone())?,
        changes,
        result: json!({"project_id":model.project.project_id,"model_revision":model.model_revision.0,"transaction_tip":tip,"capability":capability,"layers":layers,"needs_adoption":capability.is_none(),"pads":rows,"review_hash":hash}),
    })
}
pub fn execute(model: &mut DesignModel, req: &Request) -> Result<Value, EngineError> {
    use Action::*;
    let current_tip = crate::revision::transaction_tip(&model.journal);
    let action = &req.action;
    let mutation = match action {
        Adopt {
            settings,
            review_hash,
            request_id,
        }
        | Apply {
            settings,
            review_hash,
            request_id,
        } => Some((settings, review_hash, *request_id)),
        _ => None,
    };
    // Receipt binds idempotency to this exact operation, inputs, reviewed revision and history tip.
    let reason = mutation
        .map(|(s, h, id)| -> Result<_, EngineError> {
            Ok(format!(
                "Board process {}: {} ({id})",
                if matches!(action, Adopt { .. }) {
                    "adopt"
                } else {
                    "apply"
                },
                crate::substrate::sha256_hex(&serde_json::to_vec(&(
                    s,
                    h,
                    &req.expected_model_revision,
                    req.expected_transaction_tip
                ))?)
            ))
        })
        .transpose()?;
    if let Some((settings, _, id)) = mutation
        && let Some(tx) = model.journal.iter().find(|tx| tx.batch_id == id)
    {
        if Some(&tx.provenance.reason) != reason.as_ref() || Some(tx.transaction_id) != current_tip
        {
            return Err(refusal("request already used or superseded by later edits"));
        }
        replay::verify(model, req, tx, settings, mutation.unwrap().1)?;
        return Ok(make_plan(model, matches!(action, Adopt { .. }).then_some(settings))?.result);
    }
    let existing = mutation.and_then(|(_, _, id)| model.proposals.get(&id));
    if model.model_revision.0 != req.expected_model_revision {
        return Err(refusal("stale project revision"));
    }
    let resuming = if let (Apply { request_id, .. }, Some(proposal)) = (action, existing) {
        let start = match req.expected_transaction_tip {
            Some(tip) => {
                model
                    .journal
                    .iter()
                    .position(|entry| entry.transaction_id == tip)
                    .ok_or_else(|| refusal("missing reviewed history ancestor"))?
                    + 1
            }
            None => 0,
        };
        if reason.as_ref() != Some(&proposal.rationale)
            || model.journal[start..].is_empty()
            || !model.journal[start..].iter().all(|entry| {
                entry.operations.iter().all(|op| match op {
                    Operation::GuardObjectRevision { .. } => true,
                    Operation::CreateProposalMetadata { proposal_id, .. }
                    | Operation::SetProposalMetadata { proposal_id, .. } => {
                        proposal_id == request_id
                    }
                    _ => false,
                })
            })
        {
            return Err(refusal(
                "existing request does not match reviewed process history",
            ));
        }
        true
    } else {
        false
    };
    if !resuming && current_tip != req.expected_transaction_tip {
        return Err(refusal("stale project history tip"));
    }
    let settings = match action {
        Inspect => None,
        Preview { settings } | Adopt { settings, .. } | Apply { settings, .. } => Some(settings),
    };
    let plan = plan_at_tip(model, settings, req.expected_transaction_tip)?;
    let Some((settings, hash, id)) = mutation else {
        return Ok(plan.result);
    };
    if plan.result["review_hash"].as_str() != Some(hash) || hash.is_empty() {
        return Err(refusal("stale or empty reviewed process change"));
    }
    let reason = reason.unwrap();
    let provenance = WriteProvenance::new("datum-gui", CommitSource::Manual, &reason);
    if matches!(action, Adopt { .. }) {
        let mut prepared = build_adopt_process_capability(
            model,
            &req.project_root,
            provenance,
            settings.capability.clone(),
        )?;
        prepared.batch.batch_id = id;
        commit_prepared(model, &req.project_root, prepared)?;
        return Ok(make_plan(model, Some(settings))?.result);
    }
    if plan.result["needs_adoption"] == true {
        return Err(refusal("adopt process capability before applying openings"));
    }
    let mut batch = BatchComposer::compose(model, provenance)
        .push_op(Operation::Process {
            operation: ProcessOperation::SetPlacedOpenings {
                board_id: plan.board_id,
                changes: plan.changes,
            },
        })
        .finish()?
        .batch;
    batch.batch_id = id;
    if resuming {
        let proposal = &model.proposals[&id];
        if proposal.batch != batch
            || proposal.source != ProposalSource::Manual
            || proposal.prepared_against != model.model_revision
        {
            return Err(refusal(
                "stored draft differs from recomputed reviewed opening changes",
            ));
        }
    } else {
        create_draft_proposal_from_batch(
            model,
            &req.project_root,
            ProposalCreateRequest {
                proposal_id: Some(id),
                batch,
                rationale: reason,
                source: ProposalSource::Manual,
                checks_run: Vec::new(),
                finding_fingerprints: Vec::new(),
            },
        )?;
    }
    apply_proposal(model, &req.project_root, id)?;
    Ok(make_plan(model, None)?.result)
}
fn apply_proposal(
    model: &mut DesignModel,
    root: &std::path::Path,
    id: Uuid,
) -> Result<(), EngineError> {
    if model.proposals[&id].status == ProposalStatus::Draft {
        review_proposal_status(model, root, id, ProposalStatus::Accepted)?;
    }
    apply_accepted_proposal(model, root, id)?;
    Ok(())
}

#[cfg(test)]
mod tests;
