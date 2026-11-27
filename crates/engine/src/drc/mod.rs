use crate::board::Board;
use crate::rules::ast::RuleType;
use crate::schematic::{CheckDomain, CheckWaiver, WaiverTarget};

mod board_edge;
mod courtyard_contact;
mod footprint_rule_area;
pub use board_edge::check_pads as component_edge_warnings;
mod checks;
mod fingerprint;
mod native_process;
mod nominal_connectivity;
mod source_courtyard;
mod types;
mod zone_fill_projection;
use fingerprint::attach_drc_violation_fingerprints;
pub(crate) use fingerprint::drc_violation_fingerprint;
pub use types::{DrcLocation, DrcReport, DrcSeverity, DrcSummary, DrcViolation};
pub use zone_fill_projection::{
    run_with_current_zone_fills_and_waivers, run_with_zone_fills, run_with_zone_fills_and_waivers,
};

pub fn run(board: &Board, selected_rules: &[RuleType]) -> DrcReport {
    run_with_waivers(board, selected_rules, &[])
}

pub fn run_with_waivers(
    board: &Board,
    selected_rules: &[RuleType],
    waivers: &[CheckWaiver],
) -> DrcReport {
    run_with_clearance_override(board, selected_rules, waivers, None)
}

fn run_with_clearance_override(
    board: &Board,
    selected_rules: &[RuleType],
    waivers: &[CheckWaiver],
    clearance: Option<Vec<DrcViolation>>,
) -> DrcReport {
    run_with_nominal_overrides(board, selected_rules, waivers, clearance, None)
}

fn run_with_nominal_overrides(
    board: &Board,
    selected_rules: &[RuleType],
    waivers: &[CheckWaiver],
    clearance: Option<Vec<DrcViolation>>,
    connectivity: Option<Vec<DrcViolation>>,
) -> DrcReport {
    run_with_nominal_and_process_overrides(
        board,
        selected_rules,
        waivers,
        clearance,
        connectivity,
        NativeChecks::default(),
    )
}

#[derive(Default)]
struct NativeChecks {
    process: Option<Vec<DrcViolation>>,
    width: Option<Vec<DrcViolation>>,
    courtyard: Option<Vec<DrcViolation>>,
    restrictions: Option<Vec<DrcViolation>>,
}

fn run_with_nominal_and_process_overrides(
    board: &Board,
    selected_rules: &[RuleType],
    waivers: &[CheckWaiver],
    clearance: Option<Vec<DrcViolation>>,
    connectivity: Option<Vec<DrcViolation>>,
    checks: NativeChecks,
) -> DrcReport {
    let NativeChecks {
        process,
        width,
        courtyard,
        restrictions,
    } = checks;
    let run_all = selected_rules.is_empty();
    let mut violations = Vec::new();
    let mut unsupported_rules = Vec::new();
    for rule in selected_rules {
        if !matches!(
            rule,
            RuleType::BoardEdge
                | RuleType::Connectivity
                | RuleType::ClearanceCopper
                | RuleType::TrackWidth
                | RuleType::ViaHole
                | RuleType::ViaAnnularRing
                | RuleType::SilkClearance
                | RuleType::ProcessAperture
        ) && !(matches!(rule, RuleType::CourtyardBoundary | RuleType::SourceArtwork)
            && courtyard.is_some())
            && !(rule == &RuleType::FootprintRestriction && restrictions.is_some())
            && !unsupported_rules.contains(rule)
        {
            unsupported_rules.push(rule.clone());
        }
    }

    if run_all || selected_rules.contains(&RuleType::Connectivity) {
        violations.extend(connectivity.unwrap_or_else(|| checks::run_connectivity_checks(board)));
    }
    if run_all || selected_rules.contains(&RuleType::ClearanceCopper) {
        violations.extend(clearance.unwrap_or_else(|| checks::run_clearance_checks(board)));
    }
    if run_all || selected_rules.contains(&RuleType::TrackWidth) {
        violations.extend(width.unwrap_or_else(|| checks::run_track_width_checks(board)));
    }
    if run_all || selected_rules.contains(&RuleType::ViaHole) {
        violations.extend(checks::run_via_hole_checks(board));
    }
    if run_all || selected_rules.contains(&RuleType::ViaAnnularRing) {
        violations.extend(checks::run_via_annular_checks(board));
    }
    if run_all || selected_rules.contains(&RuleType::SilkClearance) {
        violations.extend(checks::run_silk_clearance_checks(board));
    }
    if run_all || selected_rules.contains(&RuleType::ProcessAperture) {
        violations.extend(process.unwrap_or_else(|| checks::run_process_aperture_checks(board)));
    }

    if run_all || selected_rules.contains(&RuleType::BoardEdge) {
        violations.extend(board_edge::check(board));
    }
    if let Some(v) = restrictions {
        violations.extend(v);
    }
    let courtyard = courtyard.map(|findings| {
        findings
            .into_iter()
            .filter(|f| run_all || selected_rules.contains(&f.rule_type))
            .collect::<Vec<_>>()
    });
    let unresolved_courtyard = courtyard
        .as_ref()
        .is_some_and(|findings| !findings.is_empty());
    if let Some(findings) = courtyard {
        violations.extend(findings);
    }
    violations.sort_by(|a, b| {
        a.code
            .cmp(&b.code)
            .then_with(|| a.message.cmp(&b.message))
            .then_with(|| a.objects.cmp(&b.objects))
            .then_with(|| a.id.cmp(&b.id))
    });

    let mut summary = DrcSummary {
        errors: 0,
        warnings: 0,
        waived: 0,
    };
    attach_drc_violation_fingerprints(&mut violations);
    apply_waivers(&mut violations, waivers);
    for violation in &violations {
        if violation.waived {
            summary.waived += 1;
            continue;
        }
        match violation.severity {
            DrcSeverity::Error => summary.errors += 1,
            DrcSeverity::Warning => summary.warnings += 1,
        }
    }

    DrcReport {
        passed: summary.errors == 0 && unsupported_rules.is_empty() && !unresolved_courtyard,
        unsupported_rules,
        violations,
        summary,
    }
}

fn apply_waivers(violations: &mut [DrcViolation], waivers: &[CheckWaiver]) {
    for violation in violations {
        violation.waived = waivers
            .iter()
            .any(|waiver| waiver_matches(waiver, violation));
    }
}

fn waiver_matches(waiver: &CheckWaiver, violation: &DrcViolation) -> bool {
    if !matches!(waiver.domain, CheckDomain::DRC) {
        return false;
    }

    match &waiver.target {
        WaiverTarget::Object(uuid) => violation.objects.contains(uuid),
        WaiverTarget::RuleObject { rule, object } => {
            *rule == violation.code && violation.objects.contains(object)
        }
        WaiverTarget::RuleObjects { rule, objects } => {
            if *rule != violation.code {
                return false;
            }
            let mut actual = violation.objects.clone();
            actual.sort();
            let mut expected = objects.clone();
            expected.sort();
            actual == expected
        }
        WaiverTarget::Fingerprint(fingerprint) => {
            fingerprint == &drc_violation_fingerprint(violation)
        }
    }
}

#[cfg(test)]
mod tests {
    #[path = "nominal_arc_clearance.rs"]
    mod nominal_arc_clearance;
    #[path = "support.rs"]
    mod support;
    use support::empty_board;

    #[path = "mod_tests_connectivity_and_clearance.rs"]
    mod connectivity_and_clearance;

    mod board_edge_lifecycle;
    #[path = "track_width_rules.rs"]
    mod track_width_rules;

    #[path = "mod_tests_dimensions_and_silk.rs"]
    mod dimensions_and_silk;

    #[path = "mod_tests_waivers.rs"]
    mod waivers;

    #[path = "mod_tests_zone_fill_projection.rs"]
    mod zone_fill_projection;
}
