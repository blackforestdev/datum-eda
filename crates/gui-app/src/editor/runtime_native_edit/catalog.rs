//! Project-qualified capability discovery on the existing companion warmup.
use super::*;
use std::{collections::BTreeSet, path::Path};

/// Extract the native-write verb ids from a `native.describe` response's `native_write_verbs`
/// catalog (W3 capability discovery). Used to populate truthful native-edit menu enablement.
pub(super) fn native_write_verb_ids(
    describe: &serde_json::Value,
) -> std::collections::BTreeSet<String> {
    describe
        .get("native_write_verbs")
        .and_then(serde_json::Value::as_array)
        .map(|verbs| {
            verbs
                .iter()
                .filter_map(|verb| verb.get("id").and_then(serde_json::Value::as_str))
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CatalogProject {
    root: PathBuf,
    project_id: String,
    generation: u64,
}

pub(super) struct CatalogReply {
    result: Result<BTreeSet<String>, String>,
    library: Option<serde_json::Value>,
}

impl CatalogProject {
    fn matches(&self, root: &Path, project_id: &str, generation: u64) -> bool {
        self.root == root && self.project_id == project_id && self.generation == generation
    }
}

impl EditWork {
    /// Warm the companion and return discovery through its existing wake route.
    /// Discovery never supplies a write receipt or replaces the live workspace.
    pub(crate) fn prepare_read(
        &mut self,
        root: PathBuf,
        project_id: String,
        generation: u64,
    ) -> Option<std::thread::JoinHandle<()>> {
        self.catalog_pending = None;
        self.catalog_failure = None;
        self.catalog_project = Some(CatalogProject {
            root: root.clone(),
            project_id: project_id.clone(),
            generation,
        });
        let working = self.working.clone();
        let client = self.client.clone();
        let wake = self.wake.clone();
        let (sender, receiver) = mpsc::sync_channel(1);
        let spawn = std::thread::Builder::new()
            .name("datum-native-prepare".into())
            .spawn(move || {
                let started = std::time::Instant::now();
                let mut library = None;
                let result = (|| -> Result<BTreeSet<String>> {
                    if let Some(shared) = &working {
                        let captured = shared.lock().map_err(|_| anyhow::anyhow!("Working Project unavailable"))?
                            .as_ref().map(|design| design.snapshot());
                        if let Some(design) = captured {
                            let model = design.model();
                            anyhow::ensure!(model.project.project_id.to_string() == project_id, "Working Project changed during capability discovery");
                            library = design.inspect_library().ok().map(|inspection| serde_json::json!({
                                "project_id": model.project.project_id,
                                "model_revision": model.model_revision,
                                "transaction_tip": eda_engine::revision::transaction_tip(&model.journal),
                                "library": inspection
                            }));
                            return Ok(working::write_verbs());
                        }
                    }
                    let mut owner = client
                        .lock()
                        .map_err(|_| anyhow::anyhow!("Native editor worker unavailable"))?;
                    if owner.is_none() {
                        *owner = Some(NativeProjectClient::spawn()?);
                    }
                    let describe = match owner.as_ref().unwrap().prepare_read(&root) {
                        Ok(describe) => describe,
                        Err(error) => {
                            // A failed transport can leave a dead companion cached.
                            // The next explicit discovery gets a fresh connection.
                            *owner = None;
                            return Err(error);
                        }
                    };
                    anyhow::ensure!(
                        describe
                            .get("project_id")
                            .and_then(serde_json::Value::as_str)
                            == Some(project_id.as_str()),
                        "Capability discovery returned another Project"
                    );
                    // A separate guarded read cannot disable the legacy verb
                    // catalog. Its snapshot is requalified on UI publication.
                    if let (Some(revision), Some(tip)) = (
                        describe
                            .get("model_revision")
                            .and_then(serde_json::Value::as_str),
                        describe.get("transaction_tip"),
                    ) {
                        let expected_tip = serde_json::from_value(tip.clone())?;
                        library = owner
                            .as_ref()
                            .unwrap()
                            .inspect_library_snapshot(
                                &root,
                                project_id.parse()?,
                                revision,
                                expected_tip,
                            )
                            .ok();
                    }
                    anyhow::ensure!(
                        describe
                            .get("native_write_verbs")
                            .is_some_and(|verbs| verbs.is_array()),
                        "Capability discovery returned no native write catalog"
                    );
                    Ok(native_write_verb_ids(&describe))
                })()
                .map_err(|error| format!("{error:#}"));
                trace_startup_timing(format!(
                    "native companion preparation {}ms verbs={:?}",
                    started.elapsed().as_millis(),
                    result.as_ref().map(BTreeSet::len)
                ));
                // Release worker ownership before publishing completion, including errors.
                drop(client);
                let _ = sender.send(CatalogReply { result, library });
                let _ = wake.send_event(());
            });
        match spawn {
            Ok(handle) => {
                self.catalog_pending = Some(receiver);
                Some(handle)
            }
            Err(error) => {
                trace_startup_timing(format!("native companion preparation unavailable: {error}"));
                self.catalog_failure = Some(error.to_string());
                None
            }
        }
    }
}

impl Runtime {
    fn current_catalog_project(&self) -> Option<&CatalogProject> {
        let backing = self.workspace().backing.as_ref()?;
        self.native_edit.catalog_project.as_ref().filter(|project| {
            project.matches(
                &backing.request.project_root,
                &self.workspace().scene.project_uuid,
                self.project_open.session_generation,
            )
        })
    }

    pub(crate) fn unavailable_catalog_feedback(&mut self) -> String {
        let Some(project) = self.current_catalog_project().cloned() else {
            return datum_gui_protocol::gui_menu_model::NATIVE_CATALOG_UNAVAILABLE.into();
        };
        if self.native_edit.catalog_pending.is_some() {
            return "Discovering Project editing capabilities. Choose the command again when discovery finishes.".into();
        }
        let Some(reason) = self.native_edit.catalog_failure.take() else {
            return "The Project engine offered no editing operations.".into();
        };
        if self
            .native_edit
            .prepare_read(project.root, project.project_id, project.generation)
            .is_some()
        {
            format!(
                "Capability discovery failed: {reason}. Retrying discovery. Choose the command again when it finishes."
            )
        } else {
            format!(
                "Capability discovery failed: {reason}. Could not start another attempt: {}",
                self.native_edit
                    .catalog_failure
                    .as_deref()
                    .unwrap_or("worker unavailable")
            )
        }
    }

    pub(crate) fn poll_native_catalog(&mut self) -> bool {
        let Some(receiver) = &self.native_edit.catalog_pending else {
            return false;
        };
        let reply = match receiver.try_recv() {
            Ok(reply) => reply,
            Err(mpsc::TryRecvError::Empty) => return false,
            Err(mpsc::TryRecvError::Disconnected) => CatalogReply {
                result: Err("Capability discovery worker disconnected".into()),
                library: None,
            },
        };
        self.native_edit.catalog_pending = None;
        if self.current_catalog_project().is_none() {
            return false;
        }
        match reply.result {
            Ok(verbs) => {
                // An explicitly empty catalog stays empty; never restore prior capabilities.
                self.session
                    .workspace_mut()
                    .backing
                    .as_mut()
                    .unwrap()
                    .native_write_verbs = verbs;
            }
            Err(reason) => {
                self.session
                    .workspace_mut()
                    .backing
                    .as_mut()
                    .unwrap()
                    .native_write_verbs
                    .clear();
                self.native_edit.catalog_failure = Some(reason.clone());
                self.log_console_refusal(
                    ConsoleFeedbackSource::Menu,
                    format!("Native editing capability discovery failed: {reason}"),
                );
            }
        }
        let browser = &mut self.session.workspace_mut().library;
        if let Some(description) = reply.library {
            // A write or Undo/Redo may have superseded startup warmup while
            // retaining the same Project identity and open generation.
            let _ = browser.set_revision_inspection(description);
        }
        self.invalidate_frame();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_reply_cannot_cross_a_project_switch_or_reopen() {
        let reply = CatalogProject {
            root: PathBuf::from("project-a"),
            project_id: "id-a".into(),
            generation: 7,
        };
        assert!(reply.matches(Path::new("project-a"), "id-a", 7));
        assert!(!reply.matches(Path::new("copied-project-a"), "id-a", 7));
        assert!(!reply.matches(Path::new("project-a"), "replacement-id", 7));
        assert!(!reply.matches(Path::new("project-a"), "id-a", 8));
    }
}
