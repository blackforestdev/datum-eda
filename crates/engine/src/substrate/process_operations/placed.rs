//! Per-pad snapshot replacement, guarded by the whole immutable placement binding.
use super::*;
use crate::board::PlacedPackage;
use crate::pool::process::ConcreteProcessBasis;
use crate::substrate::component_pad_source::{
    ComponentPadSource,
    process::{FrozenProcessSnapshot, reviewed::capture_review},
};
use crate::substrate::library_asset_resolver::placement_text::References;
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PadProcessChange {
    pub package_id: Uuid,
    pub pad_id: Uuid,
    source_hash: String,
    basis: ConcreteProcessBasis,
    previous: Option<FrozenProcessSnapshot>,
    next: Option<FrozenProcessSnapshot>,
}
fn hash(pad: &ComponentPadSource) -> Result<String, EngineError> {
    let mut base = pad.clone();
    base.source_binding
        .as_mut()
        .ok_or_else(|| refusal("missing placement binding"))?
        .process_snapshot = None;
    Ok(crate::substrate::sha256_hex(&serde_json::to_vec(&base)?))
}
impl PadProcessChange {
    pub(crate) fn new(
        package: &PlacedPackage,
        pad: &ComponentPadSource,
        basis: &ConcreteProcessBasis,
        snapshot: FrozenProcessSnapshot,
    ) -> Result<Self, EngineError> {
        let binding = pad
            .source_binding
            .as_ref()
            .ok_or_else(|| refusal("missing placement source"))?;
        if binding.package_id != package.uuid || package.locked {
            return Err(refusal("locked or mismatched placement"));
        }
        Ok(Self {
            package_id: package.uuid,
            pad_id: pad.uuid,
            source_hash: hash(pad)?,
            basis: basis.clone(),
            previous: binding.process_snapshot.clone(),
            next: Some(snapshot),
        })
    }
    pub(super) fn inverse(&self) -> Self {
        let mut inverse = self.clone();
        std::mem::swap(&mut inverse.previous, &mut inverse.next);
        inverse
    }
    pub(crate) fn records(&self, package: Uuid, pad: &ComponentPadSource) -> bool {
        self.package_id == package
            && self.pad_id == pad.uuid
            && pad.source_binding.as_ref().is_some_and(|binding| {
                binding.package_id == package && binding.process_snapshot == self.next
            })
            && hash(pad).is_ok_and(|hash| hash == self.source_hash)
    }
}
pub(super) fn apply(board: &mut Value, changes: &[PadProcessChange]) -> Result<(), EngineError> {
    let mut seen = BTreeSet::new();
    for change in changes {
        if !seen.insert(change.pad_id) {
            return Err(refusal("duplicate placed pad process change"));
        }
        let rows = board["component_pads"][change.package_id.to_string()]
            .as_array_mut()
            .ok_or_else(|| refusal("missing package pads"))?;
        let mut matches = rows
            .iter_mut()
            .filter(|r| r["uuid"] == change.pad_id.to_string());
        let row = matches
            .next()
            .ok_or_else(|| refusal("missing placed pad"))?;
        if matches.next().is_some() {
            return Err(refusal("ambiguous placed pad"));
        }
        let pad: ComponentPadSource = serde_json::from_value(row.clone())?;
        if !change.inverse().records(change.package_id, &pad) {
            return Err(refusal("stale placed pad process preimage"));
        }
        let binding = row["source_binding"]
            .as_object_mut()
            .ok_or_else(|| refusal("missing placement source"))?;
        if let Some(next) = &change.next {
            next.validate(&pad)?;
            binding.insert("process_snapshot".into(), serde_json::to_value(next)?);
        } else {
            binding.remove("process_snapshot");
        }
    }
    Ok(())
}
pub(crate) fn before_openings(
    mut board: Value,
    changes: &[PadProcessChange],
) -> Result<Value, EngineError> {
    apply(
        &mut board,
        &changes
            .iter()
            .map(PadProcessChange::inverse)
            .collect::<Vec<_>>(),
    )?;
    Ok(board)
}
pub(crate) fn validate_batch(
    model: &DesignModel,
    batch: &OperationBatch,
) -> Result<(), EngineError> {
    for op in &batch.operations {
        let Operation::Process {
            operation: ProcessOperation::SetPlacedOpenings { board_id, changes },
        } = op
        else {
            continue;
        };
        let mut count = 0;
        for item in &batch.operations {
            match item {
                Operation::Process {
                    operation: ProcessOperation::SetPlacedOpenings { .. },
                } => count += 1,
                Operation::GuardObjectRevision { .. } => {}
                Operation::SetProposalMetadata { proposal_id, .. }
                    if *proposal_id == batch.batch_id => {}
                _ => {
                    return Err(refusal(
                        "placed opening changes require a separate process proposal",
                    ));
                }
            }
        }
        if count != 1 {
            return Err(refusal(
                "placed openings require exactly one complete process change",
            ));
        }
        let board = model.materialized_source_shard_value(SourceShardKind::BoardRoot)?;
        require_identity(&board, *board_id)?;
        let capability = capability_from_board(&board)?
            .ok_or_else(|| refusal("adopt process capability first"))?;
        let mut sources = References::new(model)?;
        if changes.is_empty() {
            return Err(refusal("empty placed process change"));
        }
        for change in changes {
            let key = change.package_id.to_string();
            let pose: PlacedPackage = serde_json::from_value(board["packages"][&key].clone())?;
            let raw = board["component_pads"][&key]
                .as_array()
                .and_then(|rows| {
                    rows.iter()
                        .find(|row| row["uuid"] == change.pad_id.to_string())
                })
                .ok_or_else(|| refusal("placed process target unavailable"))?;
            let pad: ComponentPadSource = serde_json::from_value(raw.clone())?;
            let next = capture_review(
                model,
                &board,
                &pad,
                &pose,
                &capability,
                &change.basis,
                &mut sources,
            )?;
            if change != &PadProcessChange::new(&pose, &pad, &change.basis, next)? {
                return Err(refusal("placed process proposal differs from exact source"));
            }
        }
    }
    Ok(())
}
