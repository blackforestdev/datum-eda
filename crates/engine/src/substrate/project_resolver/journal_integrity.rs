//! Keep accepted projection commitments bound to the journal that was verified.
use super::*;
use crate::substrate::TransactionRecord;
use std::collections::BTreeSet;

pub(super) struct Inspected {
    pub state: RevisionStoreState,
    pub records: Vec<TransactionRecord>,
    pub diagnostics: Vec<ResolveDiagnostic>,
    pub authenticated_projections: BTreeSet<Uuid>,
}
pub(super) fn inspect(root: &Path, project_id: Uuid, lease: &ProjectWriteLease) -> Inspected {
    let (records, journal_diagnostics) = read_transaction_journal(root);
    let (integrity, coverage) = if journal_diagnostics.is_empty() {
        RevisionAuthorityStore::new(root).inspect_with_journal_coverage(project_id, &records, lease)
    } else {
        Err(EngineError::Operation(format!(
            "existing journal parse error or invalid journal; recovery refused: {}",
            journal_diagnostics
                .iter()
                .map(|d| d.message.as_str())
                .collect::<Vec<_>>()
                .join("; ")
        )))
    }
    .unwrap_or_else(|error| {
        (
            RevisionStoreState::ReadOnlyDiagnostic {
                last_complete: None,
                diagnostics: vec![crate::revision::IntegrityDiagnostic {
                    code: "revision_integrity_unavailable".into(),
                    message: error.to_string(),
                    path: Some(root.join(".datum/revision/v1")),
                }],
            },
            None,
        )
    });

    let (records, diagnostics, coverage) = match integrity {
        RevisionStoreState::Empty | RevisionStoreState::Complete { .. } => {
            (records, journal_diagnostics, coverage)
        }
        _ => {
            let (fresh, diagnostics) = read_transaction_journal(root);
            let coverage = coverage.filter(|_| records == fresh);
            (fresh, diagnostics, coverage)
        }
    };
    let authenticated_projections = coverage
        .into_iter()
        .flat_map(|start| records.iter().skip(start))
        .filter(|tx| {
            tx.operations
                .iter()
                .any(crate::substrate::component_pad_source::records_courtyard_projection)
        })
        .map(|tx| tx.transaction_id)
        .collect();
    Inspected {
        state: integrity,
        records,
        diagnostics,
        authenticated_projections,
    }
}

pub(super) fn check_projection_replay(
    records: &[TransactionRecord],
    replay: &[TransactionRecord],
) -> Result<(), EngineError> {
    if records.len() != replay.len() {
        let retained: BTreeSet<_> = replay.iter().map(|t| t.transaction_id).collect();
        if records.iter().any(|t| {
            !retained.contains(&t.transaction_id)
                && t.operations
                    .iter()
                    .any(crate::substrate::component_pad_source::records_courtyard_projection)
        }) {
            return Err(EngineError::Validation(
                "Recorded courtyard projection is absent from the replayed placement history"
                    .into(),
            ));
        }
    }
    Ok(())
}
