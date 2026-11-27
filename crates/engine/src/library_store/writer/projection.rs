//! Checked relational identities and discardable query projections.
use super::*;
use crate::{
    library_assets::{ClosureLimits, inspect_closure},
    substrate::library_asset_resolver::release::LibraryReleaseSnapshot,
};

pub(in crate::library_store) fn update(
    conn: &Connection,
    snapshot: &LibraryReleaseSnapshot,
    generation: u64,
) -> Result<(), EngineError> {
    retain(conn, &snapshot.assets)?;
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
        project(conn, reference, asset, generation)?;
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

pub(crate) fn retain(
    conn: &Connection,
    assets: &std::collections::BTreeMap<AssetRevisionRef, crate::library_assets::VerifiedAsset>,
) -> Result<(), EngineError> {
    retain_identities(conn, assets)?;
    retain_relationships(conn, assets)
}

pub(crate) fn retain_identities(
    conn: &Connection,
    assets: &std::collections::BTreeMap<AssetRevisionRef, crate::library_assets::VerifiedAsset>,
) -> Result<(), EngineError> {
    super::super::courtyard_migration::upgrade_writable_projection(conn)?;
    for (reference, asset) in assets {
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
        super::super::revision_sequence::check_retained(conn, reference, revision)?;
        super::super::courtyard_migration::retain(conn, asset)?;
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
        if super::super::schema_v2::version(conn)? == 2 {
            super::super::v2::identities::retain(conn, reference, asset)?;
            super::super::v2::context::retain(conn, reference, asset)?;
        }
    }
    Ok(())
}

pub(crate) fn retain_relationships(
    conn: &Connection,
    assets: &std::collections::BTreeMap<AssetRevisionRef, crate::library_assets::VerifiedAsset>,
) -> Result<(), EngineError> {
    for (reference, asset) in assets {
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
    Ok(())
}
pub(crate) fn project(
    conn: &Connection,
    reference: &AssetRevisionRef,
    asset: &crate::library_assets::VerifiedAsset,
    generation: u64,
) -> Result<(), EngineError> {
    conn.execute(
        "DELETE FROM search_documents WHERE asset_uuid=?1",
        [reference.asset_id.to_string()],
    )?;
    conn.execute(
        "DELETE FROM properties WHERE asset_uuid=?1",
        [reference.asset_id.to_string()],
    )?;
    project_document(conn, reference, asset, generation)?;
    let value = asset.payload().value();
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
    if asset.revision().kind == crate::library_assets::AssetKind::Part {
        for (key, raw) in value["parametric"].as_object().into_iter().flatten() {
            if raw.is_string() {
                continue;
            }
            let parameter: crate::pool::parametric::DefinedParameter =
                serde_json::from_value(raw.clone())?;
            conn.execute(
                "INSERT INTO properties VALUES(?1,?2,?3,1,'parameter',?4,?5)",
                params![
                    reference.asset_id.to_string(),
                    reference.revision_id.as_str(),
                    key,
                    parameter.unit(),
                    serde_json::to_string(&parameter)?
                ],
            )?;
        }
    }
    Ok(())
}

pub(crate) fn project_document(
    conn: &Connection,
    reference: &AssetRevisionRef,
    asset: &crate::library_assets::VerifiedAsset,
    generation: u64,
) -> Result<(), EngineError> {
    let value = asset.payload().value();
    let name = value["name"]
        .as_str()
        .filter(|name| !name.trim().is_empty())
        .map(str::to_owned)
        .or_else(|| {
            (asset.revision().kind == crate::library_assets::AssetKind::Part)
                .then(|| crate::api::native_write::library_definition::part_display_identity(value))
                .flatten()
        })
        .unwrap_or_else(|| format!("{:?} {}", asset.revision().kind, reference.asset_id));
    let supplemental =
        super::super::search_metadata::description(conn, &reference.asset_id.to_string(), &name)?;
    let description = value["description"]
        .as_str()
        .filter(|text| !text.is_empty())
        .unwrap_or(&supplemental);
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
    Ok(())
}
