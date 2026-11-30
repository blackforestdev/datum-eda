//! The draft index owns no authoritative payload. Reads always verify the
//! selected raw bytes and emitted immutable records use the normal SQL retainers.
use super::*;
use crate::api::native_write::library_asset_adoption::capture::StagedInventory;
use crate::library_assets::{AssetRevision, VerifiedAsset, decode_metadata};
use crate::library_store::{closure, reader, writer};
use crate::substrate::library_asset_operations::{LibraryContent, LibraryRecordType};
use rusqlite::{OptionalExtension, params};

pub(super) struct Inventory<'a> {
    tx: &'a Connection,
    unchanged: std::cell::RefCell<BTreeMap<AssetRevisionRef, VerifiedAsset>>,
    db: Connection,
    limits: LibraryAssetLimits,
}

impl<'a> Inventory<'a> {
    pub(super) fn new(tx: &'a Connection, limits: LibraryAssetLimits) -> Result<Self, EngineError> {
        let db = Connection::open("")?;
        db.execute_batch("BEGIN;
        CREATE TABLE basis(id TEXT PRIMARY KEY,revision TEXT NOT NULL,kind TEXT NOT NULL) WITHOUT ROWID;
        CREATE TABLE padstacks(id TEXT PRIMARY KEY,survivor TEXT NOT NULL) WITHOUT ROWID;
        CREATE TABLE survivors(id TEXT PRIMARY KEY,payload TEXT NOT NULL) WITHOUT ROWID;
        CREATE TABLE content(path TEXT PRIMARY KEY) WITHOUT ROWID;")?;
        Ok(Self {
            tx,
            db,
            limits,
            unchanged: Default::default(),
        })
    }

    pub(super) fn group(&self, head: &AssetRevisionRef, payload: &str) -> Result<(), EngineError> {
        let bytes = reader::read(
            self.tx,
            "content",
            payload,
            self.limits.blob_bytes,
            &mut 0,
            self.limits.total_bytes,
        )?;
        let value = crate::library_store::coalesce::verified_padstack_value(&bytes)?;
        let (_, survivor) = crate::substrate::padstack_content_address::content_identity(&value)?;
        self.db.execute(
            "INSERT INTO padstacks VALUES(?1,?2)",
            params![head.asset_id.to_string(), survivor.to_string()],
        )?;
        self.db.execute(
            "INSERT OR IGNORE INTO survivors VALUES(?1,?2)",
            params![survivor.to_string(), payload],
        )?;
        Ok(())
    }

    pub(super) fn verify_pinned_survivor(&self, id: Uuid) -> Result<(), EngineError> {
        let matches: bool = self.db.query_row(
            "SELECT EXISTS(SELECT 1 FROM padstacks WHERE id=?1 AND survivor=?1)",
            [id.to_string()],
            |r| r.get(0),
        )?;
        if !matches {
            return Err(refusal(
                "pinned identity cannot become a different content-class survivor",
            ));
        }
        Ok(())
    }

    pub(super) fn for_each_survivor(
        &self,
        mut visit: impl FnMut(Uuid, String) -> Result<(), EngineError>,
    ) -> Result<(), EngineError> {
        let mut stmt = self
            .db
            .prepare("SELECT id,payload FROM survivors ORDER BY id")?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            let survivor: Uuid = id
                .parse()
                .map_err(|_| refusal("invalid survivor identity"))?;
            let digest: String = row.get(1)?;
            let bytes = reader::read(
                self.tx,
                "content",
                &digest,
                self.limits.blob_bytes,
                &mut 0,
                self.limits.total_bytes,
            )?;
            let mut value: Value = serde_json::from_slice(&bytes)?;
            let object = value
                .as_object_mut()
                .ok_or_else(|| refusal("padstack payload is not a JSON object"))?;
            object.insert("name".into(), json!(""));
            object.insert("uuid".into(), json!(survivor));
            visit(survivor, serde_json::to_string(&value)?)?;
        }
        Ok(())
    }

    pub(super) fn set_base(
        &self,
        r: &AssetRevisionRef,
        kind: AssetKind,
    ) -> Result<(), EngineError> {
        self.db.execute(
            "INSERT OR REPLACE INTO basis VALUES(?1,?2,?3)",
            params![
                r.asset_id.to_string(),
                r.revision_id.as_str(),
                serde_json::to_string(&kind)?
            ],
        )?;
        Ok(())
    }

    pub(super) fn retain_unchanged(&self) -> Result<(), EngineError> {
        let mut batch = self.unchanged.borrow_mut();
        if !batch.is_empty() {
            writer::projection::retain(self.tx, &batch)?;
            batch.clear();
        }
        Ok(())
    }

    pub(super) fn check_basis(&self) -> Result<Vec<AssetRevisionRef>, EngineError> {
        // Original revise_inventory inspects all basis revisions in sorted root
        // order before editing any. Keep its depth/revisit and revision gates,
        // including a survivor that shadows a previously selected identity.
        let mut roots = Vec::new();
        let mut done = BTreeSet::new();
        let mut stmt = self
            .db
            .prepare("SELECT id,revision,kind FROM basis ORDER BY id")?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            let r = AssetRevisionRef {
                asset_id: id.parse().map_err(|_| refusal("invalid basis UUID"))?,
                revision_id: AssetDigest::parse(row.get(1)?)?,
            };
            let kind: String = row.get(2)?;
            self.walk(
                &r,
                serde_json::from_str(&kind)?,
                &mut done,
                &mut BTreeSet::new(),
            )?;
            roots.push(r);
        }
        Ok(roots)
    }

    fn walk(
        &self,
        r: &AssetRevisionRef,
        kind: AssetKind,
        done: &mut BTreeSet<Uuid>,
        active: &mut BTreeSet<Uuid>,
    ) -> Result<(), EngineError> {
        if done.contains(&r.asset_id) {
            return Ok(());
        }
        if active.len() >= self.limits.depth
            || done.len() + active.len() >= self.limits.files
            || !active.insert(r.asset_id)
        {
            return Err(refusal(
                "closure exceeds the declared node/depth limits or contains a cycle",
            ));
        }
        // Slotless padstacks were already verified in the joint preimage or by
        // create(); every other node takes its edges from the immutable record.
        if kind != AssetKind::Padstack {
            let bytes = reader::read(
                self.tx,
                "records",
                r.revision_id.as_str(),
                self.limits.metadata_bytes,
                &mut 0,
                self.limits.total_bytes,
            )?;
            let rev: AssetRevision = decode_metadata(&bytes, self.limits.metadata_bytes)?;
            for dep in &rev.dependencies {
                let (target, kind) = self
                    .base(dep.target.asset_id)?
                    .filter(|(t, _)| t == &dep.target)
                    .ok_or_else(|| refusal("dependency revision unavailable"))?;
                self.walk(&target, kind, done, active)?;
            }
        }
        active.remove(&r.asset_id);
        done.insert(r.asset_id);
        Ok(())
    }
}

impl StagedInventory for Inventory<'_> {
    fn base(&self, id: Uuid) -> Result<Option<(AssetRevisionRef, AssetKind)>, EngineError> {
        let row: Option<(String, String)> = self
            .db
            .query_row(
                "SELECT revision,kind FROM basis WHERE id=?1",
                [id.to_string()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        row.map(|(rev, kind)| {
            Ok((
                AssetRevisionRef {
                    asset_id: id,
                    revision_id: AssetDigest::parse(rev)?,
                },
                serde_json::from_str(&kind)?,
            ))
        })
        .transpose()
    }

    fn load(&self, r: &AssetRevisionRef) -> Result<VerifiedAsset, EngineError> {
        Ok(closure::exact(self.tx, r, self.limits, &mut 0)?.asset)
    }

    fn edit(&self, base: &VerifiedAsset) -> Result<Option<Value>, EngineError> {
        if base.revision().kind != AssetKind::Footprint {
            return Ok(None);
        }
        let policy = crate::substrate::library_asset_resolver::counter_policy(
            AssetKind::Footprint,
            base.revision().payload_schema_version,
        )?;
        base.payload().verify_materialization(base.payload().value(),policy)
            .map_err(|_|refusal("value-based editing requires a lossless acquired base; original bytes retained"))?;
        let mut value: Value = serde_json::from_slice(base.payload().raw_bytes())?;
        if let Some(pads) = value.get_mut("pads").and_then(Value::as_object_mut) {
            let mut stmt = self
                .db
                .prepare_cached("SELECT survivor FROM padstacks WHERE id=?1")?;
            for pad in pads.values_mut() {
                if let Some(id) = pad
                    .get("padstack")
                    .and_then(Value::as_str)
                    .and_then(|text| text.parse::<Uuid>().ok())
                {
                    let target: String = stmt
                        .query_row([id.to_string()], |r| r.get(0))
                        .optional()?
                        .ok_or_else(|| {
                            refusal("footprint references a padstack with no survivor")
                        })?;
                    pad["padstack"] = json!(target);
                }
            }
        }
        let bytes = serde_json::to_vec(&value)?;
        if bytes.len() > self.limits.blob_bytes {
            return Err(refusal("edited library payload exceeds the service limit"));
        }
        crate::library_assets::verify_native_snapshot(&bytes, &value)?;
        Ok(Some(value))
    }

    fn retain(&self, path: &str, content: &LibraryContent) -> Result<bool, EngineError> {
        match content {
            LibraryContent::Blob { fingerprint, bytes } => {
                writer::retain_content(self.tx, fingerprint, "application/octet-stream", bytes)?
            }
            LibraryContent::Record {
                fingerprint,
                record_type,
                bytes,
            } => {
                let kind = match record_type {
                    LibraryRecordType::Provenance => "provenance",
                    LibraryRecordType::AssetRevision => "asset-revision",
                    _ => return Err(refusal("unexpected remap record type")),
                };
                writer::retain_record(self.tx, fingerprint, kind, bytes)?;
            }
        }
        Ok(self
            .db
            .execute("INSERT OR IGNORE INTO content VALUES(?1)", [path])?
            == 1)
    }

    fn unchanged(&self, asset: VerifiedAsset) -> Result<(), EngineError> {
        // These bases are sealed before the common head switch. Relationships
        // target deferred revision identities; their owner record already exists.
        let mut batch = self.unchanged.borrow_mut();
        batch.insert(asset.reference().clone(), asset);
        if batch.len() == 16 {
            writer::projection::retain(self.tx, &batch)?;
            batch.clear();
        }
        Ok(())
    }
    fn verified(&self, asset: &VerifiedAsset) -> Result<(), EngineError> {
        crate::substrate::library_asset_resolver::release::validate_models(asset)?;
        crate::library_store::courtyard_migration::retain(self.tx, asset)
    }
}
