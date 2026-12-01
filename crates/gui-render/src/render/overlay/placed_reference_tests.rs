use super::*;

#[test]
fn pcb_reference_hit_envelope_uses_rendered_run_and_clips_strokes_to_its_pane() {
    let pane = RectPx {
        x: 40.,
        y: 0.,
        width: 100.,
        height: 90.,
    };
    let mut runs = Vec::new();
    draw_text_clipped(
        "R2",
        35.,
        55.,
        12.,
        [1.; 3],
        TextFace::Mono,
        pane,
        &mut runs,
    );
    let width = measured_text_run_width_px("R2", 12., TextFace::Mono).unwrap();
    let hit = bounds(&[], &runs, pane).unwrap();
    assert_eq!(hit.x, 40.);
    assert_eq!(hit.y, 55.);
    assert!((hit.width - (width - 5.)).abs() < 0.001);
    assert!(hit.contains(35. + width - 0.1, 62.));
    assert!(!hit.contains(35. + width + 1., 62.));
    let slab = RectPx {
        x: 130.,
        y: 80.,
        width: 40.,
        height: 25.,
    };
    assert_eq!(
        bounds(&[Quad::from_rect(slab, [1.; 3])], &[], pane),
        slab.intersect(pane)
    );
    assert!(bounds(&[], &[], pane).is_none());
}
