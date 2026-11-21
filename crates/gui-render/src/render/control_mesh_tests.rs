//! Shared control mesh identity, bounds, contour and reuse regressions.
use super::*;

fn key(n: u32) -> Key {
    Key {
        kind: MeshKind::RoundedRect,
        dimensions: [n, 1],
        radius: 2,
        border: 3,
        dpi: 4,
        contour_revision: 1,
        segments: 4,
        style_generation: 0,
        offset: 0,
    }
}

#[test]
fn ellipse_meshes_preserve_uncached_vertices_and_reuse_across_placement_and_color() {
    let mut cache = ControlMeshCache::default();
    for (width, height) in [(6.0, 6.0), (10.0, 10.0), (14.0, 14.0), (31.25, 12.75)] {
        let builds = cache.builds;
        for (x, y, color) in [
            (0.0, 0.0, [0.2; 3]),
            (228.25, 54.75, [0.8; 3]),
            (-10.125, 700.5, [0.5; 3]),
        ] {
            let rect = RectPx {
                x,
                y,
                width,
                height,
            };
            let mut expected = Vec::new();
            push_projected_ellipse(&mut expected, rect, color, 16);
            let mut actual = Vec::new();
            ControlPainter::new(&mut actual, &mut cache, 1.5).ellipse_fill(rect, color, 16);
            assert_eq!(actual, expected, "cached contour changes at {rect:?}");
            assert_eq!(cache.builds, builds + 1, "placement/color must stay live");
        }
    }
    let mut output = Vec::new();
    let builds = cache.builds;
    ControlPainter::new(&mut output, &mut cache, 1.5).ellipse_fill(
        RectPx {
            x: 0.0,
            y: 0.0,
            width: 0.5,
            height: 14.0,
        },
        [1.0; 3],
        16,
    );
    assert!(output.is_empty());
    assert_eq!(cache.builds, builds);

    let mut cache = ControlMeshCache::default();
    for x in [20.0, 20.25, 400.0] {
        crate::global_preferences_primitives::draw_search_icon(
            x,
            40.5,
            &mut ControlPainter::new(&mut output, &mut cache, 1.0),
        );
        assert_eq!(cache.builds, 2, "production search rings must remain warm");
    }
}

#[test]
fn convex_ellipse_retains_the_existing_perimeter_fan() {
    let mut cache = ControlMeshCache::default();
    for (x, y) in [(20.0, 30.0), (700.25, 41.75), (-10.5, 12.25)] {
        let rect = RectPx {
            x,
            y,
            width: 7.0,
            height: 7.0,
        };
        let mut expected = Vec::new();
        let points = ellipse_points((x + 3.5, y + 3.5), 7.0, 7.0, 0.0, 20);
        push_convex_polygon_fill(&mut expected, &points, [0.3; 3]);
        let mut actual = Vec::new();
        ControlPainter::new(&mut actual, &mut cache, 1.0).convex_ellipse_fill(rect, [0.3; 3], 24);
        assert_eq!(actual, expected);
        assert_eq!(cache.builds, 1, "translated indicator must stay warm");
    }
}

#[test]
fn control_mesh_keys_bounds_and_lru_are_complete() {
    let mut cache = ControlMeshCache::default();
    let mesh = || vec![[(0.0, 0.0); 4]; 3].into_boxed_slice();
    for field in 0..9 {
        let mut changed = key(0);
        match field {
            0 => changed.dimensions[0] += 1,
            1 => changed.dimensions[1] += 1,
            2 => changed.radius += 1,
            3 => changed.border += 1,
            4 => changed.dpi += 1,
            5 => changed.contour_revision += 1,
            6 => changed.segments += 1,
            7 => changed.style_generation += 1,
            _ => changed.kind = MeshKind::Ellipse,
        }
        cache.with_mesh(changed, 3, mesh, |_| {});
        cache.with_mesh(changed, 3, || panic!("warm mesh rebuilt"), |_| {});
    }
    assert_eq!(cache.builds, 9);
    cache = ControlMeshCache::default();
    for n in 0..MAX_ENTRIES as u32 {
        cache.with_mesh(key(n), 3, mesh, |_| {});
    }
    cache.with_mesh(key(0), 3, || panic!("retained mesh absent"), |_| {});
    cache.with_mesh(key(MAX_ENTRIES as u32), 3, mesh, |_| {});
    assert_eq!(cache.entries.len(), MAX_ENTRIES);
    assert!(cache.entries.iter().any(|entry| entry.key == key(0)));
    assert!(!cache.entries.iter().any(|entry| entry.key == key(1)));
    assert_eq!(
        cache.payload_bytes,
        MAX_ENTRIES * capacity_bytes::<[(f32, f32); 4]>(3)
    );
    eprintln!(
        "control cache entries={} payload_bytes={} key_bytes={} entry_storage_bytes={}",
        cache.entries.len(),
        cache.payload_bytes,
        cache.entries.len() * std::mem::size_of::<Key>(),
        cache.entries.capacity() * std::mem::size_of::<Entry>()
    );
    let bytes = cache.payload_bytes;
    cache.with_mesh(
        key(999),
        MAX_CPU_BYTES / 32 + 1,
        || vec![[(0.0, 0.0); 4]; MAX_CPU_BYTES / 32 + 1].into_boxed_slice(),
        |mesh| assert!(std::mem::size_of_val(mesh) > MAX_CPU_BYTES),
    );
    assert_eq!(cache.payload_bytes, bytes);
    assert!(!cache.entries.iter().any(|entry| entry.key == key(999)));
    // Exercise byte eviction before the entry cap with admitted-sized meshes.
    cache = ControlMeshCache::default();
    for n in 0..5 {
        cache.with_mesh(
            key(n),
            MAX_CPU_BYTES / 64,
            || vec![[(0.0, 0.0); 4]; MAX_CPU_BYTES / 64].into_boxed_slice(),
            |_| {},
        );
        assert!(cache.retained_cpu_bytes() <= MAX_CPU_BYTES);
        assert_eq!(cache.entries.len(), 1);
        assert!(
            cache.build_live_bytes <= MAX_CPU_BYTES,
            "old payload must retire before constructing the next cacheable mesh"
        );
    }
    assert_eq!(
        cache.payload_bytes,
        capacity_bytes::<[(f32, f32); 4]>(MAX_CPU_BYTES / 64)
    );
    assert!(cache.retained_cpu_bytes() > cache.payload_bytes);
}

#[test]
fn placement_and_color_reuse_control_mesh_but_geometry_and_dpi_miss() {
    let mut cache = ControlMeshCache::default();
    let mut output = Vec::new();
    let rect = RectPx {
        x: 20.25,
        y: 30.5,
        width: 140.0,
        height: 28.0,
    };
    ControlPainter::new(&mut output, &mut cache, 1.0).rounded_fill(rect, [0.2; 3], 4.0, 1.0);
    let original = output.clone();
    output.clear();
    ControlPainter::new(&mut output, &mut cache, 1.0).rounded_fill(
        RectPx {
            x: rect.x + 10.0,
            y: rect.y + 20.0,
            ..rect
        },
        [0.7; 3],
        4.0,
        1.0,
    );
    assert_eq!(cache.builds, 1);
    assert_eq!(output.len(), original.len());
    assert!(output.iter().all(|quad| quad.color == [0.7; 3]));
    for (width, height, radius, border, dpi) in [
        (141.0, 28.0, 4.0, 1.0, 1.0),
        (140.0, 29.0, 4.0, 1.0, 1.0),
        (140.0, 28.0, 5.0, 1.0, 1.0),
        (140.0, 28.0, 4.0, 2.0, 1.0),
        (140.0, 28.0, 4.0, 1.0, 1.5),
    ] {
        ControlPainter::new(&mut output, &mut cache, dpi).rounded_fill(
            RectPx {
                width,
                height,
                ..rect
            },
            [0.2; 3],
            radius,
            border,
        );
    }
    assert_eq!(cache.builds, 6);
}

#[test]
fn metadata_is_charged_before_admitting_a_payload_at_the_cpu_limit() {
    let mut cache = ControlMeshCache::default();
    let metadata = cache.retained_cpu_bytes();
    assert_eq!(metadata, std::mem::size_of::<ControlMeshCache>());
    assert_eq!(cache.entries.capacity(), 0);
    let mut consumed = false;
    cache.with_mesh(
        key(42),
        MAX_CPU_BYTES / 32,
        || vec![[(0.0, 0.0); 4]; MAX_CPU_BYTES / 32].into_boxed_slice(),
        |mesh| {
            consumed = true;
            assert_eq!(std::mem::size_of_val(mesh), MAX_CPU_BYTES);
        },
    );
    assert!(consumed, "uncacheable content must still paint");
    assert!(cache.entries.is_empty(), "payload alone fills the cap");
    assert_eq!(cache.retained_cpu_bytes(), metadata);
    assert_eq!(
        cache.entries.capacity(),
        0,
        "oversize bypass must not reserve slots"
    );
    for n in 0..512 {
        cache.with_mesh(key(n), 0, || Box::new([]), |_| {});
        assert!(cache.entries.capacity() <= MAX_ENTRIES);
        assert_eq!(
            cache.retained_cpu_bytes(),
            metadata + capacity_bytes::<Entry>(cache.entries.capacity())
        );
        if n == 0 {
            assert!(cache.entries.capacity() < MAX_ENTRIES);
        }
    }
    assert_eq!(cache.entries.len(), MAX_ENTRIES);
}

#[test]
fn entry_growth_evicts_payload_even_when_the_new_mesh_bypasses_retention() {
    let scope = crate::cpu_alloc::Scope::new("control-entry-growth");
    let bypass = crate::cpu_alloc::Scope::new("control-uncached-transient");
    scope.with(|| {
        let mut cache = ControlMeshCache {
            entries: VecDeque::with_capacity(1),
            ..Default::default()
        };
        let count = (MAX_CPU_BYTES
            - cache.retained_cpu_bytes()
            - crate::cpu_alloc::heap::tracking_bytes::<[(f32, f32); 4]>(1))
            / std::mem::size_of::<[(f32, f32); 4]>();
        let mesh = || vec![[(0.0, 0.0); 4]; count].into_boxed_slice();
        cache.with_mesh(key(1), count, mesh, |_| {});
        assert_eq!(cache.entries.len(), 1);
        assert!(cache.retained_cpu_bytes() <= MAX_CPU_BYTES);
        let mut painted = false;
        cache.with_mesh(key(2), count, || bypass.with(mesh), |_| painted = true);
        assert!(painted);
        assert!(cache.entries.capacity() > 1);
        assert!(cache.entries.is_empty());
        assert_eq!(cache.payload_bytes, 0);
        assert!(cache.retained_cpu_bytes() <= MAX_CPU_BYTES);
    });
    assert!(scope.usage().peak_payload_bytes <= MAX_CPU_BYTES as u64);
}

#[test]
fn complete_retained_cost_matches_actual_allocations_through_growth_and_eviction() {
    let scope = crate::cpu_alloc::Scope::new("control-mesh-owned-capacity-proof");
    let mut cache = ControlMeshCache::default();
    for n in 0..300 {
        scope.with(|| {
            cache.with_mesh(
                key(n),
                4096,
                || vec![[(0.0, 0.0); 4]; 4096].into_boxed_slice(),
                |mesh| assert_eq!(mesh.len(), 4096),
            )
        });
        let usage = scope.usage();
        assert_eq!(
            cache.retained_cpu_bytes() - std::mem::size_of::<ControlMeshCache>(),
            (usage.payload_bytes + usage.tracking_bytes) as usize
        );
        let reported = cache.usage();
        assert_eq!(reported.entries, cache.entries.len());
        assert_eq!(
            reported.total_bytes,
            std::mem::size_of::<ControlMeshCache>()
                + reported.entry_storage_bytes
                + reported.mesh_storage_bytes
        );
        assert!(reported.key_capacity_bytes <= reported.entry_storage_bytes);
        assert!(reported.entry_capacity <= MAX_ENTRIES);
        assert!(cache.retained_cpu_bytes() <= MAX_CPU_BYTES);
        assert!(cache.build_live_bytes <= MAX_CPU_BYTES);
    }
    let before = cache.retained_cpu_bytes();
    scope.with(|| cache.with_mesh(key(299), 4096, || panic!("warm mesh rebuilt"), |_| {}));
    assert_eq!(cache.retained_cpu_bytes(), before);
    drop(cache);
    assert_eq!(
        scope.usage().payload_bytes + scope.usage().tracking_bytes,
        0
    );
}

#[test]
fn focus_ring_is_a_band_outside_the_control_with_an_unpainted_gap() {
    // The owner's complaint was that the ring sits tight. These are the two
    // properties that make it breathe: the band starts a gap away from the
    // control edge, and nothing is painted between them.
    let mut cache = ControlMeshCache::default();
    let mut quads = Vec::new();
    let control = RectPx {
        x: 40.0,
        y: 20.0,
        width: 120.0,
        height: 28.0,
    };
    let (gap, weight, radius) = (2.0, 2.0, 5.0);
    ControlPainter::new(&mut quads, &mut cache, 1.0).ring(
        control,
        [1.0, 0.0, 0.0],
        radius,
        gap,
        weight,
    );
    assert!(!quads.is_empty(), "a focus ring must paint something");

    let xs: Vec<f32> = quads.iter().flat_map(|q| q.points.map(|p| p.0)).collect();
    let ys: Vec<f32> = quads.iter().flat_map(|q| q.points.map(|p| p.1)).collect();
    let min_x = xs.iter().copied().fold(f32::INFINITY, f32::min);
    let max_x = xs.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let min_y = ys.iter().copied().fold(f32::INFINITY, f32::min);
    let max_y = ys.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    // Outer edge sits gap+weight beyond the control on every side.
    assert!((min_x - (control.x - gap - weight)).abs() < 0.01);
    assert!((min_y - (control.y - gap - weight)).abs() < 0.01);
    assert!((max_x - (control.x + control.width + gap + weight)).abs() < 0.01);
    assert!((max_y - (control.y + control.height + gap + weight)).abs() < 0.01);

    // The control itself and the gap around it stay unpainted: no quad covers
    // the control's centre, and none reaches inside the inner contour along
    // the straight mid-height run.
    let centre = (
        control.x + control.width * 0.5,
        control.y + control.height * 0.5,
    );
    for quad in &quads {
        let inside = quad.points.iter().all(|p| p.0 <= centre.0)
            || quad.points.iter().all(|p| p.0 >= centre.0)
            || quad.points.iter().all(|p| p.1 <= centre.1)
            || quad.points.iter().all(|p| p.1 >= centre.1);
        assert!(inside, "no ring quad may cover the control centre");
    }
    let inner_left = control.x - gap;
    let crosses = quads.iter().any(|q| {
        q.points.iter().any(|p| p.0 > inner_left + 0.01)
            && q.points.iter().any(|p| (p.1 - centre.1).abs() < 0.01)
    });
    assert!(
        !crosses,
        "the band must not bleed into the gap at mid-height"
    );
}

#[test]
fn focus_ring_reuses_one_mesh_per_geometry_but_not_across_gaps() {
    // Two controls of the same size share a mesh across placement and colour.
    // A different gap builds its own, though note WHY: the gap grows the outer
    // rect, so the keys differ in `dimensions` regardless of the `offset`
    // field. This asserts the observable caching behaviour, not that `offset`
    // is what prevents a collision - it is not, and the key's own comment
    // says so.
    let mut cache = ControlMeshCache::default();
    let rect = RectPx {
        x: 0.0,
        y: 0.0,
        width: 80.0,
        height: 24.0,
    };
    let mut quads = Vec::new();
    ControlPainter::new(&mut quads, &mut cache, 1.0).ring(rect, [1.0, 0.0, 0.0], 5.0, 2.0, 2.0);
    let first = cache.builds;
    ControlPainter::new(&mut quads, &mut cache, 1.0).ring(
        RectPx {
            x: 300.0,
            y: 90.0,
            ..rect
        },
        [0.0, 1.0, 0.0],
        5.0,
        2.0,
        2.0,
    );
    assert_eq!(
        cache.builds, first,
        "placement and colour must reuse the mesh"
    );
    ControlPainter::new(&mut quads, &mut cache, 1.0).ring(rect, [1.0, 0.0, 0.0], 5.0, 6.0, 2.0);
    assert_eq!(
        cache.builds,
        first + 1,
        "a different gap must build its own mesh"
    );
}
