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
    paint_process_outline(&mut quads, &ring, PadProcessLayerKind::Paste, [0.2; 3]);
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
