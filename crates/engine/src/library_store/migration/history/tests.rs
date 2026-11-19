//! Candidate heads and active project adoption deliberately differ here.
use super::*;
use crate::library_assets::{
    AssetRevision, PROFILE, encode_metadata, lock::LockedAsset, manifest::ObjectKind,
    review::AssetReview,
};
use crate::library_store::{
    self,
    tests::{Fixture, fixture},
};
use serde_json::json;
use std::path::PathBuf;

pub(in crate::library_store::migration) fn managed(f: &Fixture) -> (PathBuf, AssetRevisionRef) {
    let project = f.root.join("managed-project");
    let library = project.join("library");
    for relative in ["objects/sha256", "blobs/sha256"] {
        std::fs::create_dir_all(library.join(relative)).unwrap();
        for entry in std::fs::read_dir(f.root.join("candidate").join(relative)).unwrap() {
            let entry = entry.unwrap();
            std::fs::copy(entry.path(), library.join(relative).join(entry.file_name())).unwrap();
        }
    }
    let mut catalog: LibraryDiscovery =
        serde_json::from_slice(&std::fs::read(f.root.join("candidate/library.json")).unwrap())
            .unwrap();
    let mut manifest: LibraryReleaseManifest = serde_json::from_slice(
        &std::fs::read(library.join(format!(
            "objects/sha256/{}.json",
            catalog.manifest_ref.hex()
        )))
        .unwrap(),
    )
    .unwrap();
    let adopted_manifest = catalog.manifest_ref.clone();
    let mut revision: AssetRevision = serde_json::from_slice(
        &std::fs::read(library.join(format!("objects/sha256/{}.json", f.asset.revision_id.hex())))
            .unwrap(),
    )
    .unwrap();
    let mut candidate: Value = serde_json::from_slice(&f.payload).unwrap();
    candidate["name"] = json!("New candidate, deliberately not adopted");
    let payload = serde_json::to_vec(&candidate).unwrap();
    revision.payload_ref = AssetDigest::blob(&payload);
    revision.parents = vec![f.asset.clone()];
    let next = revision.reference().unwrap();
    std::fs::write(
        library.join(format!("blobs/sha256/{}", revision.payload_ref.hex())),
        &payload,
    )
    .unwrap();
    std::fs::write(
        library.join(format!("objects/sha256/{}.json", next.revision_id.hex())),
        encode_metadata(&revision).unwrap(),
    )
    .unwrap();
    manifest.roots = vec![next.clone()];
    manifest.closure_digest = AssetDigest::record(
        RecordDomain::Closure,
        &encode_metadata(&manifest.roots).unwrap(),
    );
    for entry in &mut manifest.objects {
        if entry.kind == ObjectKind::AssetRevision {
            entry.digest = next.revision_id.clone();
        }
    }
    manifest.objects.sort_by(|a, b| a.digest.cmp(&b.digest));
    manifest.blobs[0].digest = revision.payload_ref.clone();
    manifest.blobs[0].byte_length = payload.len() as u64;
    catalog.manifest_ref = manifest.fingerprint().unwrap();
    std::fs::write(
        library.join(format!(
            "objects/sha256/{}.json",
            catalog.manifest_ref.hex()
        )),
        encode_metadata(&manifest).unwrap(),
    )
    .unwrap();
    std::fs::write(
        library.join("library.json"),
        encode_metadata(&catalog).unwrap(),
    )
    .unwrap();
    let lock = ProjectLibraryLock {
        schema_version: 1,
        profile: PROFILE.into(),
        bindings: vec![],
        assets: vec![LockedAsset {
            asset: f.asset.clone(),
            local_object_id: f.asset.asset_id,
            source_path: "pool/units/unit.json".into(),
            payload_ref: AssetDigest::blob(&f.payload),
        }],
        source_manifests: vec![adopted_manifest],
        closure_digest: AssetDigest::record(
            RecordDomain::Closure,
            &encode_metadata(&vec![f.asset.clone()]).unwrap(),
        ),
        extensions: None,
    };
    std::fs::write(library.join("lock.json"), encode_metadata(&lock).unwrap()).unwrap();
    std::fs::write(
        project.join("project.json"),
        json!({"schema_version":2,"uuid":Uuid::new_v4(),
        "library_lock":{"path":"library/lock.json","schema_version":1}})
        .to_string(),
    )
    .unwrap();
    std::fs::create_dir_all(project.join("pool/units")).unwrap();
    std::fs::write(project.join("pool/units/unit.json"), &f.payload).unwrap();
    std::fs::write(
        project.join("journal"),
        b"Original Project history, never a library undo step\n",
    )
    .unwrap();
    (project, next)
}

fn inventory(project: &Path, limits: LibraryAssetLimits) -> (HistorySelection, Vec<HistoryFile>) {
    let mut files = vec![];
    let selection = enumerate(project, limits, |file| {
        files.push(file);
        Ok(())
    })
    .unwrap()
    .unwrap();
    (selection, files)
}

#[test]
fn retains_old_active_selection_new_candidate_parents_and_failed_review_exactly() {
    let f = fixture();
    let (project, next) = managed(&f);
    let limits = library_asset_resolver::server_policy().unwrap();
    let evidence_bytes = b"Original failed review diagnostic, not approval";
    let evidence_digest = AssetDigest::blob(evidence_bytes);
    std::fs::write(
        project.join(format!("library/blobs/sha256/{}", evidence_digest.hex())),
        evidence_bytes,
    )
    .unwrap();
    let review: AssetReview =
        serde_json::from_value(json!({"schema_version":1,"review_id":Uuid::new_v4(),
        "subject":f.asset,"closure_digest":AssetDigest::blob(b"old review basis"),
        "reviewer":{"recorded_id":null,"display_name":null,"verification_evidence":[]},
        "evidence":[{"title":"original diagnostic","issuer":null,"document_revision":null,
            "locator":null,"retained_blob":evidence_digest,"access_note":null}],
        "rule_profile_refs":[],"result":"failed","recorded_at":null,
        "supersedes":[],"disposition_refs":[]}))
        .unwrap();
    let review_bytes = encode_metadata(&review).unwrap();
    let review_digest = review.fingerprint().unwrap();
    std::fs::write(
        project.join(format!(
            "library/objects/sha256/{}.json",
            review_digest.hex()
        )),
        &review_bytes,
    )
    .unwrap();
    let mut external_review = review.clone();
    external_review.subject = AssetRevisionRef {
        asset_id: Uuid::new_v4(),
        revision_id: AssetDigest::blob(b"unavailable external review subject"),
    };
    std::fs::write(
        project.join(format!(
            "library/objects/sha256/{}.json",
            external_review.fingerprint().unwrap().hex()
        )),
        encode_metadata(&external_review).unwrap(),
    )
    .unwrap();
    let mut orphan: AssetRevision = serde_json::from_slice(
        &std::fs::read(project.join(format!(
            "library/objects/sha256/{}.json",
            f.asset.revision_id.hex()
        )))
        .unwrap(),
    )
    .unwrap();
    let unavailable_parent = AssetDigest::blob(b"unavailable historical ancestor");
    orphan.parents = vec![AssetRevisionRef {
        asset_id: f.asset.asset_id,
        revision_id: unavailable_parent.clone(),
    }];
    std::fs::write(
        project.join(format!(
            "library/objects/sha256/{}.json",
            orphan.reference().unwrap().revision_id.hex()
        )),
        encode_metadata(&orphan).unwrap(),
    )
    .unwrap();
    let (selection, files) = inventory(&project, limits);
    assert_eq!(selection.catalog_roots, vec![next.clone()]);
    assert_eq!(selection.lock.assets[0].asset, f.asset);
    let before: Vec<_> = files
        .iter()
        .map(|file| {
            (
                file.relative_path.clone(),
                std::fs::read(project.join(&file.relative_path)).unwrap(),
            )
        })
        .collect();
    let conn = library_store::open(&f.db, f.store, true).unwrap();
    for file in &files {
        retain(&conn, &project, file, limits).unwrap();
    }
    for phase in [NormalizationPhase::Headers, NormalizationPhase::Relations] {
        for file in &files {
            normalize(&conn, file, phase, limits).unwrap();
        }
    }
    verify_active(&project, &selection, &conn, limits).unwrap();
    let parent: String = conn
        .query_row(
            "SELECT parent_revision FROM revision_parents WHERE owner_revision=?1",
            [next.revision_id.as_str()],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(parent, f.asset.revision_id.as_str());
    let retained = super::super::super::reader::read(
        &conn,
        "records",
        review_digest.as_str(),
        limits.metadata_bytes,
        &mut 0,
        limits.total_bytes,
    )
    .unwrap();
    assert_eq!(retained, review_bytes);
    let retained_evidence = super::super::super::reader::read(
        &conn,
        "content",
        evidence_digest.as_str(),
        limits.blob_bytes,
        &mut 0,
        limits.total_bytes,
    )
    .unwrap();
    assert_eq!(retained_evidence, evidence_bytes);
    let count: u64 = conn
        .query_row(
            "SELECT count(*) FROM review_subjects WHERE record_digest=?1",
            [review_digest.as_str()],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(count, 1);
    let fabricated: u64 = conn
        .query_row(
            "SELECT count(*) FROM revisions WHERE revision_digest=?1",
            [unavailable_parent.as_str()],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(fabricated, 0);
    for (relative, original) in before {
        assert_eq!(std::fs::read(project.join(relative)).unwrap(), original);
    }
    assert_eq!(
        std::fs::read(project.join("journal")).unwrap(),
        b"Original Project history, never a library undo step\n"
    );
    let raw = super::super::super::closure::exact(&conn, &next, limits, &mut 0).unwrap();
    assert_eq!(raw.asset.revision().parents, vec![f.asset.clone()]);
}

#[test]
fn refuses_frozen_file_and_active_materialization_drift() {
    let f = fixture();
    let (project, _) = managed(&f);
    let limits = library_asset_resolver::server_policy().unwrap();
    let (selection, files) = inventory(&project, limits);
    let conn = library_store::open(&f.db, f.store, true).unwrap();
    let source = files
        .iter()
        .find(|f| f.relative_path == "library/lock.json")
        .unwrap();
    let original = std::fs::read(project.join(&source.relative_path)).unwrap();
    std::fs::write(project.join(&source.relative_path), b"changed").unwrap();
    assert!(retain(&conn, &project, source, limits).is_err());
    std::fs::write(project.join(&source.relative_path), original).unwrap();
    for file in &files {
        retain(&conn, &project, file, limits).unwrap();
    }
    for phase in [NormalizationPhase::Headers, NormalizationPhase::Relations] {
        for file in &files {
            normalize(&conn, file, phase, limits).unwrap();
        }
    }
    verify_active(&project, &selection, &conn, limits).unwrap();
    let mut changed: Value = serde_json::from_slice(&f.payload).unwrap();
    changed["unknown_vendor"]["ordered"] = json!([1, 2, 3]);
    std::fs::write(project.join("pool/units/unit.json"), changed.to_string()).unwrap();
    assert!(verify_active(&project, &selection, &conn, limits).is_err());
}
