use super::*;

impl ProjectResolver {
    pub(crate) fn resolve_for_write_with_lease(
        &self,
        lease: &ProjectWriteLease,
    ) -> Result<DesignModel, EngineError> {
        lease.validate(&self.project_root)?;
        let journal_path = crate::substrate::transaction_journal_path(&self.project_root);
        if journal_path.exists() {
            crate::substrate::journal_io::recover_torn_journal_tail(&journal_path)?;
        }
        self.resolve_with_lease(lease)
    }

    pub fn resolve_with_lease(
        &self,
        lease: &ProjectWriteLease,
    ) -> Result<DesignModel, EngineError> {
        self.resolve_with_library_profile(lease)
            .map(|(model, _)| model)
    }
}
