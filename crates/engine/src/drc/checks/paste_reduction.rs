use super::{DrcViolation, PlacedPad, pad_process_aperture_violation};
use crate::board::PadExpansionSetup;

pub(super) fn check(pad: &PlacedPad, rule: &PadExpansionSetup) -> Option<DrcViolation> {
    if matches!(pad.shape, crate::board::PadShape::Polygon(_))
        && !pad.paste_layers.is_empty()
        && (rule.pad_to_paste_clearance_nm != 0 || rule.pad_to_paste_ratio_ppm != 0)
    {
        let mut finding = pad_process_aperture_violation(
            pad,
            "polygon_paste_rule_unresolved",
            format!(
                "pad {} has a polygon stencil contour; this dimensional paste rule requires a qualified polygon process comparison",
                pad.name
            ),
        );
        finding.severity = super::DrcSeverity::Warning;
        return Some(finding);
    }
    let deficient = pad.deficient_paste_dimension(rule)?;
    let missing = pad.solder_paste_margin_nm == 0 && pad.solder_paste_margin_ratio_ppm == 0;
    Some(pad_process_aperture_violation(
        pad,
        if missing {
            "pad_paste_reduction_missing"
        } else {
            "pad_paste_reduction_below_rule"
        },
        format!(
            "pad {} paste opening on its {} nm copper dimension exceeds the selected rule ({} nm per edge, {} ppm of pad size)",
            pad.name, deficient, rule.pad_to_paste_clearance_nm, rule.pad_to_paste_ratio_ppm
        ),
    ))
}
