//! Checked relational identities and discardable query projections.
use super::*;
use crate::{
    library_assets::{ClosureLimits, inspect_closure},
    substrate::library_asset_resolver::release::LibraryReleaseSnapshot,
};

pub(super) fn update(
    conn: &Connection,
    snapshot: &LibraryReleaseSnapshot,
    generation: u64,
) -> Result<(), EngineError> {
    for (reference, asset) in &snapshot.assets {
        let revision = asset.revision();
        let kind = serde_json::to_value(revision.kind)?
            .as_str()
            .unwrap()
            .to_owned();
        let prior: Option<String> = conn
            .query_row(
                "SELECT kind FROM assets WHERE asset_uuid=?1",
                [reference.asset_id.to_string()],
                |r| r.get(0),
            )
            .optional()?;
        if prior.as_ref().is_some_and(|p| p != &kind) {
            return Err(refusal("asset kind conflicts with retained identity"));
        }
        conn.execute(
            "INSERT OR IGNORE INTO assets VALUES(?1,?2)",
            params![reference.asset_id.to_string(), kind],
        )?;
        conn.execute(
            "INSERT OR IGNORE INTO revisions VALUES(?1,?2,?3,?4,?5)",
            params![
                reference.asset_id.to_string(),
                reference.revision_id.as_str(),
                revision.payload_ref.as_str(),
                revision.provenance_ref.as_str(),
                revision.payload_schema_version
            ],
        )?;
    }
    for (reference, asset) in &snapshot.assets {
        for (ordinal, parent) in asset.revision().parents.iter().enumerate() {
            conn.execute(
                "INSERT OR IGNORE INTO revision_parents VALUES(?1,?2,?3,?4)",
                params![
                    reference.revision_id.as_str(),
                    ordinal as i64,
                    parent.asset_id.to_string(),
                    parent.revision_id.as_str()
                ],
            )?;
        }
        for dep in &asset.revision().dependencies {
            conn.execute(
                "INSERT OR IGNORE INTO dependencies VALUES(?1,?2,?3,?4,?5)",
                params![
                    reference.revision_id.as_str(),
                    serde_json::to_string(&dep.payload_path)?,
                    dep.role,
                    dep.target.asset_id.to_string(),
                    dep.target.revision_id.as_str()
                ],
            )?;
        }
    }
    conn.execute("DELETE FROM workspace_heads", [])?;
    conn.execute("DELETE FROM collection_members", [])?;
    conn.execute("DELETE FROM search_documents", [])?;
    conn.execute("DELETE FROM properties", [])?;
    let limits = crate::substrate::library_asset_resolver::server_policy()?;
    let closure = inspect_closure(
        &snapshot.manifest.roots,
        &snapshot.assets,
        ClosureLimits {
            max_nodes: limits.files,
            max_depth: limits.depth,
        },
    )?;
    for (reference, asset) in closure.assets() {
        conn.execute(
            "INSERT INTO workspace_heads VALUES(?1,?2)",
            params![
                reference.asset_id.to_string(),
                reference.revision_id.as_str()
            ],
        )?;
        let value = asset.payload().value();
        let name = value["name"].as_str().unwrap_or("");
        let description = value["description"].as_str().unwrap_or("");
        let mut text = format!("{name} {description}");
        for key in ["value", "mpn", "manufacturer", "tags", "parametric"] {
            if let Some(v) = value.get(key) {
                text.push(' ');
                text.push_str(&serde_json::to_string(v)?);
            }
        }
        conn.execute(
            "INSERT INTO search_documents VALUES(?1,?2,?3,?4,?5,?6)",
            params![
                reference.asset_id.to_string(),
                reference.revision_id.as_str(),
                generation,
                name,
                description,
                text
            ],
        )?;
        for (key, v) in value.as_object().into_iter().flatten() {
            if v.is_string() || v.is_boolean() || v.is_number() {
                let kind = if v.is_string() {
                    "text"
                } else if v.is_boolean() {
                    "bool"
                } else {
                    "number"
                };
                conn.execute(
                    "INSERT INTO properties VALUES(?1,?2,?3,0,?4,NULL,?5)",
                    params![
                        reference.asset_id.to_string(),
                        reference.revision_id.as_str(),
                        key,
                        kind,
                        serde_json::to_string(v)?
                    ],
                )?;
            }
        }
    }
    for reference in &snapshot.manifest.roots {
        conn.execute(
            "INSERT INTO collection_members VALUES(?1,?2,?3)",
            params![
                snapshot.manifest.collection_id.to_string(),
                reference.asset_id.to_string(),
                reference.revision_id.as_str()
            ],
        )?;
    }
    Ok(())
}
