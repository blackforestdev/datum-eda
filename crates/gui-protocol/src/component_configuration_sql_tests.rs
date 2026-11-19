//! Saved Project revisions remain authoritative while a SQL browser page is visible.
use super::*;
use crate::library_browser::{LibraryBrowser, database::LibraryDatabase};
use eda_engine::substrate::ProjectResolver;
use std::{path::Path, sync::Arc};

#[test]
fn component_sources_use_project_projection_and_keep_revision_and_ambiguity_guards() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../test-harness/testdata/library/native_authored_baseline_v1");
    let model = ProjectResolver::new(&root).resolve().unwrap();
    let mut browser = LibraryBrowser::capture(Arc::new(model));
    let symbol = browser
        .entries
        .iter()
        .find(|entry| entry.kind == "symbols")
        .unwrap()
        .clone();
    let unit = browser
        .entries
        .iter()
        .find(|entry| entry.kind == "units")
        .unwrap()
        .clone();
    let configuration = ComponentConfiguration::begin(
        LibraryAcquisitionPreview {
            name: symbol.name.clone(),
            source_digest: String::new(),
            source_path: Default::default(),
            unit: unit.raw.clone(),
            symbol: symbol.raw.clone(),
            native_part: None,
            footprint: None,
            notices: Vec::new(),
        },
        None,
        "U1".into(),
        "".into(),
    )
    .unwrap();
    browser.database = Some(LibraryDatabase::new(browser.entries.clone()));
    // A selected SQL closure has raw content but no Project technical revision.
    for entry in &mut browser.entries {
        entry.revision = None;
    }
    assert_eq!(
        captured_object(&browser, symbol.id, "symbols").unwrap(),
        symbol.raw
    );
    configuration.verify_sources(&browser).unwrap();

    let index = browser
        .database
        .as_ref()
        .unwrap()
        .project_entries
        .iter()
        .position(|entry| entry.id == symbol.id)
        .unwrap();
    browser.database.as_mut().unwrap().project_entries[index].revision = None;
    assert!(configuration.verify_sources(&browser).is_err());
    browser.database.as_mut().unwrap().project_entries[index] = symbol.clone();
    browser
        .database
        .as_mut()
        .unwrap()
        .project_entries
        .push(symbol.clone());
    assert!(
        captured_object(&browser, symbol.id, "symbols")
            .unwrap_err()
            .contains("ambiguous")
    );
    browser.database.as_mut().unwrap().project_entries.pop();
    assert!(captured_object(&browser, symbol.id, "footprints").is_err());
}
