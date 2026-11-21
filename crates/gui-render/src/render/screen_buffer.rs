//! Bounded last-content ownership for immediate screen-space vertex uploads.
use super::vertex_allocation::VertexAllocation;

// Submitted and prepared snapshots are separate so cancellation preserves the
// comparison baseline. Each is bounded by this stream's admitted GPU capacity;
// all screen streams therefore retain at most twice their shared GPU allowance
// in snapshot payload, plus allocation headers. Shrink/uncached retirement trims
// obsolete storage instead of retaining each stream's historical peak. Their
// actual capacities and headers also share host/process staging admission.

pub(crate) enum OwnedPreparation {
    Clear,
    Submitted,
    Prepared,
    Changed {
        allocation: Option<VertexAllocation>,
        bytes: crate::text_gpu::staging_vec::StagingVec<u8>,
        ranges: crate::text_gpu::staging_vec::StagingVec<std::ops::Range<usize>>,
        uploaded: usize,
    },
}

pub(crate) struct ScreenBuffer {
    snapshot: crate::text_gpu::staging_vec::StagingVec<u8>,
    allocation: VertexAllocation,
    pending: crate::text_gpu::staging_vec::StagingVec<std::ops::Range<usize>>,
    staging_budget: std::sync::Arc<crate::text_gpu::budget::Budget>,
    prepared: crate::text_gpu::staging_vec::StagingVec<u8>,
    has_prepared: bool,
    #[cfg(test)]
    pub(crate) last_upload_bytes: usize,
}

impl Default for ScreenBuffer {
    fn default() -> Self {
        Self {
            snapshot: Default::default(),
            allocation: VertexAllocation::default()
                .with_generation_limit(crate::text_gpu::budget::Budget::new(2)),
            pending: Default::default(),
            staging_budget: crate::text_gpu::budget::Budget::new(16 * 1024 * 1024),
            prepared: Default::default(),
            has_prepared: false,
            #[cfg(test)]
            last_upload_bytes: 0,
        }
    }
}

impl ScreenBuffer {
    pub(crate) fn with_budgets(
        budgets: Vec<std::sync::Arc<crate::text_gpu::budget::Budget>>,
    ) -> Self {
        Self {
            allocation: VertexAllocation::with_budgets(budgets)
                .with_generation_limit(crate::text_gpu::budget::Budget::new(2)),
            ..Self::default()
        }
    }

    pub(crate) fn with_budget(budget: std::sync::Arc<crate::text_gpu::budget::Budget>) -> Self {
        Self::with_budgets(vec![budget])
    }

    pub(crate) fn with_staging_budget(
        mut self,
        budget: std::sync::Arc<crate::text_gpu::budget::Budget>,
    ) -> Self {
        assert_eq!(
            self.pending.allocated_bytes(),
            0,
            "assign staging owner before use"
        );
        self.staging_budget = budget;
        self
    }

    pub(crate) fn replacement(&self) -> Self {
        Self {
            allocation: self.allocation.replacement(),
            staging_budget: self.staging_budget.clone(),
            ..Self::default()
        }
    }

    pub(crate) fn with_generation_limit(
        mut self,
        budget: std::sync::Arc<crate::text_gpu::budget::Budget>,
    ) -> Self {
        self.allocation = self.allocation.with_generation_limit(budget);
        self
    }

    pub(crate) fn with_retention_budget(
        mut self,
        budget: std::sync::Arc<crate::text_gpu::budget::Budget>,
    ) -> Self {
        self.allocation = self.allocation.with_retention_budget(budget);
        self
    }

    pub(crate) fn retire_uncached_gpu(&mut self) {
        self.allocation.retire_uncached();
        if self.allocation.buffer().is_none() {
            self.pending = Default::default();
            self.snapshot = Default::default();
            self.prepared = Default::default();
        }
    }

    pub(crate) fn snapshot_bytes(&self) -> u64 {
        self.snapshot.allocated_bytes() + self.prepared.allocated_bytes()
    }

    pub(crate) fn pending_metadata_bytes(&self) -> u64 {
        self.pending.allocated_bytes()
    }

    pub(crate) fn set_consumers(&self, consumers: crate::resource_consumers::Consumers) {
        self.allocation.set_consumers(consumers);
    }

    pub(crate) fn buffer(&self) -> Option<&wgpu::Buffer> {
        self.allocation.buffer()
    }

    pub(crate) fn submission_ref(&self) -> Option<crate::text_gpu::lifetime::SubmissionRef> {
        self.allocation.submission_ref()
    }

    pub(crate) fn cancel_uploads(&mut self) {
        self.pending.clear();
        self.has_prepared = false;
        if self.prepared.len() as u64 > self.allocation.buffer().map_or(0, wgpu::Buffer::size) {
            self.prepared = Default::default();
        }
    }

    pub(crate) fn append_sources<'a>(
        &'a self,
        out: &mut impl Extend<crate::text_gpu::upload::plan::Source<'a>>,
    ) {
        if !self.pending.is_empty() {
            out.extend(std::iter::once(crate::text_gpu::upload::plan::Source {
                target: self.allocation.upload_target(),
                buffer: self.allocation.buffer().unwrap(),
                bytes: &self.prepared,
                ranges: crate::text_gpu::upload::plan::Ranges::Prepared(&self.pending),
            }));
        }
    }
    #[cfg(all(test, feature = "visual"))]
    pub(crate) fn append_uploads<'a>(
        &'a self,
        out: &mut impl Extend<crate::text_gpu::upload::BufferUpload<'a>>,
    ) {
        let mut sources = Vec::new();
        self.append_sources(&mut sources);
        out.extend(crate::text_gpu::upload::plan::Uploads::sources(&sources));
    }

    pub(crate) fn finish_uploads(&mut self) {
        if self.has_prepared {
            std::mem::swap(&mut self.snapshot, &mut self.prepared);
        }
        self.cancel_uploads();
    }

    #[cfg(all(test, feature = "visual"))]
    pub(crate) fn flush_uploads(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        let mut uploads = Vec::new();
        self.append_uploads(&mut uploads);
        crate::text_gpu::upload::submit_buffers_for_test(device, queue, &uploads);
        self.finish_uploads();
    }

    /// Exact bytes are the key: equal size, allocator reuse, NaN payloads and
    /// signed zero cannot produce a false hit. Placement is already baked into
    /// these screen vertices; painter order stays in the caller's draw schedule.
    pub(crate) fn sync<T: bytemuck::Pod>(
        &mut self,
        device: &wgpu::Device,
        _queue: &wgpu::Queue,
        label: &str,
        vertices: &[T],
    ) -> anyhow::Result<usize> {
        self.sync_payload(
            device,
            label,
            bytemuck::cast_slice(vertices),
            std::mem::size_of::<T>(),
        )
    }

    /// Adopt already-admitted encoded bytes as the prepared snapshot. There is
    /// no second full-sized encoding allocation or uncharged scratch payload.
    pub(crate) fn prepare_owned(
        &self,
        device: &wgpu::Device,
        label: &str,
        bytes: crate::text_gpu::staging_vec::StagingVec<u8>,
        stride: usize,
    ) -> anyhow::Result<OwnedPreparation> {
        if let Some(unchanged) = self.unchanged(&bytes) {
            return Ok(unchanged);
        }
        let allocation = if self.allocation.fits(bytes.len() as u64) {
            None
        } else {
            let mut replacement = self.allocation.staged_replacement();
            replacement.replace_if_needed(device, label, &bytes)?;
            Some(replacement)
        };
        let old = if allocation.is_some() {
            &[][..]
        } else {
            self.snapshot.as_ref()
        };
        let count = crate::text_gpu::upload::plan::Dirty::new(old, &bytes, stride).count();
        let mut ranges =
            crate::text_gpu::staging_vec::StagingVec::new(count, &self.staging_budget)?;
        let uploaded = dirty_ranges(old, &bytes, stride, |offset, payload| {
            ranges.push(offset as usize..offset as usize + payload.len())
        });
        Ok(OwnedPreparation::Changed {
            allocation,
            bytes,
            ranges,
            uploaded,
        })
    }

    pub(crate) fn commit_owned(&mut self, preparation: OwnedPreparation) -> usize {
        #[cfg(test)]
        {
            self.last_upload_bytes = 0;
        }
        match preparation {
            OwnedPreparation::Clear => {
                self.allocation.clear();
                self.snapshot = Default::default();
                self.pending = Default::default();
                self.prepared = Default::default();
                self.has_prepared = false;
                0
            }
            OwnedPreparation::Submitted => {
                self.cancel_uploads();
                0
            }
            OwnedPreparation::Prepared => 0,
            OwnedPreparation::Changed {
                allocation,
                bytes,
                ranges,
                uploaded,
            } => {
                if let Some(allocation) = allocation {
                    self.allocation.install(allocation);
                    self.snapshot = Default::default();
                }
                self.allocation.set_requested_bytes(bytes.len() as u64);
                self.prepared = bytes;
                self.pending = ranges;
                self.has_prepared = true;
                #[cfg(test)]
                {
                    self.last_upload_bytes = uploaded;
                }
                uploaded
            }
        }
    }

    fn unchanged(&self, bytes: &[u8]) -> Option<OwnedPreparation> {
        if bytes.is_empty() {
            Some(OwnedPreparation::Clear)
        } else if self.allocation.buffer().is_some() && self.snapshot.as_ref() == bytes {
            Some(OwnedPreparation::Submitted)
        } else if self.has_prepared && self.prepared.as_ref() == bytes {
            Some(OwnedPreparation::Prepared)
        } else {
            None
        }
    }

    fn sync_payload(
        &mut self,
        device: &wgpu::Device,
        label: &str,
        bytes: &[u8],
        stride: usize,
    ) -> anyhow::Result<usize> {
        #[cfg(test)]
        {
            self.last_upload_bytes = 0;
        }
        if let Some(unchanged) = self.unchanged(bytes) {
            return Ok(self.commit_owned(unchanged));
        }
        if self.allocation.replace_if_needed(device, label, bytes)? {
            // A fresh allocation has no submitted content, even if the prior
            // allocation's snapshot happens to match a later preparation.
            self.snapshot = Default::default();
            self.cancel_uploads();
        }
        let mut ranges = 0;
        dirty_ranges(&self.snapshot, bytes, stride, |_, _| ranges += 1);
        self.pending.ensure_capacity(ranges, &self.staging_budget)?;
        // A submitted frame leaves a spare snapshot, not a pending plan.
        // Reuse its capacity across changing preview geometry; discard an
        // undersized spare before growth so a third full snapshot is not charged.
        // A still-pending plan retains its bytes until replacement is admitted.
        if !self.has_prepared && self.prepared.capacity() < bytes.len() {
            self.prepared = Default::default();
        }
        let prepared = if self.prepared.capacity() < bytes.len() {
            Some(crate::text_gpu::staging_vec::StagingVec::from_slice(
                bytes,
                &self.staging_budget,
            )?)
        } else {
            None
        };
        self.pending.clear();
        let uploaded = dirty_ranges(&self.snapshot, bytes, stride, |offset, bytes| {
            self.pending
                .push(offset as usize..offset as usize + bytes.len())
        });
        if let Some(prepared) = prepared {
            self.prepared = prepared;
        } else if self.prepared.len() == bytes.len() {
            self.prepared.copy_from_slice(bytes);
        } else {
            self.prepared.clear();
            self.prepared.extend_from_slice(bytes);
        }
        self.has_prepared = true;
        #[cfg(test)]
        {
            self.last_upload_bytes = uploaded;
        }
        Ok(uploaded)
    }
}

// Transfer exactly the changed COPY_BUFFER_ALIGNMENT words. Adjacent dirty
// words share a copy; clean words split it even inside a vertex or instance.
// The caller batches these ranges into one explicit staging allocation.
pub(crate) fn dirty_ranges<'a>(
    old: &[u8],
    new: &'a [u8],
    stride: usize,
    mut write: impl FnMut(u64, &'a [u8]),
) -> usize {
    let mut uploaded = 0;
    for (offset, bytes) in crate::text_gpu::upload::plan::Dirty::new(old, new, stride) {
        write(offset, bytes);
        uploaded += bytes.len();
    }
    uploaded
}

#[cfg(all(test, feature = "visual"))]
#[path = "screen_buffer/tests.rs"]
mod tests;

#[cfg(all(test, feature = "visual"))]
#[path = "screen_buffer/reuse_tests.rs"]
mod reuse_tests;
