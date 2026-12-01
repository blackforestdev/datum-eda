use super::*;
use crate::import::kicad_footprint_library::convert_retained;

#[test]
fn legacy_reference_requires_unique_typed_evidence_at_the_exact_local_anchor() {
    let text = r#"(footprint "Example" (layer "F.Cu")
        (property "Reference" "REF**" (at 0 -2 90) (layer "F.SilkS"))
        (fp_text user "REF**" (at 2 0 0) (layer "F.SilkS"))
        (pad "1" smd circle (at 0 0) (size 1 1) (layers "F.Cu")))"#;
    let original = convert_retained(Path::new("Parts.pretty/Example.kicad_mod"), text.into())
        .unwrap()
        .footprint;
    let mut native = original.clone();
    for prim in &mut native.silkscreen {
        if let Primitive::Text { options, .. } = prim {
            *options = Default::default();
        }
    }
    let bound = bound_reference_texts(&native, &original);
    assert_eq!(bound.len(), 1);
    assert!(
        matches!(&bound[0], Primitive::Text {position,rotation:90,..} if position.x==0 && position.y==-2_000_000)
    );
    let duplicate = native.silkscreen[0].clone();
    native.silkscreen.push(duplicate);
    assert!(bound_reference_texts(&native, &original).is_empty());
}

#[test]
#[ignore = "requires a disposable DATUM_LEGACY_FOOTPRINT_TEXT_PROJECT amplifier copy"]
fn missing_historical_source_keeps_placed_board_projection_available() {
    crate::api::native_write::library_assets::initialize_library_service_from_environment()
        .unwrap();
    let root =
        std::env::var_os("DATUM_LEGACY_FOOTPRINT_TEXT_PROJECT").expect("private amplifier project");
    let mut model = crate::substrate::ProjectResolver::new(std::path::PathBuf::from(root))
        .resolve()
        .unwrap();
    let board = model
        .materialized_source_shard_value(SourceShardKind::BoardRoot)
        .unwrap();
    let mut verified = board.clone();
    crate::pool::instance_delta::project_text(&model, &mut verified).unwrap();
    let placed = board["packages"].as_object().unwrap();
    assert_eq!(placed.len(), 8);
    for (id, package) in placed {
        assert_eq!(board["component_silkscreen_texts"][id][0]["text"], "REF**");
        assert_eq!(
            verified["component_silkscreen_texts"][id][0]["text"],
            package["reference"]
        );
    }

    // Exercise a replacement producer followed by a later face change. The
    // saved materialized text rows retain the face at replacement time.
    let (key, owner) = placed.iter().next().unwrap();
    let component: Uuid = key.parse().unwrap();
    let front = owner["layer"].as_i64().unwrap() as i32;
    let mut flipped = board.clone();
    let mut stack: crate::board::Stackup =
        serde_json::from_value(flipped["stackup"].clone()).unwrap();
    // The amplifier has only Top Copper and Top Silk. Give this in-memory
    // replacement case a real reverse face without changing the source case.
    let back = stack.layers.iter().map(|layer| layer.id).max().unwrap() + 1;
    let back_silk = back + 1;
    stack.layers.push(crate::board::StackupLayer::new(
        back,
        "Bottom Copper",
        crate::board::StackupLayerType::Copper,
        35_000,
    ));
    stack.layers.push(crate::board::StackupLayer::new(
        back_silk,
        "Bottom Silk",
        crate::board::StackupLayerType::Silkscreen,
        10_000,
    ));
    flipped["stackup"] = serde_json::to_value(stack).unwrap();
    let frozen = crate::substrate::component_pad_source::placement_producer(&model, component)
        .unwrap()
        .unwrap()
        .clone();
    let package_ref_id = serde_json::from_value(owner["package"].clone()).unwrap();
    let mut replacement = model.journal.last().unwrap().clone();
    replacement.transaction_id = Uuid::new_v4();
    replacement.undo_of = None;
    replacement.redo_of = None;
    replacement.operations = vec![
        Operation::SetBoardPackagePackage {
            package_id: component,
            package_ref_id,
            previous_materialized: frozen.clone(),
            materialized: frozen.clone(),
        },
        Operation::SetComponentSide {
            package_id: component,
            layer: back,
        },
    ];
    replacement.inverse_operations = vec![
        Operation::SetComponentSide {
            package_id: component,
            layer: front,
        },
        Operation::SetBoardPackagePackage {
            package_id: component,
            package_ref_id,
            previous_materialized: frozen.clone(),
            materialized: frozen,
        },
    ];
    let mut flipped_model = model.clone();
    flipped_model.journal.push(replacement);
    flipped_model.journal_cursor.applied_transaction_count = flipped_model.journal.len();
    flipped["packages"][key]["layer"] = serde_json::json!(back);
    crate::pool::instance_delta::project_text(&flipped_model, &mut flipped).unwrap();
    let row = &flipped["component_silkscreen_texts"][key][0];
    assert_eq!(row["text"], owner["reference"]);
    assert_eq!(
        row["placed_reference_element"],
        verified["component_silkscreen_texts"][key][0]["placed_reference_element"]
    );
    assert_eq!(row["layer"], back_silk);

    // The captured board and its authenticated journal are still available.
    // Only historical library evidence is now unavailable on this read path.
    model
        .source_shards
        .iter_mut()
        .find(|s| s.kind == SourceShardKind::ProjectManifest)
        .unwrap()
        .path = std::env::temp_dir()
        .join(Uuid::new_v4().to_string())
        .join("project.json");
    let mut unavailable = board.clone();
    crate::pool::instance_delta::project_text(&model, &mut unavailable).unwrap();
    assert_eq!(board, unavailable);
}

#[test]
#[ignore = "requires a private copy of the amplifier project"]
fn retained_process_faces_bind_every_amplifier_land_and_refuse_a_changed_pin() {
    use crate::pool::{FootprintFace::Front, PadstackLayerSpan::FrontSurface};
    use crate::substrate::component_pad_source::{ComponentPadSourceBinding, source_value};
    crate::api::native_write::library_assets::initialize_library_service_from_environment()
        .unwrap();
    let path = std::env::var_os("DATUM_PRIVATE_PROCESS_AMPLIFIER").unwrap();
    let model = crate::substrate::ProjectResolver::new(std::path::PathBuf::from(path))
        .resolve()
        .unwrap();
    let board = model
        .materialized_source_shard_value(SourceShardKind::BoardRoot)
        .unwrap();
    let mut references = References::new(&model).unwrap();
    let mut count = 0;
    for rows in board["component_pads"].as_object().unwrap().values() {
        for pad in rows.as_array().unwrap() {
            let binding: ComponentPadSourceBinding =
                serde_json::from_value(pad["source_binding"].clone()).unwrap();
            let raw = source_value(&model, &binding.padstack).unwrap();
            let get = |refs: &mut References<'_>, land: &PinnedPadLibrarySource| {
                refs.process_source(&model, &binding.land_pattern, land, &binding.padstack, &raw)
            };
            let evidence = get(&mut references, &binding.library_pad).unwrap();
            assert_eq!(evidence.layer_span, FrontSurface);
            assert_eq!(evidence.process_faces.mask, Some(Front));
            assert_eq!(evidence.process_faces.paste, Some(Front));
            let mut changed = binding.library_pad;
            changed.record_hash.clear();
            assert!(get(&mut references, &changed).is_err());
            count += 1;
        }
    }
    assert_eq!(count, 19);
}
