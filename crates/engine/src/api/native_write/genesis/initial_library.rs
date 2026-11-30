//! Empty, project-owned library published with the brand-new staged product project.
use super::*;
use crate::{
    library_assets::lock::LOCK_RELATIVE_PATH,
    substrate::library_asset_operations::{CATALOG_RELATIVE_PATH, empty},
};

pub(super) fn require_fresh_root(root: &Path) -> Result<(), EngineError> {
    match std::fs::symlink_metadata(root) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Ok(metadata) if metadata.is_dir() && std::fs::read_dir(root)?.next().is_none() => Ok(()),
        Ok(_) => Err(EngineError::Validation(
            "New Project requires a fresh destination".into(),
        )),
        Err(error) => Err(error.into()),
    }
}

pub(super) fn write(root: &Path, project: Uuid) -> Result<Vec<PathBuf>, EngineError> {
    let (state, release) = empty::genesis(project)?;
    let content_path = release.relative_path()?;
    let mut paths = Vec::new();
    for (relative, bytes) in [
        (content_path.as_str(), release.bytes()),
        (LOCK_RELATIVE_PATH, &state.lock),
        (CATALOG_RELATIVE_PATH, &state.catalog),
    ] {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().expect("library paths have a parent"))?;
        write_genesis_bytes(&path, bytes)?;
        paths.push(path);
    }
    Ok(paths)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::native_write::{
        self as native, library, library_assets, registry::NativeWriteContext,
    };
    use crate::substrate::CommitSource;
    use serde_json::json;

    #[test]
    fn fresh_product_library_follows_host_support_and_replays_its_first_managed_edit() {
        const CHILD: &str = "DATUM_GENESIS_PROFILE_TEST_CHILD";
        const TEST: &str = "api::native_write::genesis::initial_library::tests::fresh_product_library_follows_host_support_and_replays_its_first_managed_edit";
        let Some(mode) = std::env::var_os(CHILD) else {
            let dir = native::test_support::temp_project_root("genesis_policy");
            let policy = dir.join("policy.json");
            std::fs::write(&policy, br#"{"metadata_bytes":1048576,"blob_bytes":1048576,"files":100,"depth":20,"total_bytes":16777216}"#).unwrap();
            for mode in ["absent", "invalid", "managed"] {
                let mut cmd = std::process::Command::new(std::env::current_exe().unwrap());
                cmd.args(["--exact", TEST, "--nocapture"])
                    .env(CHILD, mode)
                    .env("XDG_CONFIG_HOME", &dir)
                    .env("XDG_CONFIG_DIRS", &dir)
                    .env_remove("DATUM_LIBRARY_RESOURCE_POLICY_FILE");
                if mode != "absent" {
                    cmd.env(
                        "DATUM_LIBRARY_RESOURCE_POLICY_FILE",
                        if mode == "managed" {
                            policy.clone()
                        } else {
                            dir.join("missing")
                        },
                    );
                }
                let output = cmd.output().unwrap();
                assert!(
                    output.status.success()
                        && String::from_utf8_lossy(&output.stdout).contains("1 passed"),
                    "{mode}: {}{}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
            }
            std::fs::remove_dir_all(dir).unwrap();
            return;
        };
        let root = native::test_support::temp_project_root("genesis_library");
        let seed = crate::preferences::factory_units_seed();
        let made = bootstrap_native_project_with_units_receipt_value(
            &root,
            GenesisSpec {
                project_name: "Initial Library".into(),
                existing_ids: None,
            },
            seed.profile,
            serde_json::to_value(seed.receipt).unwrap(),
        );
        if mode == "invalid" {
            assert!(made.is_err());
            assert!(!root.join("project.json").exists());
            std::fs::remove_dir_all(root).unwrap();
            return;
        }
        made.unwrap();
        let mut model = ProjectResolver::new(&root).resolve().unwrap();
        assert!(model.journal.is_empty());
        if mode == "absent" {
            assert_eq!(model.project.schema_version, Some(1));
            assert!(!root.join("library").exists());
            std::fs::remove_dir_all(root).unwrap();
            return;
        }
        assert_eq!(model.project.schema_version, Some(2));
        let inspect = |model: &crate::substrate::DesignModel| {
            library_assets::inspect_local_library(&NativeWriteContext {
                model,
                project_root: &root,
            })
            .unwrap()
        };
        let initial = inspect(&model);
        assert_eq!(initial["managed"], true);
        assert_eq!(initial["available_assets"], json!([]));
        let unit = Uuid::new_v4();
        let prov = || {
            native::WriteProvenance::new("test", CommitSource::Test, "Author first library unit")
        };
        let write = library::build_pool_library_write(
            &model,
            prov(),
            Some("pool"),
            vec![library::PoolLibraryOperationSpec::Create {
                target: library::PoolLibraryObjectTarget::new("pool", "units", unit),
                object: library::pool_unit_payload(unit, "Unit", ""),
            }],
        )
        .unwrap();
        native::commit_prepared(&mut model, &root, write).unwrap();
        let change = library_assets::prepare_library_change(&NativeWriteContext{model:&model,project_root:&root},prov(),
            json!({"action":"save_candidate","request":{"expected_catalog":initial["catalog_manifest"],"change":{"action":"capture_native","asset_id":unit}}})).unwrap();
        native::commit_prepared(&mut model, &root, change.prepared).unwrap();
        let mut reopened = ProjectResolver::new(&root).resolve().unwrap();
        assert_eq!(reopened.journal.len(), 2);
        let after = inspect(&reopened)["catalog_manifest"].clone();
        assert_ne!(after, initial["catalog_manifest"]);
        reopened.commit_journal_undo(&root, prov().into()).unwrap();
        assert_eq!(
            inspect(&reopened)["catalog_manifest"],
            initial["catalog_manifest"]
        );
        reopened.commit_journal_redo(&root, prov().into()).unwrap();
        let restored = ProjectResolver::new(&root).resolve().unwrap();
        assert_eq!(inspect(&restored)["catalog_manifest"], after);
        // A later valid catalog must not stand in for this Project's genesis.
        assert_tampered_origin_refused(
            &root,
            |op| {
                let LibraryAssetOperation::SetState {
                    previous, state, ..
                } = op
                else {
                    panic!("first managed change must set the library state");
                };
                assert_ne!(previous.catalog, state.catalog);
                previous.catalog.clone_from(&state.catalog);
            },
            "First managed library transition differs from the Project genesis baseline",
        );

        let legacy = native::test_support::temp_project_root("legacy_library_origin");
        bootstrap_native_project(
            &legacy,
            GenesisSpec {
                project_name: "Existing Project".into(),
                existing_ids: None,
            },
        )
        .unwrap();
        let mut legacy_model = ProjectResolver::new(&legacy).resolve().unwrap();
        let adoption = library_assets::prepare_library_change(
            &NativeWriteContext {
                model: &legacy_model,
                project_root: &legacy,
            },
            prov(),
            json!({"action":"adopt_profile"}),
        )
        .unwrap();
        native::commit_prepared(&mut legacy_model, &legacy, adoption.prepared).unwrap();
        assert_eq!(
            ProjectResolver::new(&legacy)
                .resolve()
                .unwrap()
                .project
                .schema_version,
            Some(2)
        );
        assert_tampered_origin_refused(
            &legacy,
            |op| {
                let LibraryAssetOperation::AdoptProfile { preimage, .. } = op else {
                    panic!("legacy upgrade must start with profile adoption");
                };
                let mut header: serde_json::Value = serde_json::from_str(preimage).unwrap();
                header["uuid"] = json!(Uuid::new_v4());
                *preimage = serde_json::to_string(&header).unwrap();
            },
            "recorded library baseline is not the owning version1 header",
        );
        assert_tampered_origin_refused(
            &legacy,
            |op| {
                *op = LibraryAssetOperation::RefuseProfileInverse {
                    project_id: legacy_model.project.project_id,
                }
            },
            "library profile inverse cannot start Project history",
        );
        std::fs::remove_dir_all(legacy).unwrap();
        std::fs::remove_dir_all(root).unwrap();
    }
    use crate::substrate::library_asset_operations::LibraryAssetOperation;

    /// Alter only the first library operation on an already promoted tip.
    /// The current Project files and their recorded revisions stay intact.
    fn assert_tampered_origin_refused(
        root: &Path,
        tamper: impl FnOnce(&mut LibraryAssetOperation),
        expected: &str,
    ) {
        let path = crate::substrate::transaction_journal_path(root);
        let original = std::fs::read_to_string(&path).unwrap();
        let mut lines = original.lines().map(str::to_owned).collect::<Vec<_>>();
        let mut tamper = Some(tamper);
        for line in &mut lines {
            let mut record: crate::substrate::TransactionRecord =
                serde_json::from_str(line).unwrap();
            if let Some(operation) = record.operations.iter_mut().find_map(|op| match op {
                crate::substrate::Operation::LibraryAssets { operation } => Some(operation),
                _ => None,
            }) {
                tamper.take().unwrap()(operation);
                *line = serde_json::to_string(&record).unwrap();
                break;
            }
        }
        assert!(
            tamper.is_none(),
            "fixture requires promoted library history"
        );
        std::fs::write(&path, format!("{}\n", lines.join("\n"))).unwrap();
        let refusal = ProjectResolver::new(root).resolve().unwrap_err();
        assert!(refusal.to_string().contains(expected), "{refusal}");
        std::fs::write(path, original).unwrap();
    }
}
