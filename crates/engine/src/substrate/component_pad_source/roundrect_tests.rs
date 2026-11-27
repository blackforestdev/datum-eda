use super::*;

fn pin(id: Uuid) -> PinnedPadLibrarySource {
    PinnedPadLibrarySource {
        object_id: id,
        owner_id: id,
        source_shard_id: id,
        relative_path: "pool/footprints/rounded.json".into(),
        object_revision: ObjectRevision(1),
        owner_value_hash: "owner".into(),
        record_hash: "record".into(),
        incarnation: None,
        journal_tip: None,
    }
}

fn rounded_pad() -> ComponentPadSource {
    let land = pin(Uuid::new_v4());
    let mut library_pad = land.clone();
    library_pad.object_id = Uuid::new_v4();
    let stack = pin(Uuid::new_v4());
    ComponentPadSource {
        uuid: Uuid::new_v4(),
        name: "1".into(),
        position: Point::zero(),
        padstack: stack.object_id,
        layer: 1,
        drill_nm: None,
        shape: Some(PadShape::RoundRect),
        diameter_nm: 0,
        width_nm: 800000,
        height_nm: 950000,
        roundrect_rratio_ppm: Some(200000),
        source_binding: Some(ComponentPadSourceBinding {
            project_id: Uuid::new_v4(),
            board_id: Uuid::new_v4(),
            package_id: Uuid::new_v4(),
            materialized_against: ModelRevision("test".into()),
            part: pin(Uuid::new_v4()),
            package: pin(Uuid::new_v4()),
            land_pattern: land,
            library_pad,
            padstack: stack,
            component_instance: None,
            pin_pad_map: None,
            frozen_geometry: FrozenPadGeometry {
                rotation: 0,
                bore: Default::default(),
                name: "1".into(),
                position: Point::zero(),
                layer: 1,
                aperture: PadstackAperture::RoundRect {
                    width_nm: 800000,
                    height_nm: 950000,
                    rratio_ppm: 200000,
                    chamfer: Default::default(),
                },
                drill_nm: None,
                layer_span: PadstackLayerSpan::PadLayer,
                plated: None,
                zone_connection: None,
                clearance: Default::default(),
                thermal_bridge_angle_microdegrees: None,
                pad_function: None,
                mask_geometry: None,
                routing_anchor_offset_nm: None,
                process_faces: None,
                has_footprint_features: false,
            },
            process_snapshot: None,
        }),
    }
}

#[test]
fn rounded_frozen_geometry_rejects_corner_ratio_tampering_after_reload() {
    let pad = rounded_pad();
    // This checks the frozen record contract, not live library-pin validity.
    pad.validate_frozen().unwrap();
    let mut loaded: ComponentPadSource =
        serde_json::from_value(serde_json::to_value(&pad).unwrap()).unwrap();
    assert_eq!(loaded, pad);
    loaded.validate_frozen().unwrap();
    for ratio in [None, Some(250000), Some(500001)] {
        loaded.roundrect_rratio_ppm = ratio;
        assert!(
            loaded.validate_frozen().is_err(),
            "ratio {ratio:?} must not replace frozen corners"
        );
    }
}

#[test]
fn imported_surface_spans_follow_physical_faces_when_flipped() {
    use crate::board::{PlacedPackage, Stackup, StackupLayer, StackupLayerType};
    let mut stackup = Stackup {
        layers: [7, 31, 63]
            .into_iter()
            .map(|id| StackupLayer::new(id, format!("Cu{id}"), StackupLayerType::Copper, 35000))
            .collect(),
    };
    let mut pad = rounded_pad();
    let mut placement = PlacedPackage {
        uuid: Uuid::new_v4(),
        part: Uuid::new_v4(),
        package: Uuid::new_v4(),
        reference: "J1".into(),
        value: "HDMI".into(),
        position: Point::zero(),
        rotation: 0,
        layer: 7,
        locked: false,
    };
    for (span, expected) in [
        (PadstackLayerSpan::BackSurface, [63, 7]),
        (PadstackLayerSpan::FrontSurface, [7, 63]),
    ] {
        pad.source_binding
            .as_mut()
            .unwrap()
            .frozen_geometry
            .layer_span = span;
        for (face, layer) in [7, 63].into_iter().zip(expected) {
            placement.layer = face;
            let physical = projection::project_pad(&pad, &placement, &stackup).unwrap();
            assert_eq!(physical.terminal().layer, layer);
            assert_eq!(physical.terminal().copper_layers, [layer]);
        }
    }
    stackup.layers.truncate(1);
    placement.layer = 7;
    pad.source_binding
        .as_mut()
        .unwrap()
        .frozen_geometry
        .layer_span = PadstackLayerSpan::BackSurface;
    assert!(projection::project_pad(&pad, &placement, &stackup).is_err());
}
