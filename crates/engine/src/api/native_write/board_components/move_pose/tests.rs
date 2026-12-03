use super::*;
use crate::api::native_write::{
    commit_prepared,
    test_support::{temp_project_root, write_minimal_project},
};
use crate::substrate::{CommitSource, ProjectResolver};
use serde_json::json;

#[test]
fn move_and_turn_preserved_pad_commits_one_pose_and_undo_redo_restore_it() {
    let root = temp_project_root("turn_placed_footprint");
    let project = Uuid::new_v4();
    let board_id = Uuid::new_v4();
    write_minimal_project(&root, project, board_id);
    let package = Uuid::new_v4();
    let pad = Uuid::new_v4();
    let path = root.join("board/board.json");
    let read = || serde_json::from_slice::<Value>(&std::fs::read(&path).unwrap()).unwrap();
    let mut before = read();
    before["packages"][package.to_string()] = json!({
        "uuid":package,"reference":"R3","value":"10k","part":Uuid::new_v4(),"package":Uuid::new_v4(),
        "position":{"x":200,"y":300},"rotation":270,"layer":1,"locked":false
    });
    before["pads"] = json!({ pad.to_string(): {
        "uuid":pad,"package":package,"name":"1","net":null,"layer":1,"shape":"rect",
        "position":{"x":225,"y":295,"extension":"keep"},"rotation":270,
        "width":20,"height":10,"test_extension":{"process":"keep"}
    }});
    std::fs::write(&path, serde_json::to_vec_pretty(&before).unwrap()).unwrap();
    let open = || ProjectResolver::new(&root).resolve().unwrap();
    let mut model = open();
    let provenance = || WriteProvenance::new("test", CommitSource::Test, "Turn footprint");
    let prepare = || build(&model, provenance(), package, Point::new(-250, -300), 1).unwrap();
    let edit = prepare();
    let stale = prepare();
    let receipt = commit_prepared(&mut model, &root, edit).unwrap();
    assert_eq!(receipt.transaction.operations.len(), 3);
    let mut expected = before.clone();
    expected["packages"][package.to_string()]["position"] = json!({"x":-250,"y":-300});
    expected["packages"][package.to_string()]["rotation"] = json!(0);
    let row = &mut expected["pads"][pad.to_string()];
    row["position"]["x"] = json!(-245);
    row["position"]["y"] = json!(-275);
    row["rotation"] = json!(0);
    assert_eq!(read(), expected);
    assert!(commit_prepared(&mut model, &root, stale).is_err());
    assert_eq!(read(), expected);
    open()
        .commit_journal_undo(&root, provenance().into())
        .unwrap();
    assert_eq!(read(), before);
    open()
        .commit_journal_redo(&root, provenance().into())
        .unwrap();
    assert_eq!(read(), expected);
    std::fs::remove_dir_all(root).unwrap();
}
