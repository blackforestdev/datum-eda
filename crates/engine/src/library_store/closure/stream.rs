//! SQL-backed membership for a joint traversal. Only the current DFS stack,
//! the records for one completed node, and the current graph window hold payloads.
use super::*;
use crate::library_assets::{AssetKind, payload_reference_slots};
use rusqlite::{OptionalExtension, params};

mod manifest;

pub(crate) fn validate_streaming(
    conn: &Connection,
    roots: &[AssetRevisionRef],
    proposed: &BTreeMap<Uuid, AssetRevisionRef>,
    limits: LibraryAssetLimits,
) -> Result<(), EngineError> {
    run(conn, roots, proposed, limits, Mode::Validate).map(drop)
}

pub(crate) fn stage_streaming(
    conn: &Connection,
    roots: &[AssetRevisionRef],
    proposed: &BTreeMap<Uuid, AssetRevisionRef>,
    limits: LibraryAssetLimits,
) -> Result<(), EngineError> {
    run(conn, roots, proposed, limits, Mode::Stage).map(drop)
}

pub(crate) fn validated_basis(
    conn: &Connection,
    roots: &[AssetRevisionRef],
    limits: LibraryAssetLimits,
    mut visit: impl FnMut(AssetRevisionRef, AssetKind) -> Result<(), EngineError>,
) -> Result<(), EngineError> {
    let stream = run(conn, roots, &BTreeMap::new(), limits, Mode::PrepareBasis)?;
    let mut stmt = stream
        .db
        .prepare("SELECT id,revision,kind FROM nodes ORDER BY id")?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let id: String = row.get(0)?;
        let kind: String = row.get(2)?;
        visit(
            AssetRevisionRef {
                asset_id: Uuid::parse_str(&id).map_err(|_| refusal("invalid basis UUID"))?,
                revision_id: AssetDigest::parse(row.get(1)?)?,
            },
            serde_json::from_str(&kind)?,
        )?;
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Validate,
    Stage,
    PrepareBasis,
}

fn run(
    conn: &Connection,
    roots: &[AssetRevisionRef],
    proposed: &BTreeMap<Uuid, AssetRevisionRef>,
    limits: LibraryAssetLimits,
    mode: Mode,
) -> Result<Stream, EngineError> {
    if roots.is_empty() || roots.len() > limits.files {
        return Err(refusal("selected closure needs bounded explicit roots"));
    }
    let mut builder = Builder {
        conn,
        limits,
        used: 0,
        visiting: BTreeSet::new(),
        assets: BTreeMap::new(),
        objects: BTreeMap::new(),
        blobs: BTreeMap::new(),
        reviews: BTreeMap::new(),
        stream: Some(Stream::new(mode)?),
    };
    for root in roots {
        if !builder.stream.as_ref().unwrap().root(root)? {
            return Err(refusal("duplicate closure root"));
        }
        builder.visit(root, 0)?;
    }

    // Freeze each wave before discovering new owners, matching the resident
    // resolver's sorted pending list, including owners discovered transitively.
    loop {
        let index = &builder.stream.as_ref().unwrap().db;
        if index.execute("UPDATE nodes SET wave=1 WHERE wave=0", [])? == 0 {
            break;
        }
        loop {
            let row: Option<(String, String)> = builder
                .stream
                .as_ref()
                .unwrap()
                .db
                .query_row(
                    "SELECT id,owner FROM nodes WHERE wave=1 ORDER BY id LIMIT 1",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            let Some((id, target)) = row else { break };
            let stream = builder.stream.as_ref().unwrap();
            stream
                .db
                .execute("UPDATE nodes SET wave=2 WHERE id=?1", [id])?;
            let target =
                Uuid::parse_str(&target).map_err(|_| refusal("invalid contextual UUID"))?;
            if stream.selected(target)?.is_none() {
                let selected = match proposed.get(&target) {
                    Some(reference) => Some(reference.clone()),
                    None => super::super::v2::current(conn, target)?,
                };
                if let Some(reference) = selected {
                    stream.root(&reference)?;
                    builder.visit(&reference, 0)?;
                }
            }
        }
    }
    let stream = builder.stream.as_ref().unwrap();
    stream.check_manifest(conn, limits, builder.used)?;
    for batch in roots.chunks(16) {
        stream.check_graph(conn, batch, limits)?;
    }
    Ok(builder.stream.take().unwrap())
}

pub(super) struct Stream {
    db: Connection,
    pub(super) stage: bool,
    mode: Mode,
    pub(super) assets: usize,
    pub(super) objects: usize,
    pub(super) reviews: usize,
}

impl Stream {
    fn new(mode: Mode) -> Result<Self, EngineError> {
        // An empty SQLite filename creates a private auto-deleted disk database.
        // It holds only identity and sizing data and shares no store transaction.
        let db = Connection::open("")?;
        db.execute_batch("BEGIN;
            CREATE TABLE nodes(id TEXT PRIMARY KEY, revision TEXT NOT NULL, kind TEXT NOT NULL, owner TEXT, wave INTEGER NOT NULL) WITHOUT ROWID;
            CREATE INDEX pending_owners ON nodes(wave,id) WHERE wave<2;
            CREATE TABLE roots(id TEXT PRIMARY KEY, revision TEXT NOT NULL) WITHOUT ROWID;
            CREATE TABLE objects(digest TEXT PRIMARY KEY, kind TEXT NOT NULL) WITHOUT ROWID;
            CREATE TABLE blobs(digest TEXT PRIMARY KEY, length INTEGER NOT NULL) WITHOUT ROWID;")?;
        Ok(Self {
            db,
            stage: mode != Mode::Validate,
            mode,
            assets: 0,
            objects: 0,
            reviews: 0,
        })
    }

    fn root(&self, root: &AssetRevisionRef) -> Result<bool, EngineError> {
        Ok(self.db.execute(
            "INSERT OR IGNORE INTO roots VALUES(?1,?2)",
            params![root.asset_id.to_string(), root.revision_id.as_str()],
        )? == 1)
    }

    fn selected(&self, id: Uuid) -> Result<Option<AssetRevisionRef>, EngineError> {
        let revision: Option<String> = self
            .db
            .query_row(
                "SELECT revision FROM nodes WHERE id=?1",
                [id.to_string()],
                |r| r.get(0),
            )
            .optional()?;
        revision
            .map(|value| {
                Ok(AssetRevisionRef {
                    asset_id: id,
                    revision_id: AssetDigest::parse(value)?,
                })
            })
            .transpose()
    }

    pub(super) fn contains(&self, reference: &AssetRevisionRef) -> Result<bool, EngineError> {
        match self.selected(reference.asset_id)? {
            None => Ok(false),
            Some(selected) if selected == *reference => Ok(true),
            Some(_) => Err(refusal("conflicting active revisions of one asset")),
        }
    }

    pub(super) fn complete(
        &mut self,
        reference: &AssetRevisionRef,
        asset: &VerifiedAsset,
    ) -> Result<(), EngineError> {
        let owner = super::super::v2::context::target(asset)?.map(|v| v.to_string());
        self.db.execute(
            "INSERT INTO nodes VALUES(?1,?2,?3,?4,?5)",
            params![
                reference.asset_id.to_string(),
                reference.revision_id.as_str(),
                serde_json::to_string(&asset.revision().kind)?,
                owner,
                if owner.is_some() { 0 } else { 2 }
            ],
        )?;
        self.assets += 1;
        Ok(())
    }

    pub(super) fn verify_slots(&self, asset: &VerifiedAsset) -> Result<(), EngineError> {
        let revision = asset.revision();
        let slots = payload_reference_slots(revision.kind, asset.payload().value())?;
        if slots.len() != revision.dependencies.len() {
            return Err(refusal(
                "declared dependencies do not cover the domain reference slots",
            ));
        }
        for (slot, dep) in slots.iter().zip(&revision.dependencies) {
            if slot.path != dep.payload_path
                || slot.target_id != dep.target.asset_id
                || slot.path.last() != Some(&dep.role)
            {
                return Err(refusal(
                    "dependency identity/slot differs from the domain payload",
                ));
            }
            let kind: String = self.db.query_row(
                "SELECT kind FROM nodes WHERE id=?1 AND revision=?2",
                params![
                    dep.target.asset_id.to_string(),
                    dep.target.revision_id.as_str()
                ],
                |r| r.get(0),
            )?;
            if serde_json::from_str::<AssetKind>(&kind)? != slot.kind {
                return Err(refusal("dependency resolves to the wrong asset kind"));
            }
        }
        Ok(())
    }

    pub(super) fn object(
        &mut self,
        digest: &AssetDigest,
        kind: ObjectKind,
    ) -> Result<(), EngineError> {
        let kind_name = serde_json::to_string(&kind)?;
        let added = self.db.execute(
            "INSERT OR IGNORE INTO objects VALUES(?1,?2)",
            params![digest.as_str(), kind_name],
        )?;
        self.objects += added;
        if kind == ObjectKind::Review {
            self.reviews += added;
        }
        Ok(())
    }

    pub(super) fn has_review(&self, digest: &AssetDigest) -> Result<bool, EngineError> {
        Ok(self.db.query_row(
            "SELECT EXISTS(SELECT 1 FROM objects WHERE digest=?1 AND kind=?2)",
            params![digest.as_str(), serde_json::to_string(&ObjectKind::Review)?],
            |r| r.get(0),
        )?)
    }

    pub(super) fn blob(&self, digest: &AssetDigest, len: usize) -> Result<(), EngineError> {
        self.db.execute(
            "INSERT OR IGNORE INTO blobs VALUES(?1,?2)",
            params![digest.as_str(), len],
        )?;
        Ok(())
    }

    pub(super) fn has_blob(&self, digest: &AssetDigest) -> Result<bool, EngineError> {
        Ok(self.db.query_row(
            "SELECT EXISTS(SELECT 1 FROM blobs WHERE digest=?1)",
            [digest.as_str()],
            |r| r.get(0),
        )?)
    }

    pub(super) fn retain(&self, builder: &Builder<'_>) -> Result<(), EngineError> {
        let tx = builder.conn;
        for (digest, bytes) in &builder.blobs {
            super::super::writer::retain_content(
                tx,
                digest.as_str(),
                "application/octet-stream",
                bytes,
            )?;
        }
        for (digest, bytes) in &builder.objects {
            let kind: String = self.db.query_row(
                "SELECT kind FROM objects WHERE digest=?1",
                [digest.as_str()],
                |r| r.get(0),
            )?;
            super::super::writer::retain_record(
                tx,
                digest.as_str(),
                &serde_json::from_str::<String>(&kind)?,
                bytes,
            )?;
        }
        for (digest, review) in &builder.reviews {
            tx.execute(
                "INSERT OR IGNORE INTO review_subjects VALUES(?1,?2,?3)",
                params![
                    digest.as_str(),
                    review.subject.asset_id.to_string(),
                    review.subject.revision_id.as_str()
                ],
            )?;
        }
        // During remap preparation the old inventory is retained here. The
        // candidate builder projects only the final revision for each identity.
        if self.mode == Mode::Stage {
            super::super::writer::projection::retain(tx, &builder.assets)?;
        }
        Ok(())
    }

    fn check_graph(
        &self,
        conn: &Connection,
        batch: &[AssetRevisionRef],
        limits: LibraryAssetLimits,
    ) -> Result<(), EngineError> {
        let mut graph = crate::pool::LibraryGraph::default();
        let mut pending = batch.to_vec();
        let mut seen = BTreeSet::new();
        while let Some(reference) = pending.pop() {
            if !seen.insert(reference.clone()) {
                continue;
            }
            // Replay only immutable, jointly admitted nodes. Physical rereads
            // have their own bounded allocation, independent of logical admission.
            let asset = exact(conn, &reference, limits, &mut 0)?.asset;
            if let Some(owner) = super::super::v2::context::target(&asset)? {
                if let Some(selected) = self.selected(owner)? {
                    pending.push(selected);
                }
            }
            pending.extend(
                asset
                    .revision()
                    .dependencies
                    .iter()
                    .map(|d| d.target.clone()),
            );
            if let Some(kind) = asset.revision().kind.pool_kind() {
                graph.insert_pool_object(
                    kind,
                    reference.asset_id,
                    reference.asset_id.to_string(),
                    asset.payload().engineering_view_arc(),
                );
            }
        }
        let report = graph.validation_report();
        if !report.valid {
            return Err(refusal(format!(
                "selected native graph invalid: {:?}",
                report.diagnostics
            )));
        }
        Ok(())
    }
}
