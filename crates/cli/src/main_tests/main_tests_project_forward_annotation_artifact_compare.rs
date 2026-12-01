use std::collections::BTreeMap;

use super::*;
use eda_engine::board::PlacedPackage;
use eda_engine::ir::geometry::Point;
use eda_engine::ir::serialization::to_json_deterministic;
use eda_engine::schematic::{HiddenPowerBehavior, PlacedSymbol, SymbolDisplayMode};

fn unique_project_root(label: &str) -> PathBuf {
    std::env::temp_dir().join(format!("{}-{}", label, Uuid::new_v4()))
}

fn write_native_sheet(
    root: &Path,
    sheet_uuid: Uuid,
    sheet_name: &str,
    symbols: BTreeMap<String, serde_json::Value>,
) {
    let sheet_path = root
        .join("schematic/sheets")
        .join(format!("{sheet_uuid}.json"));
    std::fs::write(
        &sheet_path,
        format!(
            "{}\n",
            to_json_deterministic(&serde_json::json!({
                "schema_version": 1,
                "uuid": sheet_uuid,
                "name": sheet_name,
                "frame": null,
                "symbols": symbols,
                "wires": {},
                "junctions": {},
                "labels": {},
                "buses": {},
                "bus_entries": {},
                "ports": {},
                "noconnects": {},
                "texts": {},
                "drawings": {}
            }))
            .expect("sheet JSON should serialize")
        ),
    )
    .expect("sheet file should write");

    let schematic_json = root.join("schematic/schematic.json");
    let mut schematic_value: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(&schematic_json).expect("schematic.json should read"),
    )
    .expect("schematic.json should parse");
    schematic_value["sheets"] = serde_json::json!({
        sheet_uuid.to_string(): format!("sheets/{sheet_uuid}.json")
    });
    std::fs::write(
        &schematic_json,
        format!(
            "{}\n",
            to_json_deterministic(&schematic_value)
                .expect("canonical serialization should succeed")
        ),
    )
    .expect("schematic.json should write");
}

#[test]
fn project_compare_forward_annotation_artifact_reports_applicable_drifted_and_stale() {
    let root = unique_project_root("datum-eda-cli-project-forward-annotation-compare-artifact");
    create_native_project(&root, Some("Forward Annotation Compare Demo".to_string()))
        .expect("initial scaffold should succeed");

    let sheet_uuid = Uuid::new_v4();
    let c1_symbol_uuid = Uuid::new_v4();
    let r1_symbol_uuid = Uuid::new_v4();
    let q1_symbol_uuid = Uuid::new_v4();
    let c1_part_uuid = Uuid::new_v4();
    let r1_part_uuid = Uuid::new_v4();
    let q1_part_uuid = Uuid::new_v4();
    write_native_sheet(
        &root,
        sheet_uuid,
        "Main",
        BTreeMap::from([
            (
                c1_symbol_uuid.to_string(),
                serde_json::to_value(PlacedSymbol {
                    field_presentation: Default::default(),
                    uuid: c1_symbol_uuid,
                    part: Some(c1_part_uuid),
                    entity: None,
                    gate: None,
                    lib_id: Some("Device:C".into()),
                    reference: "C1".into(),
                    value: "1u".into(),
                    fields: Vec::new(),
                    pins: Vec::new(),
                    position: Point::new(0, 0),
                    rotation: 0,
                    mirrored: false,
                    unit_selection: None,
                    display_mode: SymbolDisplayMode::LibraryDefault,
                    pin_overrides: Vec::new(),
                    hidden_power_behavior: HiddenPowerBehavior::PreservedAsImportedMetadata,
                })
                .expect("symbol should serialize"),
            ),
            (
                r1_symbol_uuid.to_string(),
                serde_json::to_value(PlacedSymbol {
                    field_presentation: Default::default(),
                    uuid: r1_symbol_uuid,
                    part: Some(r1_part_uuid),
                    entity: None,
                    gate: None,
                    lib_id: Some("Device:R".into()),
                    reference: "R1".into(),
                    value: "10k".into(),
                    fields: Vec::new(),
                    pins: Vec::new(),
                    position: Point::new(0, 0),
                    rotation: 0,
                    mirrored: false,
                    unit_selection: None,
                    display_mode: SymbolDisplayMode::LibraryDefault,
                    pin_overrides: Vec::new(),
                    hidden_power_behavior: HiddenPowerBehavior::PreservedAsImportedMetadata,
                })
                .expect("symbol should serialize"),
            ),
            (
                q1_symbol_uuid.to_string(),
                serde_json::to_value(PlacedSymbol {
                    field_presentation: Default::default(),
                    uuid: q1_symbol_uuid,
                    part: Some(q1_part_uuid),
                    entity: None,
                    gate: None,
                    lib_id: Some("Device:Q".into()),
                    reference: "Q1".into(),
                    value: "BJT".into(),
                    fields: Vec::new(),
                    pins: Vec::new(),
                    position: Point::new(0, 0),
                    rotation: 0,
                    mirrored: false,
                    unit_selection: None,
                    display_mode: SymbolDisplayMode::LibraryDefault,
                    pin_overrides: Vec::new(),
                    hidden_power_behavior: HiddenPowerBehavior::PreservedAsImportedMetadata,
                })
                .expect("symbol should serialize"),
            ),
        ]),
    );

    let r1_component_uuid = Uuid::new_v4();
    let q1_component_uuid = Uuid::new_v4();
    let board_json = root.join("board/board.json");
    std::fs::write(
        &board_json,
        format!(
            "{}\n",
            to_json_deterministic(&serde_json::json!({
                "schema_version": 1,
                "uuid": Uuid::new_v4(),
                "name": "Forward Annotation Compare Demo Board",
                "stackup": { "layers": [] },
                "outline": { "vertices": [], "closed": true },
                "packages": {
                    r1_component_uuid.to_string(): serde_json::to_value(PlacedPackage {
                        uuid: r1_component_uuid,
                        part: r1_part_uuid,
                        package: Uuid::new_v4(),
                        reference: "R1".into(),
                        value: "22k".into(),
                        position: Point::new(0, 0),
                        rotation: 0,
                        layer: 1,
                        locked: false,
                    }).expect("component should serialize"),
                    q1_component_uuid.to_string(): serde_json::to_value(PlacedPackage {
                        uuid: q1_component_uuid,
                        part: Uuid::new_v4(),
                        package: Uuid::new_v4(),
                        reference: "Q1".into(),
                        value: "BJT".into(),
                        position: Point::new(0, 0),
                        rotation: 0,
                        layer: 1,
                        locked: false,
                    }).expect("component should serialize")
                },
                "component_silkscreen": {},
                "component_silkscreen_texts": {},
                "component_silkscreen_arcs": {},
                "component_silkscreen_circles": {},
                "component_silkscreen_polygons": {},
                "component_silkscreen_polylines": {},
                "component_mechanical_lines": {},
                "component_mechanical_texts": {},
                "component_mechanical_polygons": {},
                "component_mechanical_polylines": {},
                "component_mechanical_circles": {},
                "component_mechanical_arcs": {},
                "component_pads": {},
                "component_models_3d": {},
                "pads": {},
                "tracks": {},
                "vias": {},
                "zones": {},
                "nets": {},
                "net_classes": {},
                "rules": [],
                "keepouts": [],
                "dimensions": [],
                "texts": []
            }))
            .expect("canonical serialization should succeed")
        ),
    )
    .expect("board file should write");

    let proposal_cli = Cli::try_parse_from([
        "eda",
        "--format",
        "json",
        "project",
        "query",
        root.to_str().unwrap(),
        "forward-annotation-proposal",
    ])
    .expect("CLI should parse");
    let proposal_output = execute(proposal_cli).expect("proposal should succeed");
    let proposal: serde_json::Value =
        serde_json::from_str(&proposal_output).expect("proposal JSON");
    let add_action_id = proposal["actions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["action"] == "add_component")
        .unwrap()["action_id"]
        .as_str()
        .unwrap()
        .to_string();

    let defer_cli = Cli::try_parse_from([
        "eda",
        "project",
        "defer-forward-annotation-action",
        root.to_str().unwrap(),
        "--action-id",
        &add_action_id,
    ])
    .expect("CLI should parse");
    let _ = execute(defer_cli).expect("defer should succeed");

    let artifact_path = root.join("forward-annotation-proposal.json");
    let export_cli = Cli::try_parse_from([
        "eda",
        "project",
        "export-forward-annotation-proposal",
        root.to_str().unwrap(),
        "--out",
        artifact_path.to_str().unwrap(),
    ])
    .expect("CLI should parse");
    let _ = execute(export_cli).expect("export should succeed");

    let delete_r1_cli = Cli::try_parse_from([
        "eda",
        "project",
        "delete-board-component",
        root.to_str().unwrap(),
        "--component",
        &r1_component_uuid.to_string(),
    ])
    .expect("CLI should parse");
    let _ = execute(delete_r1_cli).expect("delete should succeed");

    let delete_q1_cli = Cli::try_parse_from([
        "eda",
        "project",
        "delete-board-component",
        root.to_str().unwrap(),
        "--component",
        &q1_component_uuid.to_string(),
    ])
    .expect("CLI should parse");
    let _ = execute(delete_q1_cli).expect("delete Q1 should succeed");

    let place_q1_cli = Cli::try_parse_from([
        "eda",
        "project",
        "place-board-component",
        root.to_str().unwrap(),
        "--part",
        &Uuid::new_v4().to_string(),
        "--package",
        &Uuid::new_v4().to_string(),
        "--reference",
        "Q1",
        "--value",
        "BJT",
        "--x-nm",
        "1500",
        "--y-nm",
        "2500",
        "--layer",
        "1",
    ])
    .expect("CLI should parse");
    let _ = execute(place_q1_cli).expect("place replacement Q1 should succeed");

    let place_u1_cli = Cli::try_parse_from([
        "eda",
        "project",
        "place-board-component",
        root.to_str().unwrap(),
        "--part",
        &Uuid::new_v4().to_string(),
        "--package",
        &Uuid::new_v4().to_string(),
        "--reference",
        "U1",
        "--value",
        "MCU",
        "--x-nm",
        "1000",
        "--y-nm",
        "2000",
        "--layer",
        "1",
    ])
    .expect("CLI should parse");
    let _ = execute(place_u1_cli).expect("place U1 should succeed");

    let compare_cli = Cli::try_parse_from([
        "eda",
        "--format",
        "json",
        "project",
        "compare-forward-annotation-proposal-artifact",
        root.to_str().unwrap(),
        "--artifact",
        artifact_path.to_str().unwrap(),
    ])
    .expect("CLI should parse");
    let compare_output = execute(compare_cli).expect("compare should succeed");
    let comparison: serde_json::Value =
        serde_json::from_str(&compare_output).expect("comparison JSON");
    assert_eq!(comparison["artifact_actions"], 3);
    assert_eq!(comparison["applicable_actions"], 1);
    assert_eq!(comparison["drifted_actions"], 0);
    assert_eq!(comparison["stale_actions"], 2);

    let actions = comparison["actions"].as_array().unwrap();
    assert!(actions.iter().any(|entry| {
        entry["reference"] == "C1"
            && entry["proposal_action"] == "add_component"
            && entry["status"] == "applicable"
            && entry["review_decision"] == "deferred"
    }));
    assert!(actions.iter().any(|entry| {
        entry["reference"] == "R1"
            && entry["proposal_action"] == "update_component"
            && entry["reason"] == "value_mismatch"
            && entry["status"] == "stale"
    }));
    assert!(actions.iter().any(|entry| {
        entry["reference"] == "Q1"
            && entry["proposal_action"] == "update_component"
            && entry["reason"] == "part_mismatch"
            && entry["status"] == "stale"
    }));

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn project_compare_forward_annotation_artifact_treats_reference_rename_as_identity_drift() {
    let root =
        unique_project_root("datum-eda-cli-project-forward-annotation-compare-reference-rename");
    create_native_project(
        &root,
        Some("Forward Annotation Reference Rename".to_string()),
    )
    .expect("initial scaffold should succeed");

    let sheet_uuid = Uuid::new_v4();
    let symbol_uuid = Uuid::new_v4();
    let part_uuid = Uuid::new_v4();
    write_native_sheet(
        &root,
        sheet_uuid,
        "Main",
        BTreeMap::from([(
            symbol_uuid.to_string(),
            serde_json::to_value(PlacedSymbol {
                field_presentation: Default::default(),
                uuid: symbol_uuid,
                part: Some(part_uuid),
                entity: None,
                gate: None,
                lib_id: Some("Device:R".into()),
                reference: "R1".into(),
                value: "10k".into(),
                fields: Vec::new(),
                pins: Vec::new(),
                position: Point::new(0, 0),
                rotation: 0,
                mirrored: false,
                unit_selection: None,
                display_mode: SymbolDisplayMode::LibraryDefault,
                pin_overrides: Vec::new(),
                hidden_power_behavior: HiddenPowerBehavior::PreservedAsImportedMetadata,
            })
            .expect("symbol should serialize"),
        )]),
    );

    let component_uuid = Uuid::new_v4();
    let board_json = root.join("board/board.json");
    std::fs::write(
        &board_json,
        format!(
            "{}\n",
            to_json_deterministic(&serde_json::json!({
                "schema_version": 1,
                "uuid": Uuid::new_v4(),
                "name": "Forward Annotation Reference Rename Board",
                "stackup": { "layers": [] },
                "outline": { "vertices": [], "closed": true },
                "packages": {
                    component_uuid.to_string(): serde_json::to_value(PlacedPackage {
                        uuid: component_uuid,
                        part: part_uuid,
                        package: Uuid::new_v4(),
                        reference: "R1".into(),
                        value: "22k".into(),
                        position: Point::new(0, 0),
                        rotation: 0,
                        layer: 1,
                        locked: false,
                    }).expect("component should serialize")
                },
                "pads": {},
                "tracks": {},
                "vias": {},
                "zones": {},
                "nets": {},
                "net_classes": {},
                "rules": [],
                "keepouts": [],
                "dimensions": [],
                "texts": []
            }))
            .expect("canonical serialization should succeed")
        ),
    )
    .expect("board file should write");

    let artifact_path = root.join("forward-annotation-proposal.json");
    execute(
        Cli::try_parse_from([
            "eda",
            "project",
            "export-forward-annotation-proposal",
            root.to_str().unwrap(),
            "--out",
            artifact_path.to_str().unwrap(),
        ])
        .expect("CLI should parse"),
    )
    .expect("export should succeed");

    let sheet_path = root
        .join("schematic/sheets")
        .join(format!("{sheet_uuid}.json"));
    let mut sheet: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&sheet_path).expect("sheet should read"))
            .expect("sheet should parse");
    sheet["symbols"][symbol_uuid.to_string()]["reference"] = serde_json::json!("R10");
    std::fs::write(
        &sheet_path,
        format!(
            "{}\n",
            to_json_deterministic(&sheet).expect("sheet should serialize")
        ),
    )
    .expect("sheet should write");

    let mut board: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&board_json).expect("board should read"))
            .expect("board should parse");
    board["packages"][component_uuid.to_string()]["reference"] = serde_json::json!("R10");
    std::fs::write(
        &board_json,
        format!(
            "{}\n",
            to_json_deterministic(&board).expect("board should serialize")
        ),
    )
    .expect("board should write");

    let compare_output = execute(
        Cli::try_parse_from([
            "eda",
            "--format",
            "json",
            "project",
            "compare-forward-annotation-proposal-artifact",
            root.to_str().unwrap(),
            "--artifact",
            artifact_path.to_str().unwrap(),
        ])
        .expect("CLI should parse"),
    )
    .expect("compare should succeed");
    let comparison: serde_json::Value =
        serde_json::from_str(&compare_output).expect("comparison JSON");
    assert_eq!(comparison["artifact_actions"], 1);
    assert_eq!(comparison["applicable_actions"], 0);
    assert_eq!(comparison["drifted_actions"], 1);
    assert_eq!(comparison["stale_actions"], 0);
    assert_eq!(comparison["actions"][0]["status"], "drifted");
    assert_eq!(comparison["actions"][0]["reference"], "R1");

    let _ = std::fs::remove_dir_all(&root);
}
