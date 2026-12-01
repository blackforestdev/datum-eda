//! Existing layer-type rendering policy, with visible unresolved copper.
//! UnresolvedCopper is a painter bucket, never a front/back source identity.
use datum_gui_protocol::{BoardLayerRole, SceneLayer, board_layer_role};

pub(super) fn layer_role(layer_id: &str, layers: &[SceneLayer]) -> BoardLayerRole {
    if let Some(layer) = layers.iter().find(|layer| layer.layer_id == layer_id) {
        return board_layer_role(layer);
    }
    // Older callers can supply a canonical KiCad label with no scene table.
    use BoardLayerRole::*;
    match layer_id {
        "F.Cu" => FrontCopper,
        "B.Cu" => BackCopper,
        name if name.ends_with(".Cu") => InnerCopper,
        "F.Paste" => FrontPaste,
        "B.Paste" => BackPaste,
        "F.Mask" => FrontMask,
        "B.Mask" => BackMask,
        "F.SilkS" | "F.Silkscreen" => FrontSilkscreen,
        "B.SilkS" | "B.Silkscreen" => BackSilkscreen,
        "Edge.Cuts" => BoardOutline,
        name if eda_engine::board::ArtworkFunction::from_stackup_name(name).is_some() => Mechanical,
        _ => Other,
    }
}

pub(super) fn render_stage_for_layer(layer_id: &str, layers: &[SceneLayer]) -> RenderStage {
    use BoardLayerRole as R;
    match layer_role(layer_id, layers) {
        R::FrontCopper => RenderStage::TopCopper,
        R::BackCopper => RenderStage::BottomCopper,
        R::InnerCopper => RenderStage::InnerCopper,
        R::UnresolvedCopper => RenderStage::UnresolvedCopper,
        R::FrontPaste => RenderStage::TopPaste,
        R::BackPaste => RenderStage::BottomPaste,
        R::FrontMask => RenderStage::TopMask,
        R::BackMask => RenderStage::BottomMask,
        R::FrontSilkscreen => RenderStage::TopSilk,
        R::BackSilkscreen => RenderStage::BottomSilk,
        R::BoardOutline => RenderStage::Edge,
        R::Mechanical => RenderStage::Mechanical,
        // An unspecified process face does not grant top or bottom membership.
        R::Mask | R::Paste | R::Silkscreen => RenderStage::Other,
        R::Other => {
            let name = layers
                .iter()
                .find(|layer| layer.layer_id == layer_id)
                .map_or(layer_id, |layer| layer.name.as_str());
            if name.starts_with("Schematic.") {
                RenderStage::TopSilk
            } else {
                RenderStage::Other
            }
        }
    }
}

#[path = "render_stage.rs"]
mod render_stage;
pub(super) use render_stage::{POST_COPPER_STAGES, RenderStage, render_stage_priority};

pub(super) fn scene_layer_stack_priority(
    layer_id: &str,
    scene_layers: &[datum_gui_protocol::SceneLayer],
) -> u32 {
    render_stage_priority(render_stage_for_layer(layer_id, scene_layers))
}

pub(super) fn graphic_render_stage(
    layer_id: Option<&str>,
    scene_layers: &[datum_gui_protocol::SceneLayer],
    default_stage: RenderStage,
) -> RenderStage {
    layer_id
        .map(|id| render_stage_for_layer(id, scene_layers))
        .unwrap_or(default_stage)
}

pub(super) fn copper_pass_priority_for_layer(
    layer_id: &str,
    scene_layers: &[datum_gui_protocol::SceneLayer],
) -> Option<u32> {
    match render_stage_for_layer(layer_id, scene_layers) {
        RenderStage::BottomCopper => Some(0),
        RenderStage::InnerCopper | RenderStage::UnresolvedCopper => Some(1),
        RenderStage::TopCopper => Some(2),
        _ => None,
    }
}

#[cfg(test)]
#[path = "layer_stages_tests.rs"]
mod tests;
