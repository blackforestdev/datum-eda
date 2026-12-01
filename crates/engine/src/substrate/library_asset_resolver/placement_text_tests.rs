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
