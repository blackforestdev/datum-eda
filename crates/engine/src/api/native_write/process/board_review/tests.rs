use super::*;
use crate::pool::process::ProcessFace;
use crate::substrate::{ProjectResolver, TransactionKind};

fn settings() -> Settings {
    Settings {
        mask_expansion_nm: 50000,
        paste_reduction_nm: 25000,
        basis: "QA review of front openings".into(),
        capability: ProcessSourceCapability {
            version: 1,
            front: ProcessFace {
                copper_layer: 1,
                mask_layer: Some(2),
                paste_layer: Some(4),
            },
            back: ProcessFace {
                copper_layer: 1,
                mask_layer: None,
                paste_layer: None,
            },
        },
    }
}
#[test]
fn placed_process_rule_requires_declared_nonnegative_per_edge_inputs() {
    let mut settings = settings();
    let raw = settings.declared().unwrap();
    assert_eq!(raw.paste, PadstackPastePolicy::ExpansionNm(-25000));
    assert_eq!(raw.mask, PadstackMaskPolicy::ExpansionNm(50000));
    settings.basis.clear();
    assert!(settings.declared().is_err());
    settings.basis = "Zero margins are explicitly authored".into();
    settings.mask_expansion_nm = 0;
    settings.paste_reduction_nm = 0;
    assert!(settings.declared().is_ok());
    settings.paste_reduction_nm = i64::MIN;
    assert!(settings.declared().is_err());
}

#[test]
#[ignore = "requires a disposable copy of the historical amplifier for a journaled proposal control"]
fn reviewed_openings_refuse_forged_draft_direct_apply_and_stale_hash() {
    crate::api::native_write::library_assets::initialize_library_service_from_environment()
        .unwrap();
    let root = PathBuf::from(std::env::var_os("DATUM_PRIVATE_PROCESS_WRITE_AMPLIFIER").unwrap());
    // This explicitly supplied private fixture is changed by the adoption and draft controls.
    assert!(root.join(".datum-disposable-process-test").is_file());
    let mut model = ProjectResolver::new(&root).resolve().unwrap();
    let rule = settings();
    let before = make_plan(&model, Some(&rule)).unwrap();
    assert_eq!(before.changes.len(), 19, "{}", before.result["pads"]);
    // Old absolute-coordinate pad groups can coexist with registered footprint pads.
    let mut mixed_board = model
        .materialized_source_shard_value(SourceShardKind::BoardRoot)
        .unwrap();
    let legacy_id = Uuid::new_v4();
    mixed_board["component_pads"][Uuid::new_v4().to_string()] =
        json!([{"uuid":legacy_id,"name":"legacy"}]);
    let mixed = plan_from_board(
        &model,
        Some(&rule),
        crate::revision::transaction_tip(&model.journal),
        mixed_board,
        &model.model_revision.0,
    )
    .unwrap();
    let rows = mixed.result["pads"].as_array().unwrap();
    assert_eq!(rows.len(), 20);
    assert!(
        rows.iter()
            .find(|r| r["pad_id"] == legacy_id.to_string())
            .unwrap()["reason"]
            .as_str()
            .unwrap()
            .contains("no authenticated placement")
    );
    assert!(mixed.result["review_hash"].is_null());
    let request = |model: &DesignModel, action| Request {
        project_root: root.clone(),
        expected_model_revision: model.model_revision.0.clone(),
        expected_transaction_tip: crate::revision::transaction_tip(&model.journal),
        action,
    };
    let adopt = request(
        &model,
        Action::Adopt {
            settings: rule.clone(),
            request_id: Uuid::new_v4(),
            review_hash: before.result["review_hash"].as_str().unwrap().into(),
        },
    );
    let adopted = execute(&mut model, &adopt).unwrap();
    let stable = model.journal.len();
    let stale = request(
        &model,
        Action::Apply {
            settings: rule.clone(),
            request_id: Uuid::new_v4(),
            review_hash: before.result["review_hash"].as_str().unwrap().into(),
        },
    );
    assert!(
        execute(&mut model, &stale)
            .unwrap_err()
            .to_string()
            .contains("stale or empty")
    );
    assert_eq!(model.journal.len(), stable);
    let id = Uuid::new_v4();
    let hash = adopted["review_hash"].as_str().unwrap();
    let original = request(
        &model,
        Action::Apply {
            settings: rule.clone(),
            request_id: id,
            review_hash: hash.into(),
        },
    );
    let mut other = rule.clone();
    other.mask_expansion_nm += 10000;
    let other_plan = make_plan(&model, Some(&other)).unwrap();
    let reason = format!(
        "Board process apply: {} ({id})",
        crate::substrate::sha256_hex(
            &serde_json::to_vec(&(
                &rule,
                hash,
                &original.expected_model_revision,
                original.expected_transaction_tip
            ))
            .unwrap()
        )
    );
    let mut direct = BatchComposer::compose(
        &model,
        WriteProvenance::new("datum-gui", CommitSource::Manual, &reason),
    )
    .push_op(Operation::Process {
        operation: ProcessOperation::SetPlacedOpenings {
            board_id: other_plan.board_id,
            changes: other_plan.changes,
        },
    })
    .finish()
    .unwrap();
    direct.batch.batch_id = id;
    let mut mixed = direct.batch.clone();
    mixed.operations.push(Operation::SetBoardPackageValue {
        package_id: Uuid::new_v4(),
        value: "unreviewed package edit".into(),
    });
    assert!(
        crate::substrate::process_operations::placed::validate_batch(&model, &mixed)
            .unwrap_err()
            .to_string()
            .contains("separate process proposal")
    );
    let err = commit_prepared(&mut model, &root, direct.clone()).unwrap_err();
    assert!(
        err.to_string().contains("reviewed accepted proposal"),
        "{err}"
    );
    assert_eq!(model.journal.len(), stable);
    let mut wrong = serde_json::to_value(&direct.batch).unwrap();
    let op = wrong["operations"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|op| op.get("operation").is_some())
        .unwrap();
    op["operation"]["changes"][0]["source_hash"] = json!("forged source");
    let wrong = serde_json::from_value(wrong).unwrap();
    let err =
        crate::substrate::process_operations::placed::validate_batch(&model, &wrong).unwrap_err();
    assert!(
        err.to_string().contains("differs from exact source"),
        "{err}"
    );
    create_draft_proposal_from_batch(
        &mut model,
        &root,
        ProposalCreateRequest {
            proposal_id: Some(id),
            batch: direct.batch,
            rationale: reason,
            source: ProposalSource::Manual,
            checks_run: vec![],
            finding_fingerprints: vec![],
        },
    )
    .unwrap();
    assert!(
        execute(&mut model, &original)
            .unwrap_err()
            .to_string()
            .contains("stored draft differs")
    );
    assert_eq!(model.proposals[&id].status, ProposalStatus::Draft);
    let reopened = ProjectResolver::new(&root).resolve().unwrap();
    assert_eq!(reopened.journal.len(), stable + 1);
    assert_eq!(
        reopened.journal.last().unwrap().transaction_kind,
        TransactionKind::Normal
    );
    let board = reopened
        .materialized_source_shard_value(SourceShardKind::BoardRoot)
        .unwrap();
    assert!(
        board["component_pads"]
            .as_object()
            .unwrap()
            .values()
            .flat_map(|rows| rows.as_array().unwrap())
            .all(|row| row["source_binding"].get("process_snapshot").is_none())
    );
    // A user-supplied request id and reason are not proof of a past process write.
    let mut unrelated = reopened.clone();
    let tx = unrelated.journal.last_mut().unwrap();
    tx.batch_id = id;
    tx.provenance.reason = reopened.proposals[&id].rationale.clone();
    let err = execute(&mut unrelated, &original).unwrap_err();
    assert!(
        err.to_string().contains("committed request differs"),
        "{err}"
    );
    // Retrying an actual completed opening change reconciles the exact accepted receipt.
    let good = make_plan(&model, Some(&rule)).unwrap();
    let apply = request(
        &model,
        Action::Apply {
            settings: rule,
            request_id: Uuid::new_v4(),
            review_hash: good.result["review_hash"].as_str().unwrap().into(),
        },
    );
    let complete = execute(&mut model, &apply).unwrap();
    let applied_entries = model.journal.len();
    assert_eq!(execute(&mut model, &apply).unwrap(), complete);
    assert_eq!(model.journal.len(), applied_entries);
}
