//! Native edit worker lifecycle and shared client ownership.
use super::*;

pub(crate) struct EditWork {
    pub(crate) working: Option<working::SharedDesign>,
    pub(crate) recovery_session_id: eda_engine::substrate::ObjectId,
    pub(super) closing: Option<working_close::CloseRequest>,
    pub(super) checkpoint: working_save::CheckpointWork,
    pub preview: Option<NativeMovePreview>,
    pub(super) previous_context_tool: Option<WorkspaceTool>,
    pub(super) preview_tip: Option<String>,
    pub(super) pending_position: Option<PointNm>,
    pub(super) exact_position: Option<PointNm>,
    pub(super) current_position: Option<PointNm>,
    pub(super) exact_cursor: Option<(f32, f32)>,
    pub(super) coordinate_escape_release: bool,
    pub(super) preview_awaiting_presentation: bool,
    pub(super) pending_move_base: Option<(bool, datum_gui_protocol::BoardReviewSceneV1)>,
    pub(super) pending: Option<mpsc::Receiver<Answer>>,
    pub(super) process_pending: Option<mpsc::Receiver<board_process::ProcessReply>>,
    pub(super) library_pending: Option<mpsc::Receiver<library_revisions::PreviewReply>>,
    pub(super) database_pending: Option<mpsc::Receiver<library_database::DatabaseReply>>,
    /// Startup verb catalog from the warmup describe, fed back through the wake
    /// so native-edit menus reflect engine capability from cold open rather than
    /// only after the first edit populates it.
    pub(super) catalog_pending: Option<mpsc::Receiver<catalog::CatalogReply>>,
    pub(super) catalog_project: Option<catalog::CatalogProject>,
    pub(super) catalog_failure: Option<String>,
    pub(super) client: Arc<Mutex<Option<NativeProjectClient>>>,
    pub(crate) preference_projection: Option<crate::project_preferences_runtime::Projection>,
    pub(crate) wake: winit::event_loop::EventLoopProxy<()>,
    pub(super) footprint_poses: std::collections::VecDeque<footprint_pose_queue::Pose>,
    pub(super) reference_edits: Option<reference_edits::ReferenceEdits>,
    pub blocked: bool,
}
impl EditWork {
    pub fn new(wake: winit::event_loop::EventLoopProxy<()>) -> Self {
        Self {
            working: working::attachment(),
            recovery_session_id: eda_engine::substrate::ObjectId::new_v4(),
            closing: None,
            checkpoint: Default::default(),
            preference_projection: None,
            preview: None,
            previous_context_tool: None,
            preview_tip: None,
            pending_position: None,
            exact_position: None,
            current_position: None,
            exact_cursor: None,
            coordinate_escape_release: false,
            preview_awaiting_presentation: false,
            pending_move_base: None,
            pending: None,
            process_pending: None,
            library_pending: None,
            database_pending: None,
            catalog_pending: None,
            catalog_project: None,
            catalog_failure: None,
            client: Arc::new(Mutex::new(None)),
            wake,
            footprint_poses: Default::default(),
            reference_edits: None,
            blocked: false,
        }
    }
    pub(crate) fn reset_project(&mut self) {
        debug_assert!(!self.pending() && !self.checkpoint.pending());
        if self.working.is_some() {
            self.working = Some(Arc::new(Mutex::new(None)));
        }
        self.recovery_session_id = eda_engine::substrate::ObjectId::new_v4();
        self.preview = None;
        self.previous_context_tool = None;
        self.preview_tip = None;
        self.pending_position = None;
        self.exact_position = None;
        self.current_position = None;
        self.exact_cursor = None;
        self.coordinate_escape_release = false;
        self.preview_awaiting_presentation = false;
        self.pending_move_base = None;
        self.footprint_poses.clear();
        self.reference_edits = None;
        self.blocked = false;
        self.catalog_pending = None;
        self.catalog_project = None;
        self.catalog_failure = None;
        self.process_pending = None;
        self.library_pending = None;
        self.database_pending = None;
    }
    pub(crate) fn checkpoint_unsettled(&self) -> bool {
        self.checkpoint.pending() || self.checkpoint.needs_confirmation()
    }
    pub fn pending(&self) -> bool {
        self.pending.is_some()
            || self.preference_projection.is_some()
            || self.library_pending.is_some()
            || self.database_pending.is_some()
            || self.process_pending.is_some()
    }
    pub(super) fn reconcile_again(
        &mut self,
        mut answer: Answer,
        inputs: native_edit_selection::Inputs,
    ) -> Result<()> {
        let (sender, receiver) = mpsc::sync_channel(1);
        let client = self.client.clone();
        let working = self.working.clone();
        let wake = self.wake.clone();
        std::thread::Builder::new()
            .name("datum-edit-selection".into())
            .spawn(move || {
                let result = (|| -> Result<()> {
                    let next = answer.next.as_mut().context("Edit scene unavailable")?;
                    // Read-only superseding projection. The committed mutation is
                    // never resent when input selection changed during preparation.
                    let prepared = answer
                        .selection
                        .take()
                        .context("Qualified selection basis unavailable")?;
                    answer.selection = Some(prepared.with_inputs(next, inputs)?);
                    if let Some(shared) = &working {
                        let owner = shared
                            .lock()
                            .map_err(|_| anyhow::anyhow!("Working Project unavailable"))?;
                        let model = owner.as_ref().context("Working Project closed")?.model();
                        anyhow::ensure!(
                            next.scene.source_revision == model.model_revision.0
                                && next.supervision.journal.accepted_transaction_tip
                                    == eda_engine::revision::transaction_tip(&model.journal)
                                        .map(|id| id.to_string()),
                            "Working Project changed during selection preparation"
                        );
                        return Ok(());
                    }
                    let owner = client
                        .lock()
                        .map_err(|_| anyhow::anyhow!("Native writer owner unavailable"))?;
                    let current = owner
                        .as_ref()
                        .context("Native writer unavailable")?
                        .describe(&answer.intent.project_root)?;
                    anyhow::ensure!(
                        current
                            .get("model_revision")
                            .and_then(serde_json::Value::as_str)
                            == Some(next.scene.source_revision.as_str())
                            && current
                                .get("transaction_tip")
                                .and_then(serde_json::Value::as_str)
                                == next.supervision.journal.accepted_transaction_tip.as_deref(),
                        "Project changed during selection preparation; reopen before editing"
                    );
                    Ok(())
                })();
                if let Err(error) = result {
                    answer.next = None;
                    answer.selection = None;
                    answer.result = Err(format!("{error:#}"));
                }
                finish_owned_edit(client, sender, answer, || {
                    let _ = wake.send_event(());
                });
            })?;
        self.pending = Some(receiver);
        Ok(())
    }
}
