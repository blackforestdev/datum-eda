//! Cross-batch regression controls for the PM071 streamed-resolution fixes:
//! operation-wide admission accounting must hold across validate_streaming's
//! bounded batches, not restart per batch.
use super::*;

fn make_unit(f: &Fixture, index: usize) -> AssetRevisionRef {
    // Independent single-asset Unit (empty closure): a distinct validation root
    // that occupies exactly one admission slot.
    let pins = json!({
        Uuid::new_v4().to_string(): {"name": format!("P{index}"), "electrical_type": "Output"}
    });
    let uid = Uuid::new_v4();
    commit_form(
        f,
        &definition(
            "units",
            uid,
            json!({"name": format!("admission-unit-{index}"), "pins": pins}),
        ),
        None,
    );
    current(f, uid)
}

#[test]
fn operation_wide_admission_rejects_more_distinct_roots_than_files_across_batches() {
    // 25 independent valid roots, files = 20. validate_streaming chunks into
    // 16-root batches: batch 1 (16) and batch 2 (9) each fit the limit alone, so
    // per-batch admission (the cross-batch defect) would accept. The shared
    // StreamAccount counts distinct assets operation-wide and must reject.
    let f = fixture();
    let roots: Vec<AssetRevisionRef> = (0..25).map(|index| make_unit(&f, index)).collect();
    let conn = open(&f.db, f.store, false).unwrap();
    let limits = crate::substrate::library_asset_resolver::LibraryAssetLimits {
        metadata_bytes: 1_000_000,
        blob_bytes: 1_000_000,
        files: 20,
        depth: 100,
        total_bytes: 10_000_000,
    };
    let error = super::closure::validate_streaming(
        &conn,
        &roots,
        &std::collections::BTreeMap::new(),
        limits,
    )
    .expect_err("operation-wide admission must reject 25 distinct roots over files=20");
    assert!(
        error.to_string().contains("exceeds host policy"),
        "unexpected error: {error}"
    );

    // Control: the same roots under a limit that admits all 25 pass (the account
    // rejects only on genuine operation-wide overflow, not per batch).
    let generous = crate::substrate::library_asset_resolver::LibraryAssetLimits {
        files: 1000,
        ..limits
    };
    super::closure::validate_streaming(&conn, &roots, &std::collections::BTreeMap::new(), generous)
        .expect("25 distinct roots are admitted under files=1000");
}
