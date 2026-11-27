use super::*;
pub(super) fn validate_schema_version(
    issues: &mut Vec<NativeProjectValidationIssueView>,
    subject: String,
    schema_version: u32,
) {
    if schema_version != SUPPORTED_NATIVE_SCHEMA_VERSION {
        push_issue(
            issues,
            "error",
            "invalid_schema_version",
            subject,
            format!(
                "unsupported schema_version {}; expected {}",
                schema_version, SUPPORTED_NATIVE_SCHEMA_VERSION
            ),
        );
    }
}

pub(super) fn validate_manifest(
    model: &DesignModel,
    root: &Path,
    manifest: &NativeProjectManifest,
    issues: &mut Vec<NativeProjectValidationIssueView>,
) {
    // ProjectResolver authenticates the managed manifest and its matching library lock.
    let managed = manifest.schema_version == 2
        && model
            .source_shards
            .iter()
            .any(|s| s.kind == SourceShardKind::LibraryLock);
    if !managed {
        validate_schema_version(
            issues,
            relative_subject(root, &root.join("project.json")),
            manifest.schema_version,
        );
    }
}

pub(super) fn validate_board(
    root: &Path,
    path: &Path,
    board: &NativeBoardRoot,
    issues: &mut Vec<NativeProjectValidationIssueView>,
) {
    if !(1..=4).contains(&board.schema_version) {
        validate_schema_version(issues, relative_subject(root, path), board.schema_version);
    }
}
