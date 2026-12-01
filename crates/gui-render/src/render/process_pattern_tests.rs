use super::*;

fn contains(quad: &Quad, (x, y): Point) -> bool {
    let mut positive = false;
    let mut negative = false;
    for ((ax, ay), (bx, by)) in edges(&quad.points) {
        let side = (bx - ax) * (y - ay) - (by - ay) * (x - ax);
        positive |= side > 0.;
        negative |= side < 0.;
    }
    positive != negative
}

#[test]
fn mask_dashes_follow_curved_segments_and_leave_copper_visible() {
    let ring = ellipse_points((0., 0.), 2_000_000., 2_000_000., 0., 64);
    let mut quads = Vec::new();
    paint_process_outline(&mut quads, &ring, PadProcessLayerKind::Mask, [1., 0., 0.]);
    assert!(!quads.iter().any(|q| contains(q, (0., 0.))));
    let painted = (0..360)
        .filter(|i| {
            let angle = (*i as f32).to_radians();
            quads
                .iter()
                .any(|q| contains(q, (1_000_000. * angle.cos(), 1_000_000. * angle.sin())))
        })
        .count();
    assert!(
        (180..260).contains(&painted),
        "sampled {painted}/360 points on the boundary"
    );
}

#[test]
fn diagonal_paste_hatch_is_clipped_to_concave_land() {
    let ring = [
        (0., 0.),
        (120., 0.),
        (120., 100.),
        (80., 100.),
        (80., 40.),
        (40., 40.),
        (40., 100.),
        (0., 100.),
    ];
    let mut quads = Vec::new();
    paint_hatch(
        &mut quads,
        &ring,
        (0., 0.),
        2. * 9600. / 560.,
        560.,
        [0.2; 3],
    );
    let (mut ink, mut clear) = (0, 0);
    for y in 0..100 {
        for x in 0..120 {
            let point = (x as f32 + 0.25, y as f32 + 0.25);
            let filled = quads.iter().any(|q| contains(q, point));
            if (40..80).contains(&x) && y >= 40 {
                assert!(!filled, "stencil notch contains ink at {point:?}");
            } else if filled {
                ink += 1;
            } else {
                clear += 1;
            }
        }
    }
    assert!(
        ink > 1500 && clear > 7500,
        "paste {ink}, exposed background {clear}"
    );
    assert!(quads.iter().all(|q| {
        let [a, b, c, d] = q.points;
        (a.0 + a.1 - b.0 - b.1).abs() < 0.001 && (c.0 + c.1 - d.0 - d.1).abs() < 0.001
    }));
}

#[test]
fn pcb_process_strokes_follow_library_study_proportions() {
    let mut quads = Vec::new();
    paint_process_outline(
        &mut quads,
        &[(0., 0.), (90., 0.), (90., 40.), (0., 40.)],
        PadProcessLayerKind::Mask,
        [1.; 3],
    );
    let first = quads[0].points;
    assert!(((first[1].0 - first[0].0) - 6.).abs() < 0.15);
    assert!(((first[0].1 - first[3].1).abs() - 2.).abs() < 0.05);
    assert!((quads[1].points[0].0 - first[1].0 - 3.).abs() < 0.1);

    quads.clear();
    paint_process_outline(
        &mut quads,
        &[(0., 0.), (80., 0.), (80., 30.), (0., 30.)],
        PadProcessLayerKind::Paste,
        [1.; 3],
    );
    let ink = |x, y| quads.iter().any(|q| contains(q, (x, y)));
    // The horizontal cut crosses one hatch every 6 * sqrt(2) units.
    let mut starts = Vec::new();
    let mut ends = Vec::new();
    for i in 21..780 {
        let x = i as f32 / 10.;
        if ink(x, 14.5) != ink(x - 0.1, 14.5) {
            if ink(x, 14.5) {
                starts.push(x);
            } else {
                ends.push(x);
            }
        }
    }
    assert!(starts.len() >= 8 && ends.len() >= 8);
    assert!(
        starts
            .windows(2)
            .all(|pair| (8.3..8.7).contains(&(pair[1] - pair[0])))
    );
    for x in starts.into_iter().filter(|&x| x < 74.) {
        let end = ends.iter().copied().find(|&end| end > x).unwrap();
        assert!((1.2..1.6).contains(&(end - x)));
    }
    for x in 1..80 {
        assert!(ink(x as f32, 0.25) && ink(x as f32, 29.75));
    }
}

#[test]
fn paste_perimeter_traces_concave_edges_inside_the_aperture() {
    let ring = [
        (0., 0.),
        (120., 0.),
        (120., 100.),
        (80., 100.),
        (80., 40.),
        (40., 40.),
        (40., 100.),
        (0., 100.),
    ];
    let mut quads = Vec::new();
    paint_process_outline(&mut quads, &ring, PadProcessLayerKind::Paste, [1.; 3]);
    let ink = |x, y| quads.iter().any(|q| contains(q, (x, y)));
    for y in 41..100 {
        assert!(ink(39.75, y as f32) && ink(80.25, y as f32));
        assert!(!ink(40.25, y as f32) && !ink(79.75, y as f32));
    }
    for x in 41..80 {
        assert!(ink(x as f32, 39.75));
        assert!(!ink(x as f32, 40.25));
    }
}
