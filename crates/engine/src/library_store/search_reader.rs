//! One session-owned read connection. Verification credit belongs to an unchanged
//! SQLite snapshot and file identity, never just a store UUID or generation.
use super::*;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::time::SystemTime;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FileStamp {
    len: u64,
    modified: SystemTime,
    #[cfg(unix)]
    identity: (u64, u64, i64, i64),
}
impl FileStamp {
    fn read(path: &Path) -> Result<Self, EngineError> {
        let metadata = std::fs::symlink_metadata(path)?;
        if !metadata.is_file() || metadata.file_type().is_symlink() {
            return Err(refusal("library search requires an explicit regular file"));
        }
        Ok(Self {
            len: metadata.len(),
            modified: metadata.modified()?,
            #[cfg(unix)]
            identity: (
                metadata.dev(),
                metadata.ino(),
                metadata.ctime(),
                metadata.ctime_nsec(),
            ),
        })
    }
    fn same_file(self, other: Self) -> bool {
        #[cfg(unix)]
        {
            self.identity.0 == other.identity.0 && self.identity.1 == other.identity.1
        }
        #[cfg(not(unix))]
        {
            self == other
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Witness {
    data_version: u64,
    file: FileStamp,
    wal: Option<FileStamp>,
}
impl Witness {
    fn read(conn: &Connection, path: &Path) -> Result<Self, EngineError> {
        let mut wal = path.as_os_str().to_os_string();
        wal.push("-wal");
        let wal = match FileStamp::read(Path::new(&wal)) {
            Ok(stamp) => Some(stamp),
            Err(EngineError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(error),
        };
        Ok(Self {
            data_version: conn.pragma_query_value(None, "data_version", |r| r.get(0))?,
            file: FileStamp::read(path)?,
            wal,
        })
    }
}

struct Entry {
    path: PathBuf,
    id: Uuid,
    file: FileStamp,
    conn: Connection,
    verified: Option<(Witness, u64)>,
}
#[derive(Default)]
pub(crate) struct SearchReader {
    entry: Option<Entry>,
    #[cfg(test)]
    verifications: usize,
}
impl SearchReader {
    pub(crate) fn request(&mut self, path: &Path, value: Value) -> Result<Value, EngineError> {
        self.request_at_snapshot(path, value, || {})
    }

    fn request_at_snapshot(
        &mut self,
        path: &Path,
        value: Value,
        before_snapshot: impl FnOnce(),
    ) -> Result<Value, EngineError> {
        let Request::Search {
            store_id,
            query,
            offset,
            limit,
            expected_generation,
            kind,
            include_unavailable,
        } = serde_json::from_value(value)?
        else {
            return Err(refusal("search reader only accepts metadata search"));
        };
        let limits = crate::substrate::library_asset_resolver::server_policy()?;
        v2::query::validate_search(
            &query,
            offset,
            limit,
            expected_generation,
            kind.as_deref(),
            limits,
        )?;
        let file = FileStamp::read(path)?;
        if self
            .entry
            .as_ref()
            .is_none_or(|e| e.path != path || e.id != store_id || !e.file.same_file(file))
        {
            // Opening a new connection never inherits another connection's data_version.
            self.entry = None;
            self.entry = Some(Entry {
                path: path.into(),
                id: store_id,
                file,
                conn: open(path, store_id, false)?,
                verified: None,
            });
        }
        let entry = self.entry.as_mut().unwrap();
        let verified = entry.verified.take();
        schema::verify(&entry.conn, store_id, false)?;
        if schema_v2::version(&entry.conn)? != 2 {
            entry.verified = None;
            if kind.is_some() {
                return Err(refusal(
                    "kind-filtered search requires explicit SQL schema2 upgrade",
                ));
            }
            return query::search(
                &mut entry.conn,
                &query,
                offset,
                limit,
                expected_generation,
                limits,
            );
        }
        before_snapshot();
        let before = Witness::read(&entry.conn, path)?;
        if !entry.file.same_file(before.file) {
            return Err(refusal("SQL source file was replaced; restart the query"));
        }
        let tx = entry.conn.transaction()?;
        schema::verify(&tx, store_id, false)?;
        // This read pins the actual snapshot before inspecting its change witness.
        let generation = generation(&tx)?;
        let pinned = Witness::read(&tx, path)?;
        if !entry.file.same_file(pinned.file) {
            return Err(refusal("SQL source file was replaced; restart the query"));
        }
        let reuse = before == pinned && verified == Some((pinned, generation));
        entry.verified = None;
        #[cfg(test)]
        if !reuse {
            self.verifications += 1;
        }
        let result = v2::query::search_snapshot(
            &tx,
            &query,
            offset,
            limit,
            expected_generation,
            kind.as_deref(),
            include_unavailable,
            !reuse,
        )?;
        if Witness::read(&tx, path)? != pinned {
            return Err(refusal(
                "SQL source changed during search; restart the query",
            ));
        }
        tx.commit()?;
        let after = Witness::read(&entry.conn, path)?;
        if after != pinned {
            return Err(refusal(
                "SQL source changed during search; restart the query",
            ));
        }
        if before == pinned {
            entry.verified = Some((pinned, generation));
        }
        Ok(result)
    }
}

#[cfg(test)]
#[path = "search_reader_tests.rs"]
mod tests;
