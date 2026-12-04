//! Models share certified preimages. The first reader loads an unchanged shard.
use super::*;
use std::sync::OnceLock;

#[derive(Debug, Clone)]
pub(in crate::substrate) struct WorkingSources {
    root: PathBuf,
    sources: BTreeMap<Uuid, Arc<OnceLock<(Arc<serde_json::Value>, usize)>>>,
}

impl PartialEq for WorkingSources {
    fn eq(&self, other: &Self) -> bool {
        // The descriptor tree pins source identity. Warming a read cache does
        // not change the model.
        self.root == other.root
    }
}
impl Eq for WorkingSources {}

impl WorkingSources {
    pub(super) fn new(root: &Path, heads: &[SourceShardRef]) -> Self {
        Self {
            root: root.into(),
            sources: heads
                .iter()
                .map(|head| (head.shard_id, Arc::default()))
                .collect(),
        }
    }
    pub(in crate::substrate) fn read(
        &self,
        model: &DesignModel,
        head: &SourceShardRef,
        limit: usize,
    ) -> Result<(serde_json::Value, usize), EngineError> {
        let cell = self
            .sources
            .get(&head.shard_id)
            .ok_or_else(|| EngineError::Validation("Unknown working source".into()))?;
        if cell.get().is_none() {
            let bytes = super::super::source_shard::io::read_regular_file(
                &self.root,
                &head.relative_path,
                limit,
            )?;
            let value = super::super::journal::capture_shard_value_from_bytes(model, head, &bytes)?;
            cell.get_or_init(|| (Arc::new(value), bytes.len()));
        }
        let (value, len) = cell.get().expect("captured working source");
        if *len > limit {
            return Err(EngineError::Validation(
                "Captured working source exceeds read limit".into(),
            ));
        }
        Ok((value.as_ref().clone(), *len))
    }
    pub(super) fn replace(&mut self, id: Uuid, value: Arc<serde_json::Value>, bytes: usize) {
        self.sources
            .insert(id, Arc::new(OnceLock::from((value, bytes))));
    }
}
