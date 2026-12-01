//! Match a refreshed model to the exact project, revision and journal.
use super::*;
pub(super) fn validate_read_model(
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
