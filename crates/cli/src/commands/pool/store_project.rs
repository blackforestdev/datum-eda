//! Thin project adapter: engine preparation followed by the existing proposal path.
use std::path::Path;

use anyhow::{Context, Result, bail};
use eda_engine::{
    api::native_write::{
        WriteProvenance, commit_prepared, library_assets, library_store,
        registry::NativeWriteContext,
    },
    substrate::{
        ProjectResolver, ProposalCreateRequest, ProposalSource, create_draft_proposal_from_batch,
    },
};
use serde_json::{Value, json};

pub(super) fn prepare_project(
    store: &Path,
    root: &Path,
    request: Value,
    preview: bool,
    apply: bool,
) -> Result<Value> {
    let mut model = ProjectResolver::new(root).resolve()?;
    let context = NativeWriteContext {
        model: &model,
        project_root: root,
    };
    if request.get("action").and_then(Value::as_str) == Some("inspect_geometry_selection") {
        if !preview {
            bail!("physical correspondence inspection requires --preview");
        }
        let fields = request
            .as_object()
            .context("library project request must be an object")?;
        if fields.len() != 2 || !fields.contains_key("request") {
            bail!("geometry inspection requires exactly action and request");
        }
        let review =
            library_assets::inspect_geometry_selection(&context, fields["request"].clone())?;
        return Ok(json!({"status":"inspected","review":review}));
    }
    let source = crate::cli_commit_source()?;
    if apply && source != eda_engine::substrate::CommitSource::Cli {
        bail!(
            "direct automated project library apply is unsupported; proposal policy remains required"
        );
    }
    let provenance = WriteProvenance::new(
        "datum-eda-cli",
        source,
        "prepare deliberate library project change",
    );
    let (prepared, summary) = if request.get("action").and_then(Value::as_str) == Some("acquire") {
        // The positional locator is the sole physical source. Exact store and
        // generation guards remain engine-validated request fields.
        let fields = request
            .as_object()
            .context("library project request must be an object")?;
        if fields.len() != 2 || !fields.contains_key("request") {
            bail!("acquire requires exactly action and request");
        }
        let mut input = fields["request"]
            .as_object()
            .context("acquire request must be an object")?
            .clone();
        if input.contains_key("store_path") {
            bail!("use the positional store path rather than request.store_path");
        }
        input.insert("store_path".into(), serde_json::to_value(store)?);
        (
            library_store::prepare_acquisition(&context, provenance, Value::Object(input))?,
            json!({"action":"acquire","scope":"retain candidate; active project revision unchanged until separate adoption"}),
        )
    } else {
        let change = library_assets::prepare_library_change(&context, provenance, request)?;
        (change.prepared, change.summary)
    };
    if preview {
        return Ok(json!({"status":"prepared","summary":summary,"prepared":prepared}));
    }
    if apply {
        let report = commit_prepared(&mut model, root, prepared)?;
        return Ok(json!({"status":"committed","summary":summary,"commit":report}));
    }
    let proposal_source = match source {
        eda_engine::substrate::CommitSource::Cli => ProposalSource::Cli,
        eda_engine::substrate::CommitSource::Tool => ProposalSource::Tool,
        eda_engine::substrate::CommitSource::Assistant => ProposalSource::Assistant,
        _ => bail!("unsupported origin for a project library proposal"),
    };
    let proposal = create_draft_proposal_from_batch(
        &mut model,
        root,
        ProposalCreateRequest {
            proposal_id: None,
            batch: prepared.batch,
            rationale: "Review deliberate library project change".into(),
            source: proposal_source,
            checks_run: Vec::new(),
            finding_fingerprints: Vec::new(),
        },
    )?;
    let validation = crate::validate_proposal_in_model(&model, proposal.proposal_id, &proposal);
    Ok(
        json!({"status":"proposed","summary":summary,"proposal_id":proposal.proposal_id,
        "proposal":proposal,"validation":validation}),
    )
}
