use super::*;
use crate::{
    BoardComponentPayload, ComponentGraphicLinePayload, ComponentSilkscreenPayload,
    component_silkscreen_primitives, extract_component_graphics,
};
use serde_json::json;
use uuid::Uuid;

#[test]
fn placed_reference_identity_requires_verified_element_and_unique_owner() {
    let package = Uuid::from_u128(7);
    let element = Uuid::from_u128(9);
    let component = BoardComponentPayload {
        uuid: package.to_string(),
        reference: "R2".into(),
        value: "10k".into(),
        position: PointNm {
            x: 1_000_000,
            y: 2_000_000,
        },
        rotation: 90,
        layer: 0,
        locked: false,
    };
    let row = json!({"text":"R2","position":{"x":567,"y":57},"rotation":0,"height_nm":1_000_000,"stroke_width_nm":90_000,"layer":37});
    let make = |row| {
        let board = json!({"component_silkscreen_texts":{package.to_string():[row]}});
        let (_, mut texts) =
            extract_component_graphics(&board, std::slice::from_ref(&component)).unwrap();
        assert_eq!(texts.len(), 1);
        let mut text = texts.pop().unwrap();
        text.bind_native_reference(&board);
        text
    };
    let literal = make(row.clone());
    assert!(literal.pcb_reference_owner().is_none());
    let mut marked = row;
    marked["placed_reference_element"] = json!(element);
    let field = make(marked);
    assert_eq!(field.position, literal.position);
    assert_eq!(field.pcb_reference_owner(), Some((package, element)));
    let mut scene = crate::ReviewWorkspaceState::unopened().scene;
    scene.component_texts = vec![literal, field.clone()];
    assert_eq!(
        scene.pcb_reference_field(&field.text_id),
        Some((&field, package, element))
    );
    scene.component_texts.push(field.clone());
    assert!(scene.pcb_reference_field(&field.text_id).is_none());
}

#[test]
fn rotated_front_and_back_reference_retains_silk_anchor_and_drag_destination() {
    let package = Uuid::from_u128(7);
    let element = Uuid::from_u128(9);
    let origin = PointNm {
        x: 10_000_000,
        y: 20_000_000,
    };
    for (face, silk) in [(0, 37), (31, 36)] {
        let component = BoardComponentPayload {
            uuid: package.to_string(),
            reference: "R2".into(),
            value: "10k".into(),
            position: origin,
            rotation: 90,
            layer: face,
            locked: false,
        };
        let local = PointNm {
            x: 500_000,
            y: 200_000,
        };
        let project = |text_local: PointNm| {
            let board = json!({
                "component_silkscreen":{package.to_string():[{
                    "from":local,"to":{"x":0,"y":0},"width_nm":100_000,"layer":silk
                }]},
                "component_silkscreen_texts":{package.to_string():[{
                    "text":"R2","position":text_local,"rotation":0,"height_nm":1_000_000,
                    "stroke_width_nm":90_000,"layer":silk,"placed_reference_element":element
                }]}
            });
            let (graphics, mut texts) =
                extract_component_graphics(&board, std::slice::from_ref(&component)).unwrap();
            texts[0].bind_native_reference(&board);
            (graphics[0].path[0], texts.remove(0))
        };
        let (stroke, field) = project(local);
        assert_eq!(
            stroke,
            PointNm {
                x: 9_800_000,
                y: 20_500_000
            }
        );
        assert_eq!(field.position, stroke);
        assert_eq!(field.rotation_degrees, 270.0);
        assert_eq!(field.pcb_reference_owner(), Some((package, element)));
        let cursor = PointNm {
            x: 12_000_000,
            y: 23_000_000,
        };
        let mut scene = crate::ReviewWorkspaceState::unopened().scene;
        scene.components = vec![ComponentBounds {
            courtyard_state: None,
            locked: false,
            object_id: package.to_string(),
            object_kind: "component".into(),
            source_object_uuid: package.to_string(),
            component_uuid: package.to_string(),
            reference: "R2".into(),
            value: None,
            placement_layer: format!("L{face}"),
            position: origin,
            rotation_degrees: 90.0,
            bounds: RectNm {
                min_x: 0,
                min_y: 0,
                max_x: 0,
                max_y: 0,
            },
        }];
        scene.component_texts.push(field.clone());
        let moved_local = scene
            .pcb_reference_local_position(&field.text_id, cursor)
            .unwrap();
        assert_eq!(
            moved_local,
            PointNm {
                x: 3_000_000,
                y: -2_000_000
            }
        );
        let (same_stroke, moved) = project(moved_local);
        assert_eq!(moved.position, cursor);
        assert_eq!(same_stroke, stroke);
        assert_eq!(moved.text_id, field.text_id);
    }
}

#[test]
fn component_graphics_transform_into_board_space() {
    let component = BoardComponentPayload {
        uuid: "U1".to_string(),
        reference: "U1".to_string(),
        value: "IC".to_string(),
        position: PointNm { x: 1_000, y: 2_000 },
        rotation: 90,
        layer: 1,
        locked: false,
    };
    let payload = ComponentSilkscreenPayload {
        component_uuid: "U1".to_string(),
        lines: vec![ComponentGraphicLinePayload {
            from: PointNm { x: 100, y: 0 },
            to: PointNm { x: 100, y: 200 },
            width_nm: 10,
            layer: 1,
        }],
        arcs: vec![],
        circles: vec![],
        polygons: vec![],
        polylines: vec![],
        texts: vec![],
    };
    let (graphics, texts) = component_silkscreen_primitives(&component, payload);
    assert_eq!(graphics.len(), 1);
    assert!(texts.is_empty());
    assert_eq!(graphics[0].path[0], PointNm { x: 1_000, y: 2_100 });
    assert_eq!(graphics[0].path[1], PointNm { x: 800, y: 2_100 });
}
