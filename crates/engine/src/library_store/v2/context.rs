//! Contextual map ownership is not a forward dependency. Index exact revisions,
//! qualify users by current heads, and load only the selected affected owners.
use super::*;
use crate::library_assets::{AssetKind, VerifiedAsset};
use rusqlite::{OptionalExtension, params};

pub(crate) fn retain(
    conn: &Connection,
    reference: &AssetRevisionRef,
    asset: &VerifiedAsset,
) -> Result<(), EngineError> {
    let Some(owner) = target(asset)? else {
        return Ok(());
    };
    conn.execute(
        "INSERT OR IGNORE INTO contextual_users VALUES(?1,?2)",
        params![reference.revision_id.as_str(), owner.to_string()],
    )?;
    Ok(())
}

pub(crate) fn target(asset: &VerifiedAsset) -> Result<Option<Uuid>, EngineError> {
    if asset.revision().kind != AssetKind::PinPadMap {
        return Ok(None);
    }
    asset
        .payload()
        .value()
        .get("part")
        .filter(|v| !v.is_null())
        .map(|value| serde_json::from_value(value.clone()).map_err(EngineError::from))
        .transpose()
}

pub(crate) fn owner(
    conn: &Connection,
    reference: &AssetRevisionRef,
) -> Result<Option<AssetRevisionRef>, EngineError> {
    let owner:Option<String>=conn.query_row(
        "SELECT c.target_part FROM contextual_users c JOIN revisions r ON r.revision_digest=c.owner_revision \
         WHERE c.owner_revision=?1 AND r.asset_uuid=?2",
        params![reference.revision_id.as_str(),reference.asset_id.to_string()],|r|r.get(0)).optional()?;
    owner
        .map(|owner| {
            current(
                conn,
                owner
                    .parse()
                    .map_err(|_| refusal("invalid contextual Part UUID"))?,
            )
        })
        .transpose()
        .map(Option::flatten)
}

pub(crate) fn users(
    conn: &Connection,
    part: Uuid,
    max: usize,
) -> Result<Vec<AssetRevisionRef>, EngineError> {
    let mut statement = conn.prepare(
        "SELECT h.asset_uuid,h.revision_digest FROM contextual_users c \
        JOIN workspace_heads h ON h.revision_digest=c.owner_revision WHERE c.target_part=?1 \
        ORDER BY h.asset_uuid LIMIT ?2",
    )?;
    let mut result = Vec::new();
    for row in statement.query_map(
        params![
            part.to_string(),
            (max.min(i64::MAX as usize - 1) + 1) as i64
        ],
        |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
    )? {
        let (id, digest) = row?;
        if result.len() >= max {
            return Err(refusal(
                "contextual Map users exceed the bounded library job",
            ));
        }
        result.push(AssetRevisionRef {
            asset_id: id
                .parse()
                .map_err(|_| refusal("invalid contextual Map UUID"))?,
            revision_id: AssetDigest::parse(digest)?,
        });
    }
    Ok(result)
}
