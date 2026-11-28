//! Trusted override/cached configuration tests use isolated subprocess state.
use super::*;
use crate::api::native_write::test_support::temp_project_root;

#[test]
fn host_policy_requires_all_declared_integer_fields_and_no_extra_input() {
    let valid = json!({"metadata_bytes":8,"blob_bytes":16,"files":3,"depth":2,"total_bytes":4});
    let parse = |v: &Value| read_host_policy(serde_json::to_vec(v).unwrap().as_slice());
    assert_eq!(parse(&valid).unwrap().files, 3);
    for field in [
        "metadata_bytes",
        "blob_bytes",
        "files",
        "depth",
        "total_bytes",
    ] {
        let mut missing = valid.clone();
        missing.as_object_mut().unwrap().remove(field);
        assert!(parse(&missing).is_err());
        for invalid in [json!(-1), json!(1.5), json!("4"), Value::Null] {
            let mut changed = valid.clone();
            changed[field] = invalid;
            assert!(parse(&changed).is_err());
        }
    }
    let mut extra = valid;
    extra["enable"] = json!(true);
    assert!(parse(&extra).is_err());
    assert!(read_host_policy(br#"{"metadata_bytes":1,"metadata_bytes":2,"blob_bytes":1,"files":1,"depth":1,"total_bytes":1}"#.as_slice()).is_err());
}

#[test]
fn trusted_host_policy_is_explicit_and_process_local() {
    const CHILD: &str = "DATUM_LIBRARY_HOST_POLICY_TEST_CHILD";
    const POLICY: &str = "DATUM_LIBRARY_RESOURCE_POLICY_FILE";
    const NAME: &str = "api::native_write::library_assets::host_policy_tests::trusted_host_policy_is_explicit_and_process_local";
    if let Ok(mode) = std::env::var(CHILD) {
        use crate::substrate::library_asset_resolver::server_policy;
        match mode.as_str() {
            "absent" => {
                assert!(!initialize_library_service_from_environment().unwrap());
                assert!(server_policy().is_err());
            }
            "zero" | "zero_cached" | "zero_system" => {
                assert!(initialize_library_service_from_environment().is_err());
                assert!(server_policy().is_err());
            }
            "valid" | "cached" | "system" => {
                assert!(initialize_library_service_from_environment().unwrap());
                assert_eq!(
                    server_policy().unwrap(),
                    LibraryAssetLimits {
                        metadata_bytes: 4,
                        blob_bytes: 4,
                        files: 3,
                        depth: 2,
                        total_bytes: 4,
                    }
                );
                if mode == "system" {
                    assert!(install_library_host_policy(server_policy().unwrap()).is_err());
                }
                assert!(initialize_library_service_from_environment().unwrap());
            }
            _ => panic!("unexpected child mode"),
        }
        return;
    }
    let root = temp_project_root("host_policy_control");
    std::fs::create_dir_all(&root).unwrap();
    let policy = |path: &std::path::Path, files: usize| {
        // Schema/initialization controls only, never production budgets.
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            path,
            serde_json::to_vec(&json!({
                "metadata_bytes":8,"blob_bytes":16,"files":files,"depth":2,"total_bytes":4
            }))
            .unwrap(),
        )
        .unwrap();
    };
    // Each row supplies the file count at each location. Zero is an invalid policy.
    let valid = Some(3);
    let zero = Some(0);
    for (mode, explicit, cached, first, second) in [
        ("absent", None, None, None, None),
        ("valid", valid, zero, None, None),
        ("zero", zero, valid, None, None),
        ("cached", None, valid, zero, None),
        ("zero_cached", None, zero, valid, None),
        ("system", None, None, valid, zero),
        ("zero_system", None, None, zero, valid),
    ] {
        let path = root.join(format!("{mode}.json"));
        let config = root.join(format!("config-{mode}"));
        let system = root.join(format!("system-{mode}"));
        let fallback = root.join(format!("fallback-{mode}"));
        let relative = "datum/library-resource-policy.json";
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command
            .args(["--exact", NAME, "--nocapture"])
            .env(CHILD, mode)
            .env("XDG_CONFIG_HOME", &config)
            .env(
                "XDG_CONFIG_DIRS",
                std::env::join_paths([&system, &fallback]).unwrap(),
            )
            .env_remove(POLICY);
        for (dir, files) in [(&config, cached), (&system, first), (&fallback, second)] {
            if let Some(files) = files {
                policy(&dir.join(relative), files);
            }
        }
        if let Some(files) = explicit {
            policy(&path, files);
            command.env(POLICY, &path);
        }
        let output = command.output().unwrap();
        assert!(
            output.status.success() && String::from_utf8_lossy(&output.stdout).contains("1 passed"),
            "{mode}: {}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    std::fs::remove_dir_all(root).unwrap();
}
