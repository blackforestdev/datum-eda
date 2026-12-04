use std::path::{Path, PathBuf};
use uuid::Uuid;

pub(crate) fn write_json(path: &Path, value: serde_json::Value) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("parent dir should create");
    }
    std::fs::write(
        path,
        serde_json::to_string_pretty(&value).expect("json should serialize"),
    )
    .expect("json should write");
}
pub(crate) fn temp_project_root(name: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("datum_project_resolver_{name}_{}", Uuid::new_v4()));
    std::fs::create_dir_all(&root).expect("temp project root should create");
    root
}
pub(crate) fn write_minimal_project(root: &Path, project_id: Uuid, board_id: Uuid) {
    write_json(
        &root.join("project.json"),
        serde_json::json!({
            "schema_version": 1,
            "uuid": project_id,
            "name": "resolver-test",
            "pools": [],
            "schematic": "schematic/schematic.json",
            "board": "board/board.json",
            "rules": "rules/rules.json"
        }),
    );
    write_json(
        &root.join("schematic/schematic.json"),
        serde_json::json!({
            "schema_version": 1,
            "uuid": Uuid::new_v5(&project_id, b"schematic"),
            "sheets": {
                Uuid::new_v5(&project_id, b"sheet").to_string(): "sheets/main.json"
            },
            "definitions": {},
            "instances": [],
            "variants": {},
            "waivers": []
        }),
    );
    write_json(
        &root.join("schematic/sheets/main.json"),
        serde_json::json!({
            "schema_version": 1,
            "uuid": Uuid::new_v5(&project_id, b"sheet"),
            "name": "Main",
            "symbols": {},
            "wires": {},
            "junctions": {},
            "labels": {},
            "buses": {},
            "bus_entries": {},
            "ports": {},
            "noconnects": {},
            "texts": {},
            "drawings": {}
        }),
    );
    write_json(
        &root.join("board/board.json"),
        serde_json::json!({
            "schema_version": 1,
            "uuid": board_id,
            "name": "Board",
            "packages": {},
            "tracks": {},
            "vias": {},
            "zones": {},
            "nets": {},
            "net_classes": {}
        }),
    );
    write_json(
        &root.join("rules/rules.json"),
        serde_json::json!({
            "schema_version": 1,
            "rules": []
        }),
    );
}

pub(crate) fn write_project_with_board_package(
    root: &Path,
    project_id: Uuid,
    board_id: Uuid,
    package_id: Uuid,
) {
    write_minimal_project(root, project_id, board_id);
    write_json(
        &root.join("board/board.json"),
        serde_json::json!({
            "schema_version": 1,
            "uuid": board_id,
            "name": "Board",
            "packages": {
                package_id.to_string(): {
                    "uuid": package_id,
                    "part": Uuid::new_v5(&project_id, b"part"),
                    "package": Uuid::new_v5(&project_id, b"package"),
                    "reference": "U1",
                    "value": "OLD",
                    "position": { "x": 0, "y": 0 },
                    "rotation": 0,
                    "layer": 0,
                    "locked": false
                }
            },
            "tracks": {},
            "vias": {},
            "zones": {},
            "nets": {},
            "net_classes": {}
        }),
    );
}

pub(crate) fn write_project_with_symbol_and_package(
    root: &Path,
    project_id: Uuid,
    board_id: Uuid,
    symbol_id: Uuid,
    package_id: Uuid,
    part_id: Uuid,
) {
    write_project_with_board_package(root, project_id, board_id, package_id);
    write_json(
        &root.join("schematic/sheets/main.json"),
        serde_json::json!({
            "schema_version": 1,
            "uuid": Uuid::new_v5(&project_id, b"sheet"),
            "name": "Main",
            "symbols": {
                symbol_id.to_string(): {
                    "uuid": symbol_id,
                    "part": part_id,
                    "entity": Uuid::new_v5(&project_id, b"entity"),
                    "gate": Uuid::new_v5(&project_id, b"gate"),
                    "lib_id": "test:R",
                    "reference": "U1",
                    "value": "OLD",
                    "fields": [],
                    "pins": [],
                    "position": { "x": 0, "y": 0 },
                    "rotation": 0,
                    "mirrored": false,
                    "unit_selection": null,
                    "display_mode": "LibraryDefault",
                    "pin_overrides": [],
                    "hidden_power_behavior": "SourceDefinedImplicit"
                }
            },
            "wires": {},
            "junctions": {},
            "labels": {},
            "buses": {},
            "bus_entries": {},
            "ports": {},
            "noconnects": {},
            "texts": {},
            "drawings": {}
        }),
    );
    let mut board_value = serde_json::from_slice::<serde_json::Value>(
        &std::fs::read(root.join("board/board.json")).unwrap(),
    )
    .unwrap();
    board_value["packages"][package_id.to_string()]["part"] =
        serde_json::Value::String(part_id.to_string());
    write_json(&root.join("board/board.json"), board_value);
}
