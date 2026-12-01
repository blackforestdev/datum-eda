//! Display roles for declared PCB scene layers. The stackup kind owns the
//! material, and a recognized native or exchange name qualifies its side.
use crate::SceneLayer;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardLayerRole {
    FrontCopper,
    BackCopper,
    InnerCopper,
    UnresolvedCopper,
    FrontSilkscreen,
    BackSilkscreen,
    Silkscreen,
    FrontMask,
    BackMask,
    Mask,
    FrontPaste,
    BackPaste,
    Paste,
    BoardOutline,
    Mechanical,
    Other,
}

pub fn board_layer_role(layer: &SceneLayer) -> BoardLayerRole {
    declared_layer_role(&layer.name, &layer.kind)
}

pub(crate) fn declared_layer_role(name: &str, kind: &str) -> BoardLayerRole {
    use BoardLayerRole::*;
    let named = |aliases: &[&str]| aliases.iter().any(|alias| name.eq_ignore_ascii_case(alias));
    match kind {
        "copper" if named(&["Top Copper", "F.Cu"]) => FrontCopper,
        "copper" if named(&["Bottom Copper", "B.Cu"]) => BackCopper,
        "copper" if name.ends_with(".Cu") || numbered_inner(name) => InnerCopper,
        "copper" => UnresolvedCopper,
        "silkscreen" | "silk"
            if named(&["Top Silk", "Top Silkscreen", "F.SilkS", "F.Silkscreen"]) =>
        {
            FrontSilkscreen
        }
        "silkscreen" | "silk"
            if named(&[
                "Bottom Silk",
                "Bottom Silkscreen",
                "B.SilkS",
                "B.Silkscreen",
            ]) =>
        {
            BackSilkscreen
        }
        "silkscreen" | "silk" => Silkscreen,
        "mask" | "paste" => {
            use eda_engine::pool::{FootprintFace, process::named_process_face};
            match (kind, named_process_face(name, kind)) {
                ("mask", Some(FootprintFace::Front)) => FrontMask,
                ("mask", Some(FootprintFace::Back)) => BackMask,
                ("mask", None) => Mask,
                (_, Some(FootprintFace::Front)) => FrontPaste,
                (_, Some(FootprintFace::Back)) => BackPaste,
                (_, None) => Paste,
            }
        }
        "mechanical" | "edge" if named(&["Edge.Cuts"]) => BoardOutline,
        "mechanical" => Mechanical,
        _ => Other,
    }
}

fn numbered_inner(name: &str) -> bool {
    name.strip_prefix("Inner ")
        .and_then(|ordinal| ordinal.parse::<u32>().ok())
        .is_some_and(|ordinal| ordinal > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        ReviewWorkspaceState, load_fixture_workspace_state, scene_layers_from_native_stackup_value,
    };

    #[test]
    fn native_genesis_opens_every_listed_layer_and_mask_toggle_is_independent() {
        use BoardLayerRole::*;
        let board = serde_json::from_str(include_str!(
            "../../engine/testdata/native_write/genesis/board.json"
        ))
        .unwrap();
        let mut fixture = load_fixture_workspace_state();
        fixture.scene.layers = scene_layers_from_native_stackup_value(&board).unwrap();
        let roles = fixture
            .scene
            .layers
            .iter()
            .map(board_layer_role)
            .collect::<Vec<_>>();
        assert_eq!(
            roles,
            [
                FrontCopper,
                FrontMask,
                FrontSilkscreen,
                FrontPaste,
                Mechanical
            ]
        );
        assert_eq!(fixture.scene.layers[4].name, "Mechanical 41");
        // Stackup ordering and initial routing-layer selection are independent.
        fixture.scene.layers.rotate_right(1);
        let mut state = ReviewWorkspaceState::new(fixture.scene, fixture.review);
        assert_eq!(state.ui.filters.active_layer_id.as_deref(), Some("L1"));
        assert_eq!(state.ui.filters.layer_visibility.len(), 5);
        assert!(state.ui.filters.layer_visibility.values().all(|&v| v));
        assert!(state.toggle_layer_visibility("L2"));
        for (id, &shown) in &state.ui.filters.layer_visibility {
            assert_eq!(shown, id != "L2");
        }
        assert_eq!(state.ui.filters.active_layer_id.as_deref(), Some("L1"));
    }

    #[test]
    fn raw_kicad_board_opens_both_silks_and_all_listed_layers() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../engine/testdata/import/kicad/silk-clearance-demo.kicad_pcb");
        let (scene, _) = crate::load_scene_from_kicad_import(&path).unwrap();
        let roles = scene
            .layers
            .iter()
            .map(board_layer_role)
            .collect::<Vec<_>>();
        assert!(roles.contains(&BoardLayerRole::FrontSilkscreen));
        assert!(roles.contains(&BoardLayerRole::BackSilkscreen));
        let state = ReviewWorkspaceState::new(scene, load_fixture_workspace_state().review);
        assert!(
            state
                .ui
                .filters
                .layer_visibility
                .values()
                .all(|&visible| visible)
        );
    }

    #[test]
    fn pcb_role_uses_declared_kind_and_recognized_name_independently_of_id() {
        use BoardLayerRole::*;
        for (kind, name, expected) in [
            ("copper", "Bottom Copper", BackCopper),
            ("copper", "In2.Cu", InnerCopper),
            ("copper", "Inner 2", InnerCopper),
            ("copper", "Copper foil", UnresolvedCopper),
            ("silk", "F.SilkS", FrontSilkscreen),
            ("silkscreen", "Bottom Silk", BackSilkscreen),
            ("mask", "B.Mask", BackMask),
            ("paste", "Bottom Paste", BackPaste),
            ("mechanical", "Edge.Cuts", BoardOutline),
            ("mechanical", "Top Copper", Mechanical),
            ("dielectric", "Top Copper", Other),
        ] {
            let layer = SceneLayer {
                layer_id: "L44".into(),
                name: name.into(),
                kind: kind.into(),
                render_order: 0,
                visible_by_default: true,
            };
            assert_eq!(board_layer_role(&layer), expected, "{kind} / {name}");
        }
    }
}
