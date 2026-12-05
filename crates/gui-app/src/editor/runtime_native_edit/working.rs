//! In-process edit worker. Only explicit checkpoints publish production files.
use super::*;
use datum_gui_protocol::workspace_loading::project_board_editor_workspace;
use eda_engine::substrate::{CommitProvenance, CommitSource, WorkingDesign};

pub(crate) type SharedDesign = Arc<Mutex<Option<WorkingDesign>>>;

pub(crate) fn enabled() -> bool {
    std::env::var_os("DATUM_NATIVE_WORKING_SESSION").as_deref() != Some(std::ffi::OsStr::new("0"))
}

pub(super) fn attachment() -> Option<SharedDesign> {
    enabled().then(|| Arc::new(Mutex::new(None)))
}

pub(super) fn write_verbs() -> std::collections::BTreeSet<String> {
    eda_engine::api::native_write::registry::native_write_verbs()
        .iter()
        .map(|verb| verb.id.to_owned())
        .collect()
}

pub(super) fn apply(
    shared: &SharedDesign,
    intent: &NativeEditIntent,
    request: &LiveReviewRequest,
    inputs: native_edit_selection::Inputs,
) -> Result<Answer> {
    let (model, dirty, result) = {
        let mut guard = shared
            .lock()
            .map_err(|_| anyhow::anyhow!("Working Project unavailable"))?;
        if guard.is_none() {
            *guard = Some(WorkingDesign::open(&intent.project_root)?);
        }
        let design = guard.as_mut().context("Working Project unavailable")?;
        let history = |reason: &str| CommitProvenance {
            actor: "datum-gui".into(),
            source: CommitSource::Manual,
            reason: reason.into(),
        };
        let result: Result<()> = (|| {
            intent.validate_working_basis(design.model())?;
            match intent.action {
                NativeEditAction::Undo { .. } => {
                    design.undo(history("Undo Project edit"))?;
                }
                NativeEditAction::Redo { .. } => {
                    design.redo(history("Redo Project edit"))?;
                }
                NativeEditAction::Save => anyhow::bail!("Save requires a Project checkpoint"),
                NativeEditAction::Proposal | NativeEditAction::BoardProcess { .. } => {
                    anyhow::bail!("This action requires the saved Project editor")
                }
                _ => {
                    design.edit(intent.prepare_working_batch(design.model())?)?;
                }
            }
            Ok(())
        })();
        (design.shared_model(), design.is_dirty(), result)
    };
    let mut next = project_board_editor_workspace(request, model.clone())?;
    if let Some(backing) = &mut next.backing {
        backing.native_write_verbs = write_verbs();
    }
    next.working_dirty = dirty;
    let selection = native_edit_selection::prepare_from_model(
        &mut next,
        inputs,
        model,
        runtime_selection::SelectionReadCache::default(),
    )?;
    Ok(Answer {
        board_process: None,
        proposal: None,
        intent: intent.clone(),
        result: result
            .map(|()| {
                if dirty {
                    "Project edited · Unsaved changes".into()
                } else {
                    "Returned to the saved Project".into()
                }
            })
            .map_err(|error| error.to_string()),
        next: Some(next),
        selection: Some(selection),
    })
}
