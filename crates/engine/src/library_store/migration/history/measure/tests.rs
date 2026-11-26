//! Real retained evidence must fit the measured selected-reader envelope.
use super::*;
use crate::library_assets::review::AssetReview;
use crate::library_store::{self, tests::fixture};
use serde_json::json;

#[test]
fn includes_retained_review_evidence_and_reuses_the_exact_job_witness() {
    let f = fixture();
    let (project, _) = super::super::tests::managed(&f);
    let evidence = vec![b'R'; f.payload.len() + 4096];
    let digest = AssetDigest::blob(&evidence);
    let blob_path = project.join(format!("library/blobs/sha256/{}", digest.hex()));
    std::fs::write(&blob_path, &evidence).unwrap();
    let review: AssetReview = serde_json::from_value(json!({"schema_version":1,"review_id":Uuid::new_v4(),
        "subject":f.asset,"closure_digest":AssetDigest::blob(b"historical failed review"),
        "reviewer":{"recorded_id":null,"display_name":null,"verification_evidence":[]},
        "evidence":[{"title":"retained original diagnostic","issuer":null,"document_revision":null,
            "locator":null,"retained_blob":digest,"access_note":null}],
        "rule_profile_refs":[],"result":"failed","recorded_at":null,"supersedes":[],"disposition_refs":[]})).unwrap();
    std::fs::write(
        project.join(format!(
            "library/objects/sha256/{}.json",
            review.fingerprint().unwrap().hex()
        )),
        encode_metadata(&review).unwrap(),
    )
    .unwrap();
    let limits = bounds(&project).unwrap();
    let mut files = vec![];
    let before = enumerate(&project, limits, |file| {
        files.push(file);
        Ok(())
    })
    .unwrap();
    let mut result = Measurements::default();
    let mut measured_witness = Sha256::new();
    observe(&project, &mut result, &mut measured_witness).unwrap();
    assert_eq!(result.max_native_payload_bytes, evidence.len() as u64);
    assert!(result.max_group_charged_bytes > evidence.len() as u64);
    let mut job_witness = Sha256::new();
    super::super::super::history_job::witness(&project, limits, &mut job_witness).unwrap();
    assert_eq!(measured_witness.finalize(), job_witness.finalize());
    let conn = library_store::open(&f.db, f.store, true).unwrap();
    for file in &files {
        retain(&conn, &project, file, limits).unwrap();
    }
    for phase in [NormalizationPhase::Headers, NormalizationPhase::Relations] {
        for file in &files {
            normalize(&conn, file, phase, limits).unwrap();
        }
    }
    let observed = LibraryAssetLimits {
        metadata_bytes: result.max_sealed_metadata_bytes.try_into().unwrap(),
        blob_bytes: result.max_native_payload_bytes.try_into().unwrap(),
        files: result.max_group_inventory_files.try_into().unwrap(),
        depth: result.max_group_forward_depth.try_into().unwrap(),
        total_bytes: result.max_group_charged_bytes.try_into().unwrap(),
    };
    let selected =
        library_store::closure::resolve(&conn, std::slice::from_ref(&f.asset), observed).unwrap();
    let one_byte_short = LibraryAssetLimits {
        total_bytes: observed.total_bytes - 1,
        ..observed
    };
    assert!(
        library_store::closure::resolve(&conn, std::slice::from_ref(&f.asset), one_byte_short)
            .is_err()
    );
    assert_eq!(selected.blobs[&digest], evidence);
    assert_eq!(selected.reviews.len(), 1);
    let mut after_files = vec![];
    let after = enumerate(&project, limits, |file| {
        after_files.push(file);
        Ok(())
    })
    .unwrap();
    assert_eq!(before, after);
    assert_eq!(files, after_files);
    std::fs::remove_file(blob_path).unwrap();
    let error = observe(&project, &mut Measurements::default(), &mut Sha256::new()).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("preflight incomplete: retained evidence blob missing"),
        "{error}"
    );
}
