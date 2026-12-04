//! Emit native canonical JSON directly from a borrowed source value. Sort map
//! keys at each level without cloning a complete shard or buffering its bytes.
use super::{
    AlgorithmQualifiedDigest, EngineError, RevisionAuthorityStore, digest_hex, sync_parent,
};
use crate::revision::canonical::digest_reader;
use serde::{Serialize, Serializer};
use serde_json::Value;
use std::{
    fs::{self, File, OpenOptions},
    io::{BufWriter, Write},
    path::Path,
};

struct Ordered<'a>(&'a Value);
impl Serialize for Ordered<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.0 {
            Value::Object(object) => {
                let mut entries: Vec<_> = object.iter().collect();
                entries.sort_unstable_by(|(a, _), (b, _)| a.cmp(b));
                serializer.collect_map(
                    entries
                        .into_iter()
                        .map(|(key, value)| (key, Ordered(value))),
                )
            }
            Value::Array(array) => serializer.collect_seq(array.iter().map(Ordered)),
            leaf => leaf.serialize(serializer),
        }
    }
}

impl RevisionAuthorityStore {
    pub(super) fn stage_source_value(
        &self,
        stage: &Path,
        value: &Value,
    ) -> Result<AlgorithmQualifiedDigest, EngineError> {
        let temporary = stage.join("source-postimage.tmp");
        let mut writer = BufWriter::new(
            OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&temporary)?,
        );
        serde_json::to_writer(&mut writer, &Ordered(value))?;
        writer.write_all(b"\n")?;
        writer.flush()?;
        writer.get_ref().sync_all()?;
        drop(writer);
        let digest = digest_reader(File::open(&temporary)?)?;
        let target = stage.join("blobs/sha256").join(digest_hex(&digest)?);
        fs::rename(&temporary, &target)?;
        sync_parent(&target)?;
        Ok(digest)
    }
}
