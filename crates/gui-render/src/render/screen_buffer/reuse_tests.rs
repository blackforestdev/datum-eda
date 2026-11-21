//! Changing preview geometry must fit two admitted snapshots, not three.
use super::*;
use crate::text_gpu::{budget::Budget, staging_vec::StagingVec};

#[test]
#[ignore = "requires local GPU; run serially with visual feature"]
fn changing_geometry_reuses_spare_storage_under_two_snapshot_budget() {
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let maximum = 40_000;
    let snapshots = 2 * StagingVec::<u8>::capacity_bytes(maximum).unwrap();
    let ranges = StagingVec::<std::ops::Range<usize>>::capacity_bytes(1).unwrap();
    let host = Budget::new(snapshots + ranges);
    let mut stream = ScreenBuffer::default().with_staging_budget(host.clone());
    let mut reusable = None;
    // Shrink through a reused spare, then grow past that spare's capacity.
    // Both operations used to reserve a third snapshot before releasing it.
    for (index, words) in [10_000, 9_999, 9_998, 10_000].into_iter().enumerate() {
        let values = vec![index as u32 + 1; words];
        stream
            .sync(&device, &queue, "preview-geometry", &values)
            .unwrap();
        if index == 2 {
            assert_eq!(Some(stream.prepared.as_ptr()), reusable);
        }
        stream.flush_uploads(&device, &queue);
        if index == 1 {
            reusable = Some(stream.prepared.as_ptr());
        }
        assert_eq!(
            super::tests::read(
                &device,
                &queue,
                stream.buffer().unwrap(),
                (words * 4) as u64
            ),
            bytemuck::cast_slice::<u32, u8>(&values)
        );
        assert!(host.peak() <= snapshots + ranges);
    }
    drop(stream);
    assert_eq!(host.used(), 0);
}
