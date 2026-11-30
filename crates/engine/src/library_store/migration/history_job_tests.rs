//! Whole migration preserves the newer library head and older project adoption.
use super::*;
use crate::library_store::{
    self,
    tests::{fixture, request},
};
use serde_json::{Value, json};
use uuid::Uuid;

#[test]
fn migrates_catalog_candidate_without_resealing_or_adopting_the_older_project_lock() {
    let f = fixture();
    let (project, candidate) = history::tests::managed(&f);
    let limits = crate::substrate::library_asset_resolver::server_policy().unwrap();
    let mut originals = Vec::new();
    history::enumerate(&project, limits, |file| {
        originals.push((
            file.relative_path.clone(),
            std::fs::read(project.join(file.relative_path))?,
        ));
        Ok(())
    })
    .unwrap();
    originals.push(("pool/units/unit.json".into(), f.payload.clone()));
    originals.push((
        "journal".into(),
        std::fs::read(project.join("journal")).unwrap(),
    ));
    let private = f.root.join("private-history.sqlite");
    let destination = f.root.join("published-history.sqlite");
    let store = Uuid::new_v4();
    request(
        &private,
        json!({"action":"initialize","request_id":store,"store_id":store,
        "collection_id":Uuid::new_v4(),"schema_version":2}),
    )
    .unwrap();
    request(
        &private,
        json!({"action":"migration_begin","store_id":store,"job_id":store,
        "sources":[{"kind":"managed_project","path":project}],"actor":"designer",
        "purpose":"Move library storage without changing project adoption"}),
    )
    .unwrap();
    let mut ready = false;
    for _ in 0..(originals.len() * 3 + 12) {
        let state = request(
            &private,
            json!({"action":"migration_step","store_id":store,
            "job_id":store,"max_items":1}),
        )
        .unwrap();
        if state["phase"] == "ready" {
            ready = true;
            break;
        }
    }
    assert!(ready, "bounded source history did not reach cutover");
    request(
        &private,
        json!({"action":"migration_finish","store_id":store,"job_id":store,
        "destination":destination}),
    )
    .unwrap();
    let state = request(&destination, json!({"action":"inspect","store_id":store})).unwrap();
    assert_eq!(state["roots"], json!([candidate]));
    assert_eq!(state["retained_revisions"], 2);
    let current = request(
        &destination,
        json!({"action":"get","store_id":store,"asset":candidate}),
    )
    .unwrap();
    let current_payload: Value =
        serde_json::from_str(current["payload_json"].as_str().unwrap()).unwrap();
    assert_eq!(
        current_payload["name"],
        "New candidate, deliberately not adopted"
    );
    let adopted = request(
        &destination,
        json!({"action":"get","store_id":store,"asset":f.asset}),
    )
    .unwrap();
    assert_eq!(
        adopted["payload_json"].as_str().unwrap().as_bytes(),
        f.payload
    );
    // The source-to-revision mapping belongs to the private migration job.
    // The published store exposes both exact revisions through ordinary reads.
    let conn = library_store::open(&private, store, false).unwrap();
    let mapped: String = conn
        .query_row(
            "SELECT revision_digest FROM migration_members WHERE asset_uuid=?1",
            [f.asset.asset_id.to_string()],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(mapped, f.asset.revision_id.as_str());
    for (relative, bytes) in originals {
        assert_eq!(std::fs::read(project.join(relative)).unwrap(), bytes);
    }
    std::fs::rename(&project, f.root.join("offline-original-project")).unwrap();
    assert_eq!(
        request(
            &destination,
            json!({"action":"get","store_id":store,"asset":candidate})
        )
        .unwrap(),
        current
    );
}
