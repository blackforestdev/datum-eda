//! Keep route facts, anchors and per-layer action geometry on the displayed basis.
use super::*;
use eda_engine::board::route_proposal as route;

pub(super) fn from_model(
    request: &LiveReviewRequest,
    model: &DesignModel,
) -> Result<RouteProposalReviewPayload> {
    let net = request
        .net_uuid
        .as_deref()
        .context("live route review requires a net UUID")?
        .parse()?;
    let from = request
        .from_anchor_pad_uuid
        .as_deref()
        .context("live route review requires a from-anchor pad UUID")?
        .parse()?;
    let to = request
        .to_anchor_pad_uuid
        .as_deref()
        .context("live route review requires a to-anchor pad UUID")?
        .parse()?;
    let profile_name = request.profile.as_deref().unwrap_or("default");
    let profile = route::accepted_route_strategy_profiles()
        .into_iter()
        .find(|profile| route::profile_name(*profile) == profile_name)
        .with_context(|| format!("Unknown route selection profile {profile_name}"))?;
    let (selection, actions) = route::review_model_route(model, net, from, to, profile)?;
    let mut review = empty_route_review_payload(request);
    review.producer_revision = Some(model.model_revision.0.clone());
    review.project_uuid = Some(model.project.project_id.to_string());
    review.project_name = Some(model.project.name.clone());
    review.selection_profile = Some(profile_name.into());
    review.selection_rule = Some(selection.selection_rule);
    let Some(first) = actions.first() else {
        review.explanation = "No selectable route under the displayed Project constraints".into();
        return Ok(review);
    };
    review.status = "deterministic_route_proposal_ready".into();
    review.review_source = "selected_route_proposal".into();
    review.explanation = format!(
        "reviewing the currently selected deterministic route proposal chosen by profile {profile_name}"
    );
    review.selected_candidate = selection.selected_candidate;
    review.selected_policy = selection.selected_policy;
    review.contract = first.contract.clone();
    review.actions = actions.len();
    review.draw_track_actions = actions
        .iter()
        .filter(|action| action.proposal_action == "draw_track")
        .count();
    review.selected_path_bend_count = first.selected_path_bend_count;
    review.selected_path_point_count = first.selected_path_point_count;
    review.selected_path_segment_count = first.selected_path_segment_count;
    review.segment_evidence = route::orthogonal_graph_route_proposal_segment_facts(&actions)
        .unwrap_or_default()
        .into_iter()
        .map(|facts| RouteProposalSegmentEvidence {
            layer_segment_index: facts.layer_segment_index,
            layer_segment_count: facts.layer_segment_count,
            layer: facts.layer,
            bend_count: facts.bend_count,
            point_count: facts.point_count,
            track_action_count: facts.track_action_count,
        })
        .collect();
    review.proposal_actions = serde_json::from_value(serde_json::to_value(actions)?)?;
    Ok(review)
}

pub(super) fn artifact_matches(review: &RouteProposalReviewPayload, model: &DesignModel) -> bool {
    review
        .project_uuid
        .as_deref()
        .and_then(|id| id.parse().ok())
        == Some(model.project.project_id)
        && review.producer_revision.as_ref() == Some(&model.model_revision.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use eda_engine::{
        api::native_write::{WriteProvenance, build_batch},
        substrate::{CommitSource, Operation, SourceShardKind, WorkingDesign},
    };
    use uuid::Uuid;

    #[test]
    fn route_review_tracks_unsaved_removal_of_authored_copper() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../test-harness/testdata/quality/route_strategy_curated_baseline_v1/profile-divergence-authored-copper");
        let root = std::env::temp_dir().join(format!("datum-route-review-{}", Uuid::new_v4()));
        for path in [
            "project.json",
            "board/board.json",
            "rules/rules.json",
            "schematic/schematic.json",
        ] {
            let destination = root.join(path);
            std::fs::create_dir_all(destination.parent().unwrap()).unwrap();
            std::fs::copy(fixture.join(path), destination).unwrap();
        }
        let request = LiveReviewRequest {
            project_root: root.clone(),
            board_file: None,
            kicad_board_source: None,
            artifact_path: None,
            net_uuid: Some(Uuid::from_u128(0xc280).to_string()),
            from_anchor_pad_uuid: Some(Uuid::from_u128(0xc284).to_string()),
            to_anchor_pad_uuid: Some(Uuid::from_u128(0xc285).to_string()),
            profile: Some("authored-copper-priority".into()),
        };
        let mut design = WorkingDesign::open(&root).unwrap();
        let saved = from_model(&request, design.model()).unwrap();
        let track_id = Uuid::from_u128(0xc286);
        let board = design
            .model()
            .materialized_source_shard_value(SourceShardKind::BoardRoot)
            .unwrap();
        let batch = build_batch(
            design.model(),
            WriteProvenance::new("designer", CommitSource::Manual, "Remove authored route"),
            vec![Operation::DeleteBoardTrack {
                track_id,
                track: board["tracks"][track_id.to_string()].clone(),
            }],
        )
        .unwrap();
        design.edit(batch).unwrap();
        let projected = from_model(&request, design.model()).unwrap();
        assert_ne!(projected.selected_candidate, saved.selected_candidate);
        assert_ne!(projected.proposal_actions, saved.proposal_actions);
        assert!(!artifact_matches(&saved, design.model()));
        assert!(artifact_matches(&projected, design.model()));
        assert_eq!(
            from_model(&request, &ProjectResolver::new(&root).resolve().unwrap()).unwrap(),
            saved
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}
