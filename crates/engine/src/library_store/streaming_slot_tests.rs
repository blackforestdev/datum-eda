//! The same sealed malformed revision exercises both real closure readers.
use super::*;
use crate::library_assets::{AssetRevision, encode_metadata};

#[test]
fn resident_and_streamed_exact_slots_refuse_the_same_malformed_edges() {
    let fixture = fixture();
    let (_, forms) = native_forms();
    for form in &forms[..3] {
        commit_form(&fixture, form, None);
    }
    let entity = current(&fixture, forms[2].object_id);
    let conn = open(&fixture.db, fixture.store, true).unwrap();
    let verified = closure::exact(&conn, &entity, limits(), &mut 0)
        .unwrap()
        .asset;
    let original = verified.revision();
    let gate = &original.dependencies[0].payload_path[1];
    assert_eq!(original.dependencies[0].role, "symbol");
    assert_eq!(original.dependencies[1].role, "unit");
    let unit = original.dependencies[1].target.clone();

    const COUNT: &str = "declared dependencies do not cover the domain reference slots";
    const EDGE: &str = "dependency identity/slot differs from the domain payload";
    const KIND: &str = "dependency resolves to the wrong asset kind";
    for (case, expected) in [
        ("missing slot", COUNT),
        ("wrong path", EDGE),
        ("wrong role", EDGE),
        ("wrong asset ID", EDGE),
        ("wrong target kind before later invalid role", KIND),
    ] {
        let mut revision: AssetRevision = original.clone();
        match case {
            "missing slot" => {
                revision.dependencies.pop();
            }
            "wrong path" => revision.dependencies[0].payload_path[0] = "absent".into(),
            "wrong role" => revision.dependencies[0].role = "unit".into(),
            "wrong asset ID" => revision.dependencies[0].target = unit.clone(),
            "wrong target kind before later invalid role" => {
                // Both declared targets and the payload UUID agree. Only the
                // exact target's sealed kind reveals the first bad slot.
                let mut payload = verified.payload().value().clone();
                payload["gates"][gate]["symbol"] = json!(unit.asset_id);
                let bytes = serde_json::to_vec(&payload).unwrap();
                revision.payload_ref = AssetDigest::blob(&bytes);
                writer::retain_content(
                    &conn,
                    revision.payload_ref.as_str(),
                    "application/octet-stream",
                    &bytes,
                )
                .unwrap();
                revision.dependencies[0].target = unit.clone();
                revision.dependencies[1].role = "different".into();
            }
            _ => unreachable!(),
        }
        let root = retain_revision(&conn, &revision);
        let roots = std::slice::from_ref(&root);
        let resident = closure::resolve(&conn, roots, limits())
            .err()
            .expect("resident must refuse");
        let stream = closure::validate_streaming(&conn, roots, &BTreeMap::new(), limits())
            .expect_err("stream must refuse");
        assert_eq!(
            resident.to_string(),
            crate::error::EngineError::Validation(format!("library asset: {expected}")).to_string(),
            "{case}"
        );
        assert_eq!(stream.to_string(), refusal(expected).to_string(), "{case}");
        eprintln!("{case}: resident={resident}, streamed={stream}");
    }
}

fn retain_revision(conn: &Connection, revision: &AssetRevision) -> AssetRevisionRef {
    let reference = revision.reference().unwrap();
    writer::retain_record(
        conn,
        reference.revision_id.as_str(),
        serde_json::to_value(crate::library_assets::manifest::ObjectKind::AssetRevision)
            .unwrap()
            .as_str()
            .unwrap(),
        &encode_metadata(revision).unwrap(),
    )
    .unwrap();
    reference
}

#[test]
fn malformed_slot_undo_rolls_back_staged_dependency_and_missing_exact_refs_refuse() {
    let fixture = fixture();
    let (_, forms) = native_forms();
    for form in &forms[..3] {
        commit_form(&fixture, form, None);
    }
    let conn = open(&fixture.db, fixture.store, true).unwrap();
    let entity = current(&fixture, forms[2].object_id);
    let mut revision = closure::exact(&conn, &entity, limits(), &mut 0)
        .unwrap()
        .asset
        .revision()
        .clone();
    let symbol = revision.dependencies[0].target.clone();
    // Keep the correct UUID and substitute an absent immutable revision while
    // its current head exists. Both loaders must refuse before checking slots.
    revision.dependencies[0].target.revision_id = AssetDigest::blob(b"unavailable exact revision");
    let absent = retain_revision(&conn, &revision);
    let roots = std::slice::from_ref(&absent);
    let resident = closure::resolve(&conn, roots, limits()).err().unwrap();
    let streamed =
        closure::validate_streaming(&conn, roots, &BTreeMap::new(), limits()).unwrap_err();
    eprintln!("missing exact revision: resident={resident}, streamed={streamed}");
    for err in [resident, streamed] {
        assert!(
            matches!(
                err,
                EngineError::Database(rusqlite::Error::QueryReturnedNoRows)
            ),
            "{err}"
        );
    }

    // Emulate retained bad history in this disposable store. The stream reads
    // and projects a previously unprojected valid child before refusing the
    // parent. Its writes must roll back with the entire Undo transaction.
    let mut successor = closure::exact(&conn, &symbol, limits(), &mut 0)
        .unwrap()
        .asset
        .revision()
        .clone();
    successor.parents = vec![symbol];
    AssetRevision::set_ordinal(
        &mut successor.extensions,
        revision_sequence::next(&conn, successor.asset_id, &json!({})).unwrap(),
    );
    let child = retain_revision(&conn, &successor);
    revision.dependencies[0].target = child.clone();
    revision.dependencies[0].role = "wrong".into();
    let malformed = retain_revision(&conn, &revision);
    let state = response(&conn).unwrap();
    let tip = state["undo_transaction_id"].as_str().unwrap();
    let heads = json!({"heads":[&malformed], "roots":[&malformed]});
    assert_eq!(
        conn.execute(
            "UPDATE workspace_transactions SET before_heads=?1 WHERE transaction_uuid=?2",
            rusqlite::params![heads.to_string(), tip]
        )
        .unwrap(),
        1
    );
    let snapshot = || {
        let read = |sql| conn.query_row(sql, [], |r| r.get::<_, String>(0)).unwrap();
        (
            response(&conn).unwrap(),
            read(
                "SELECT json_group_array(json_array(asset_uuid,revision_digest,generation)) FROM workspace_heads",
            ),
            read(
                "SELECT json_group_array(json_array(transaction_uuid,request_hash,operation,expected_generation,new_generation,before_heads,after_heads,result,request)) FROM workspace_transactions",
            ),
            read(
                "SELECT json_group_array(json_array(position,transaction_uuid)) FROM library_timeline",
            ),
        )
    };
    let projected_child = || {
        conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM revisions WHERE revision_digest=?1)",
            [child.revision_id.as_str()],
            |row| row.get::<_, bool>(0),
        )
        .unwrap()
    };
    assert!(!projected_child());
    // Isolate the positive control. The identical child must stage and receive
    // a projection when the malformed parent is absent.
    let trial = conn.unchecked_transaction().unwrap();
    closure::stage_streaming(
        &trial,
        std::slice::from_ref(&child),
        &BTreeMap::new(),
        limits(),
    )
    .unwrap();
    assert!(projected_child());
    trial.rollback().unwrap();
    assert!(!projected_child());
    let before = snapshot();
    let undo = json!({"action":"undo","store_id":fixture.store,"request_id":Uuid::new_v4(),
        "transaction_id":tip,"expected_generation":state["generation"]});
    let err = crate::library_store::tests::request(&fixture.db, undo).unwrap_err();
    assert_eq!(
        err.to_string(),
        refusal("dependency identity/slot differs from the domain payload").to_string()
    );
    assert!(!projected_child());
    assert_eq!(snapshot(), before);
    eprintln!(
        "Undo refused after child staging: {err}; child projection absent, generation/heads/journal/timeline unchanged"
    );
}
