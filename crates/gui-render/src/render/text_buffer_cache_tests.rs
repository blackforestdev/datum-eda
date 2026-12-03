//! Shaped-cache identity, layout reuse and bounded retention proofs.
use super::retention_tests::{retain_overlay_buffers, retain_recent_text_buffers};
use super::*;

pub(super) fn run() -> TextRun {
    TextRun {
        rotation: Default::default(),
        origin: Default::default(),
        layer: Default::default(),
        text: "Cache label".into(),
        rich_spans: vec![],
        x: 0.0,
        y: 0.0,
        size: 12.0,
        color: TEXT_PRIMARY,
        face: TextFace::Ui,
        clip_bounds: None,
        layout_size: None,
    }
}

#[test]
fn borrowed_lookup_preserves_the_complete_existing_key() {
    let mut original = run();
    original.rich_spans.push(TextRunSpan {
        text: "span".into(),
        color: TEXT_PRIMARY,
        bold: false,
        italic: false,
    });
    let key = text_buffer_key(&original, 1280, 800);
    let mut variants = vec![original.clone()];
    for change in 0..10 {
        let mut changed = original.clone();
        match change {
            0 => {
                changed.x += 20.0;
                changed.y += 30.0;
                changed.color = TEXT_SECONDARY;
            }
            1 => changed.text.push('!'),
            2 => changed.size += 1.0,
            3 => changed.face = TextFace::Terminal,
            4 => changed.rich_spans[0].text.push('!'),
            5 => changed.rich_spans[0].bold = true,
            6 => changed.rich_spans[0].italic = true,
            7 => changed.rich_spans[0].color = TEXT_SECONDARY,
            8 => changed.rich_spans.clear(),
            _ => {
                changed.clip_bounds = Some(RectPx {
                    x: 0.0,
                    y: 0.0,
                    width: 40.0,
                    height: 20.0,
                })
            }
        }
        variants.push(changed);
    }
    for candidate in variants {
        for (width, height) in [(1280, 800), (25, 10)] {
            assert_eq!(
                matches_run(
                    &key,
                    &candidate,
                    text_buffer_extent(&candidate, width, height)
                ),
                key == text_buffer_key(&candidate, width, height)
            );
        }
    }
}

#[test]
fn real_shaped_cache_reuses_placement_changes_and_retires_old_workspace_rows() {
    let mut fonts = load_datum_fonts();
    let mut cache = TextBufferCache::default();
    let original = run();
    cache.begin_frame(Profile::Workspace);
    let (indices, cold) = cache.indices(&mut fonts, std::slice::from_ref(&original), 1280, 800);
    assert_eq!(cold.misses, 1);
    assert!(
        cache.entries()[indices[0]]
            .buffer
            .layout_runs()
            .next()
            .is_some()
    );
    let key_storage = cache.entries()[indices[0]].key.text.as_ptr();
    let mut moved = original.clone();
    moved.x += 20.0;
    moved.color = TEXT_SECONDARY;
    cache.begin_frame(Profile::Workspace);
    let (warm_indices, warm) = cache.indices(&mut fonts, &[moved], 1280, 800);
    assert_eq!(warm.hits, 1);
    assert_eq!(warm.misses, 0);
    assert_eq!(indices, warm_indices);
    assert_eq!(key_storage, cache.entries()[indices[0]].key.text.as_ptr());
    let mut changed = original.clone();
    changed.text.push('!');
    cache.begin_frame(Profile::Workspace);
    assert_eq!(cache.indices(&mut fonts, &[changed], 1280, 800).1.misses, 1);
    assert_eq!(cache.entries().len(), 2);
    cache.begin_frame(Profile::Workspace);
    assert_eq!(cache.entries().len(), 1);
    assert_ne!(cache.entries()[0].key.text, original.text);
    cache.begin_frame(Profile::Overlay);
    cache.indices(&mut fonts, std::slice::from_ref(&original), 1280, 800);
    cache.trim_overlay();
    cache.begin_frame(Profile::Overlay);
    assert_eq!(
        cache.indices(&mut fonts, &[original], 1280, 800).1.misses,
        0
    );
}

#[test]
fn real_overlay_cache_bounds_churn_and_rebuilds_evicted_labels() {
    let mut fonts = load_datum_fonts();
    let mut cache = TextBufferCache::default();
    let mut label = run();
    for index in 0..160 {
        label.text = format!("Preference label {index}");
        cache.begin_frame(Profile::Overlay);
        assert_eq!(
            cache
                .indices(&mut fonts, &[label.clone()], 1280, 800)
                .1
                .misses,
            1
        );
        cache.trim_overlay();
        assert!(cache.entries().len() <= MAX_OVERLAY_BUFFERS);
    }
    assert_eq!(cache.entries().len(), MAX_OVERLAY_BUFFERS);
    cache.begin_frame(Profile::Overlay);
    assert_eq!(
        cache
            .indices(&mut fonts, &[label.clone()], 1280, 800)
            .1
            .misses,
        0
    );
    label.text = "Preference label 0".into();
    assert_eq!(
        cache
            .indices(&mut fonts, &[label.clone()], 1280, 800)
            .1
            .misses,
        1
    );
    for index in 0..80 {
        label.text = format!("{index}: {}", "long preference description ".repeat(20));
        cache.begin_frame(Profile::Overlay);
        cache.indices(&mut fonts, &[label.clone()], 1280, 800);
        cache.trim_overlay();
        assert!(
            cache
                .entries()
                .iter()
                .map(|entry| entry.key.text.len())
                .sum::<usize>()
                <= MAX_OVERLAY_TEXT_BYTES
        );
    }
    assert!(cache.entries().len() < MAX_OVERLAY_BUFFERS);
    cache.begin_frame(Profile::Overlay);
    let (indices, warm) = cache.indices(&mut fonts, &[label.clone()], 1280, 800);
    assert_eq!(warm.misses, 0);
    assert_eq!(cache.entries()[indices[0]].key.text, label.text);
    assert!(
        cache.entries()[indices[0]]
            .buffer
            .layout_runs()
            .next()
            .is_some()
    );
    // Recreating this owner must not inherit retired labels or lookup indices.
    cache = TextBufferCache::default();
    assert!(cache.entries().is_empty());
    cache.begin_frame(Profile::Overlay);
    assert_eq!(cache.indices(&mut fonts, &[label], 1280, 800).1.misses, 1);
}

#[derive(Debug)]
struct SimulatedBuffer {
    key: String,
    last_used_frame: u64,
}

#[test]
fn dialog_cache_retains_scroll_history_with_count_and_text_budgets() {
    let mut entries = Vec::new();
    for frame in 0..1000 {
        entries.push(SimulatedBuffer {
            key: format!("row-{frame}"),
            last_used_frame: frame,
        });
        retain_overlay_buffers(
            &mut entries,
            |entry| entry.last_used_frame,
            |entry| entry.key.len(),
        );
        assert!(entries.len() <= MAX_OVERLAY_BUFFERS);
    }
    assert!(entries.iter().any(|entry| entry.key == "row-990"));
    assert!(entries.iter().any(|entry| entry.key == "row-999"));
    entries.extend((0..100).map(|n| SimulatedBuffer {
        key: "x".repeat(1024),
        last_used_frame: 1000 + n,
    }));
    retain_overlay_buffers(
        &mut entries,
        |entry| entry.last_used_frame,
        |entry| entry.key.len(),
    );
    assert!(entries.iter().map(|entry| entry.key.len()).sum::<usize>() <= MAX_OVERLAY_TEXT_BYTES);
    entries.push(SimulatedBuffer {
        key: "x".repeat(MAX_OVERLAY_TEXT_BYTES + 1),
        last_used_frame: 2000,
    });
    retain_overlay_buffers(
        &mut entries,
        |entry| entry.last_used_frame,
        |entry| entry.key.len(),
    );
    assert!(
        entries
            .iter()
            .all(|entry| entry.key.len() <= MAX_OVERLAY_TEXT_BYTES)
    );
}

#[test]
fn animated_agent_text_cache_retains_only_two_visible_generations() {
    const VISIBLE_RUNS: usize = 64;
    let mut cache: Vec<SimulatedBuffer> = Vec::new();
    let mut maximum_resident = 0usize;
    for unique in 0..100_000_usize {
        let frame = (unique / VISIBLE_RUNS + 1) as u64;
        if unique % VISIBLE_RUNS == 0 {
            retain_recent_text_buffers(&mut cache, frame, |entry| entry.last_used_frame);
        }
        let key = format!("agent-frame-{frame}-run-{}", unique % VISIBLE_RUNS);
        cache.push(SimulatedBuffer {
            key,
            last_used_frame: frame,
        });
        assert!(
            cache
                .iter()
                .any(|entry| entry.key == cache.last().unwrap().key)
        );
        maximum_resident = maximum_resident.max(cache.len());
    }
    assert_eq!(maximum_resident, VISIBLE_RUNS * 2);
    assert!(cache.len() <= VISIBLE_RUNS * 2);
    let last_frame = 100_000_usize.div_ceil(VISIBLE_RUNS) as u64;
    assert!(
        cache
            .iter()
            .all(|entry| entry.last_used_frame >= last_frame - 1)
    );
}

#[test]
fn extent_changes_relayout_cached_shaping_with_fresh_buffer_parity() {
    let mut fonts = load_datum_fonts();
    let mut cache = TextBufferCache::default();
    let mut label = run();
    label.text = "Text across several wrap widths: µm and Ω".into();
    let signature = |buffer: &TextLayout| {
        buffer
            .layout_runs()
            .map(|line| {
                (
                    line.line_y.to_bits(),
                    line.line_w.to_bits(),
                    format!("{:?}", line.glyphs),
                )
            })
            .collect::<Vec<_>>()
    };
    cache.begin_frame(Profile::Overlay);
    for (step, width) in [220.0, 90.0, 140.0, 90.0].into_iter().enumerate() {
        label.clip_bounds = Some(RectPx {
            x: 0.0,
            y: 0.0,
            width,
            height: 150.0,
        });
        let (indices, _) = cache.indices(&mut fonts, std::slice::from_ref(&label), 400, 300);
        let reused = &cache.entries()[indices[0]].buffer;
        assert!(!reused.shape_storage().is_null());
        let mut fresh = TextBufferCache::default();
        let (fresh_indices, _) = fresh.indices(&mut fonts, std::slice::from_ref(&label), 400, 300);
        assert_eq!(
            signature(reused),
            signature(&fresh.entries()[fresh_indices[0]].buffer)
        );
        assert_eq!(cache.shape_reuses, step.min(2));
    }
    let mut moved = label.clone();
    moved.x += 10.0;
    moved.clip_bounds.as_mut().unwrap().x += 10.0;
    assert_eq!(cache.indices(&mut fonts, &[moved], 400, 300).1.misses, 0);
    let reuse_count = cache.shape_reuses;
    label.size += 1.0;
    cache.indices(&mut fonts, std::slice::from_ref(&label), 400, 300);
    assert_eq!(
        cache.shape_reuses, reuse_count,
        "font-size change must shape afresh"
    );
    label.rich_spans.push(TextRunSpan {
        text: label.text.clone(),
        color: TEXT_PRIMARY,
        bold: true,
        italic: false,
    });
    cache.indices(&mut fonts, &[label], 400, 300);
    assert_eq!(
        cache.shape_reuses, reuse_count,
        "rich-style change must shape afresh"
    );
}

#[test]
fn indexed_lookup_checks_collisions_and_tracks_retirement() {
    let mut fonts = load_datum_fonts();
    let mut cache = TextBufferCache::default();
    let runs: Vec<_> = (0..640)
        .map(|index| TextRun {
            rotation: Default::default(),
            origin: Default::default(),
            layer: Default::default(),
            text: format!("indexed label {index}"),
            ..run()
        })
        .collect();
    cache.begin_frame(Profile::Overlay);
    let (cold, stats) = cache.indices(&mut fonts, &runs, 1280, 800);
    assert_eq!(stats.misses, runs.len());
    cache.key_comparisons = 0;
    let (warm, stats) = cache.indices(&mut fonts, &runs, 1280, 800);
    assert_eq!(warm, cold);
    assert_eq!(stats.hits, runs.len());
    assert_eq!(cache.key_comparisons, runs.len());

    // Force an unrelated entry into the same fingerprint bucket. The digest
    // narrows candidates only; accepting it as identity would return row zero.
    let fingerprint = run_fingerprint(&runs[1]);
    cache.lookup = vec![(fingerprint, 0), (fingerprint, 1)];
    cache.key_comparisons = 0;
    let (matched, _) = cache.indices(&mut fonts, &runs[1..2], 1280, 800);
    assert_eq!(matched, [1]);
    assert_eq!(cache.key_comparisons, 2);
    cache.rebuild_lookup();

    cache.begin_frame(Profile::Overlay);
    cache.indices(&mut fonts, &runs[639..], 1280, 800);
    cache.trim_overlay();
    assert_eq!(cache.entries[0].key.text, runs[639].text);
    assert_eq!(cache.entries.len(), MAX_OVERLAY_BUFFERS);
    assert_eq!(cache.lookup.len(), cache.entries.len());
    assert!(cache.lookup.capacity() <= 4 * MAX_OVERLAY_BUFFERS);
    assert!(cache.entries.capacity() <= 4 * MAX_OVERLAY_BUFFERS);
    eprintln!(
        "text index retained metadata capacity bytes={}",
        cache.lookup.capacity() * std::mem::size_of::<(u64, usize)>()
    );
    let retained: Vec<_> = cache
        .entries
        .iter()
        .map(|entry| entry.key.text.clone())
        .collect();
    for text in retained {
        let input = TextRun { text, ..run() };
        let (indices, stats) = cache.indices(&mut fonts, std::slice::from_ref(&input), 1280, 800);
        assert_eq!(stats.hits, 1);
        assert_eq!(cache.entries[indices[0]].key.text, input.text);
    }
    for _ in 0..2 {
        cache.begin_frame(Profile::Workspace);
        let (indices, stats) = cache.indices(&mut fonts, &runs[1..2], 1280, 800);
        assert_eq!(stats.hits, 1);
        assert_eq!(cache.entries[indices[0]].key.text, runs[1].text);
    }
    assert_eq!(cache.key_usage().label_entries, MAX_OVERLAY_BUFFERS);
    assert_eq!(cache.lookup.len(), MAX_OVERLAY_BUFFERS);
    cache.begin_frame(Profile::Workspace);
    cache.begin_frame(Profile::Workspace);
    assert_eq!(
        cache.entries.len(),
        MAX_OVERLAY_BUFFERS,
        "bounded labels survive workspace history expiry"
    );
    cache.trim_payload_to(0);
    assert!(cache.lookup.is_empty());
    assert_eq!(cache.lookup.capacity(), 0);
    assert_eq!(cache.entries.capacity(), 0);
}

#[test]
fn relayout_moves_unused_entries_but_preserves_current_frame_layouts() {
    let mut fonts = load_datum_fonts();
    let signature = |buffer: &TextLayout| {
        buffer
            .layout_runs()
            .map(|line| (line.line_w.to_bits(), format!("{:?}", line.glyphs)))
            .collect::<Vec<_>>()
    };
    for profile in [Profile::Workspace, Profile::Overlay] {
        let mut cache = TextBufferCache::default();
        let mut label = run();
        label.text = "Retain shaped paragraphs across wrap changes: µm Ω".into();
        let mut shape_storage = None;
        for width in [220, 90, 140, 90] {
            cache.begin_frame(profile);
            let revision = cache.revision();
            let (indices, stats) =
                cache.indices(&mut fonts, std::slice::from_ref(&label), width, 300);
            assert_eq!(indices, [0]);
            assert_eq!(stats.misses, 1, "changed layout remains a layout miss");
            assert_eq!(cache.entries.len(), 1, "obsolete layout must not be cloned");
            assert_ne!(cache.revision(), revision);
            let buffer = &cache.entries[0].buffer;
            let storage = buffer.shape_storage();
            assert_eq!(*shape_storage.get_or_insert(storage), storage);
            let mut fresh = TextBufferCache::default();
            fresh.indices(&mut fonts, std::slice::from_ref(&label), width, 300);
            assert_eq!(signature(buffer), signature(&fresh.entries[0].buffer));
            assert_eq!(
                cache
                    .indices(&mut fonts, std::slice::from_ref(&label), width, 300)
                    .1
                    .hits,
                1
            );
            if matches!(profile, Profile::Overlay) {
                cache.trim_overlay();
            }
        }
        // Two consumers may need different extents within one preparation. The
        // first index must keep its layout while the second gets a separate one.
        cache.begin_frame(profile);
        let (first, _) = cache.indices(&mut fonts, std::slice::from_ref(&label), 90, 300);
        let before = signature(&cache.entries[first[0]].buffer);
        let (second, _) = cache.indices(&mut fonts, std::slice::from_ref(&label), 210, 300);
        assert_ne!(first, second);
        assert_eq!(signature(&cache.entries[first[0]].buffer), before);
        assert_eq!(cache.entries[first[0]].key.width_px, 90);
        assert_eq!(cache.entries[second[0]].key.width_px, 210);
    }
}

#[test]
fn explicit_layout_extent_survives_visibility_changes() {
    let mut label = run();
    label.layout_size = Some((100.0, 30.0));
    let expected = text_buffer_key(&label, 960, 300);
    for visible_height in [30.0, 29.75, 5.0] {
        label.clip_bounds = Some(RectPx {
            x: 25.5,
            y: 60.0,
            width: 78.0,
            height: visible_height,
        });
        assert_eq!(text_buffer_key(&label, 960, 300), expected);
    }
    label.layout_size = Some((120.0, 30.0));
    assert_ne!(text_buffer_key(&label, 960, 300), expected);
}

#[test]
fn overlay_key_budget_charges_allocated_plain_and_rich_text_capacity() {
    let mut fonts = load_datum_fonts();
    for rich in [false, true] {
        let mut cache = TextBufferCache::default();
        let mut label = run();
        label.rich_spans.push(TextRunSpan {
            text: "retained span".into(),
            color: TEXT_PRIMARY,
            bold: false,
            italic: false,
        });
        cache.begin_frame(Profile::Overlay);
        let (indices, _) = cache.indices(&mut fonts, std::slice::from_ref(&label), 960, 720);
        let entry = &mut cache.entries[indices[0]];
        let text = if rich {
            &mut entry.key.rich_spans[0].text
        } else {
            &mut entry.key.text
        };
        text.reserve(MAX_OVERLAY_TEXT_BYTES + 1);
        let usage = cache.key_usage();
        assert_eq!(usage.entries, 1);
        let key = &cache.entries[0].key;
        assert_eq!(
            usage.key_text_bytes,
            key.text.capacity() + key.rich_spans[0].text.capacity()
        );
        assert!(usage.key_text_bytes > MAX_OVERLAY_TEXT_BYTES);
        assert!(usage.entry_storage_bytes >= std::mem::size_of::<CachedTextBuffer>());
        let revision = cache.revision();
        cache.trim_overlay();
        assert!(
            cache.revision() > revision,
            "retirement invalidates glyph indices"
        );
        assert_eq!(cache.key_usage().entries, 0);
        assert_eq!(cache.key_usage().key_text_bytes, 0);
        assert_eq!(
            cache.key_usage().entry_storage_bytes,
            std::mem::size_of::<TextBufferCache>()
        );
        cache.begin_frame(Profile::Overlay);
        assert_eq!(cache.indices(&mut fonts, &[label], 960, 720).1.misses, 1);
        cache.trim_overlay();
        assert!(cache.key_usage().key_text_bytes <= MAX_OVERLAY_TEXT_BYTES);
    }
}

#[test]
fn owned_shape_accounting_deduplicates_extent_variants_and_releases_eviction() {
    let mut fonts = load_datum_fonts();
    let mut cache = TextBufferCache::default();
    let mut label = run();
    label.text = "Shared shape storage across simultaneous extents".into();
    cache.begin_frame(Profile::Workspace);
    cache.indices(&mut fonts, std::slice::from_ref(&label), 180, 300);
    let unique_shape_bytes: usize = cache.entries[0]
        .buffer
        .shape_allocations()
        .map(|(_, bytes)| bytes)
        .sum();
    assert!(unique_shape_bytes > 0);
    cache.indices(&mut fonts, std::slice::from_ref(&label), 90, 300);
    assert_eq!(cache.entries.len(), 2);
    assert_eq!(
        cache.entries[0].buffer.shape_storage(),
        cache.entries[1].buffer.shape_storage()
    );
    let layout_bytes: usize = cache
        .entries
        .iter()
        .map(|entry| entry.buffer.layout_storage_bytes())
        .sum();
    assert_eq!(
        cache.key_usage().shaped_payload_bytes,
        unique_shape_bytes + layout_bytes
    );
    cache.begin_frame(Profile::Workspace);
    cache.begin_frame(Profile::Workspace);
    assert_eq!(cache.key_usage().shaped_payload_bytes, 0);
}

#[test]
fn retained_payload_pressure_retires_oldest_and_reconstructs_exactly() {
    let mut fonts = crate::load_datum_fonts();
    let mut cache = TextBufferCache::default();
    cache.begin_frame(Profile::Workspace);
    let old = run();
    cache.indices(&mut fonts, &[old], 1280, 800);
    cache.begin_frame(Profile::Workspace);
    let mut recent = run();
    recent.text = "Newest shaped payload".into();
    cache.indices(&mut fonts, &[recent.clone()], 1280, 800);
    let original: Vec<_> = cache.entries[1]
        .buffer
        .layout_runs()
        .map(|row| format!("{:?}", row.glyphs))
        .collect();
    let before = cache.retained_payload_bytes();
    cache.trim_payload_to(before - 1);
    assert_eq!(cache.entries.len(), 1);
    assert_eq!(cache.entries[0].key.text, recent.text);
    assert!(cache.retained_payload_bytes() < before);
    // A limit smaller than any entry bypasses retention, never visible content.
    cache.trim_payload_to(std::mem::size_of::<TextBufferCache>());
    assert!(cache.entries.is_empty());
    assert_eq!(cache.lookup.capacity(), 0);
    let (_, stats) = cache.indices(&mut fonts, &[recent], 1280, 800);
    assert_eq!(stats.misses, 1);
    let reconstructed: Vec<_> = cache.entries[0]
        .buffer
        .layout_runs()
        .map(|row| format!("{:?}", row.glyphs))
        .collect();
    assert_eq!(original, reconstructed);
}

#[test]
fn unchanged_finished_frame_preserves_shaping_and_revision() {
    let mut fonts = crate::load_datum_fonts();
    let mut cache = TextBufferCache::default();
    cache.begin_frame(Profile::Workspace);
    cache.indices(&mut fonts, &[run()], 1280, 800);
    cache.finish_frame();
    let revision = cache.revision;
    let shape = cache.entries[0].buffer.shape_storage();
    cache.begin_frame(Profile::Workspace);
    cache.indices(&mut fonts, &[run()], 1280, 800);
    cache.finish_frame();
    assert_eq!(cache.revision, revision);
    assert_eq!(cache.retained_revision, Some(revision));
    assert_eq!(cache.entries[0].buffer.shape_storage(), shape);
}

#[test]
fn finished_frame_applies_eight_mib_ceiling_to_owned_capacity() {
    let mut fonts = crate::load_datum_fonts();
    let mut cache = TextBufferCache::default();
    cache.begin_frame(Profile::Workspace);
    cache.indices(&mut fonts, &[run()], 1280, 800);
    // A short live key may own capacity from a previous larger allocation.
    cache.entries[0].key.text.reserve(8 * 1024 * 1024);
    assert!(cache.retained_payload_bytes() > 8 * 1024 * 1024);
    assert!(
        !cache.entries[0]
            .buffer
            .layout_runs()
            .collect::<Vec<_>>()
            .is_empty()
    );
    let revision = cache.revision;
    cache.finish_frame();
    assert!(cache.retained_payload_bytes() <= 8 * 1024 * 1024);
    assert!(cache.entries.is_empty());
    assert_ne!(cache.revision, revision);
    assert_eq!(cache.entries.capacity(), 0);
    assert_eq!(cache.lookup.capacity(), 0);
}

#[test]
fn process_retention_counts_multiple_live_caches_and_releases_closed_owners() {
    let mut fonts = crate::load_datum_fonts();
    let mut caches: Vec<_> = (0..5).map(|_| TextBufferCache::default()).collect();
    let ids: Vec<_> = caches.iter().map(|cache| cache.owner.id()).collect();
    for cache in &mut caches {
        cache.begin_frame(Profile::Workspace);
        cache.indices(&mut fonts, &[run()], 1280, 800);
        cache.entries[0].key.text.reserve(7 * 1024 * 1024);
        cache.revision += 1;
        cache.publish_usage();
    }
    let ours = || {
        crate::Renderer::text_cache_process_usage()
            .into_iter()
            .filter(|owner| ids.contains(&owner.owner_id))
            .collect::<Vec<_>>()
    };
    assert!(ours().iter().map(|owner| owner.bytes).sum::<usize>() > 32 * 1024 * 1024);
    assert!(ours().iter().all(|owner| owner.preparing));
    for cache in &mut caches {
        cache.finish_frame();
    }
    assert!(ours().iter().map(|owner| owner.bytes).sum::<usize>() <= 32 * 1024 * 1024);
    assert!(
        ours()
            .iter()
            .all(|owner| !owner.preparing && !owner.retention_overflow)
    );
    assert!(caches.iter().any(|cache| cache.entries.is_empty()));
    for (cache, owner) in caches.iter().zip(ids.iter()) {
        let report = ours()
            .into_iter()
            .find(|record| record.owner_id == *owner)
            .unwrap();
        assert_eq!(report.bytes, cache.retained_payload_bytes());
    }
    drop(caches);
    assert!(ours().is_empty());
}

#[path = "text_buffer_heap_tests.rs"]
mod heap_tests;
