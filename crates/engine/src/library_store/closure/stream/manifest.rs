//! Feed the canonical V1 envelope to the original record hash one inventory
//! entry at a time. Sorted SQLite cursors replace the resident inventory arrays.
use super::*;
use crate::library_assets::RecordDomain;
use serde::Serialize;
use sha2::{Digest, Sha256};

struct Encoding {
    hash: Sha256,
    length: usize,
}

impl Encoding {
    fn new(domain: RecordDomain) -> Self {
        Self {
            hash: domain.hasher(),
            length: 0,
        }
    }

    fn push(&mut self, bytes: &[u8]) -> Result<(), EngineError> {
        self.length = self
            .length
            .checked_add(bytes.len())
            .ok_or_else(|| refusal("selected metadata length overflows"))?;
        self.hash.update(bytes);
        Ok(())
    }

    fn element(&mut self, value: &impl Serialize) -> Result<(), EngineError> {
        let bytes = encode_metadata(value)?;
        // Items are embedded JSON values. The metadata record terminator
        // belongs only to the complete top-level array or object.
        self.push(
            bytes
                .strip_suffix(b"\n")
                .ok_or_else(|| refusal("missing canonical metadata terminator"))?,
        )
    }
}

impl Stream {
    fn references(&self, query: &str, out: &mut Encoding) -> Result<(), EngineError> {
        let mut stmt = self.db.prepare(query)?;
        let mut rows = stmt.query([])?;
        out.push(b"[")?;
        let mut first = true;
        while let Some(row) = rows.next()? {
            if !first {
                out.push(b",")?;
            }
            first = false;
            let id: String = row.get(0)?;
            out.element(&AssetRevisionRef {
                asset_id: Uuid::parse_str(&id).map_err(|_| refusal("invalid closure UUID"))?,
                revision_id: AssetDigest::parse(row.get(1)?)?,
            })?;
        }
        out.push(b"]")
    }

    fn inventory(&self, blobs: bool, out: &mut Encoding) -> Result<(), EngineError> {
        let sql = if blobs {
            "SELECT digest,length FROM blobs ORDER BY digest"
        } else {
            "SELECT digest,kind FROM objects ORDER BY digest"
        };
        let mut stmt = self.db.prepare(sql)?;
        let mut rows = stmt.query([])?;
        out.push(b"[")?;
        let mut first = true;
        while let Some(row) = rows.next()? {
            if !first {
                out.push(b",")?;
            }
            first = false;
            let digest = AssetDigest::parse(row.get(0)?)?;
            if blobs {
                out.element(&BlobEntry {
                    digest,
                    byte_length: row.get(1)?,
                    media_type: "application/octet-stream".into(),
                })?;
            } else {
                let kind: String = row.get(1)?;
                out.element(&ObjectEntry {
                    digest,
                    kind: serde_json::from_str(&kind)?,
                })?;
            }
        }
        out.push(b"]")
    }

    pub(super) fn check_manifest(
        &self,
        conn: &Connection,
        limits: LibraryAssetLimits,
        used: usize,
    ) -> Result<(), EngineError> {
        let text: String = conn.query_row(
            "SELECT catalog FROM store_metadata WHERE singleton=1",
            [],
            |r| r.get(0),
        )?;
        let catalog: LibraryDiscovery = decode_metadata(text.as_bytes(), limits.metadata_bytes)?;
        let mut closure = Encoding::new(RecordDomain::Closure);
        self.references("SELECT id,revision FROM nodes ORDER BY id", &mut closure)?;
        closure.push(b"\n")?;
        let digest = AssetDigest::finish_record(closure.hash);
        let release_id = Uuid::parse_str(&digest.hex()[..32])
            .map_err(|_| refusal("invalid selected closure digest"))?;
        let envelope = LibraryReleaseManifest {
            schema_version: 1,
            collection_id: catalog.collection_id,
            release_id,
            publisher: Actor {
                recorded_id: None,
                display_name: None,
                verification_evidence: vec![],
            },
            profile: PROFILE.into(),
            roots: vec![],
            closure_digest: digest,
            objects: vec![],
            blobs: vec![],
            publication_record_refs: vec![],
            extensions: None,
        };
        let fields: BTreeMap<String, serde_json::Value> =
            serde_json::from_slice(&encode_metadata(&envelope)?)?;
        let mut out = Encoding::new(RecordDomain::ReleaseManifest);
        out.push(b"{")?;
        for (i, (name, value)) in fields.into_iter().enumerate() {
            if i > 0 {
                out.push(b",")?;
            }
            out.element(&name)?;
            out.push(b":")?;
            match name.as_str() {
                "roots" => {
                    self.references("SELECT id,revision FROM roots ORDER BY id", &mut out)?
                }
                "blobs" => self.inventory(true, &mut out)?,
                "objects" => self.inventory(false, &mut out)?,
                _ => out.element(&value)?,
            }
        }
        out.push(b"}\n")?;
        let fits = used
            .checked_add(text.len())
            .and_then(|n| n.checked_add(out.length))
            .is_some_and(|n| n <= limits.total_bytes);
        if out.length > limits.metadata_bytes || !fits {
            return Err(refusal(
                "selected closure metadata exceeds host resource policy",
            ));
        }
        let fingerprint = AssetDigest::finish_record(out.hash);
        if self.db.query_row(
            "SELECT EXISTS(SELECT 1 FROM objects WHERE digest=?1)",
            [fingerprint.as_str()],
            |r| r.get::<_, bool>(0),
        )? {
            return Err(refusal("release manifest may not inventory itself"));
        }
        Ok(())
    }
}
