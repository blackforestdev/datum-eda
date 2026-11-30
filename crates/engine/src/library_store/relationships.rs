//! Qualify a saved Part or Entity edit against its already selected exact SQL sources.
use super::*;
use crate::api::native_write::library_gui::payload::RelationshipEdit;
use crate::library_assets::AssetKind;
use std::collections::BTreeMap;

pub(super) fn validate<'a>(
    conn: &Connection,
    edit: RelationshipEdit,
    primary: Uuid,
    candidate: &Value,
    selected: impl Iterator<Item = (&'a AssetRevisionRef, AssetKind, &'a Value)>,
) -> Result<(), EngineError> {
    let mut graph = crate::pool::LibraryGraph::default();
    let mut counts = BTreeMap::new();
    let mut references = BTreeMap::new();
    for (reference, kind, saved) in selected {
        if let Some(kind) = kind.pool_kind() {
            let id = reference.asset_id;
            let object = if id == primary { candidate } else { saved };
            graph.insert_pool_object(kind, id, format!("sql/{kind}/{id}"), object.clone());
            counts.insert(id, 1);
            references.insert(id, reference);
        }
    }
    edit.validate(primary, candidate, &mut graph, &counts, |owner, member| {
        references
            .get(&owner)
            .is_some_and(|reference| v2::identity_owned(conn, reference, member).unwrap_or(false))
    })
}
