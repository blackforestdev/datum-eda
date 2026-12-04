//! Keep checkpoint hashing and journal staging independent of total file size.
use super::super::{AlgorithmQualifiedDigest, canonical::canonical_bytes};
use super::publication::refusal;
use crate::{
    error::EngineError,
    substrate::{JOURNAL_RELATIVE_PATH, TransactionRecord},
};
use std::{
    fs::{self, File, OpenOptions},
    io::{BufWriter, Read, Seek, SeekFrom, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
};

pub(super) fn regular(path: &Path) -> Result<Option<File>, EngineError> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() => Ok(Some(File::open(path)?)),
        Ok(_) => Err(refusal("nonregular checkpoint file")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub(super) fn digest(path: &Path) -> Result<Option<AlgorithmQualifiedDigest>, EngineError> {
    regular(path)?
        .map(super::super::canonical::digest_reader)
        .transpose()
}

pub(super) fn new_file(path: &Path) -> Result<File, EngineError> {
    Ok(OpenOptions::new()
        .mode(0o600)
        .create_new(true)
        .write(true)
        .open(path)?)
}

/// Repair an unframed tail through the canonical writer. An ordinary framed
/// journal needs no whole-file tail-repair buffer merely to check its last byte.
pub(super) fn framed_journal(root: &Path) -> Result<bool, EngineError> {
    let Some(mut file) = regular(&root.join(JOURNAL_RELATIVE_PATH))? else {
        return Ok(true);
    };
    if file.metadata()?.len() == 0 {
        return Ok(true);
    }
    file.seek(SeekFrom::End(-1))?;
    let mut last = [0];
    file.read_exact(&mut last)?;
    Ok(last == [b'\n'])
}

pub(super) struct Journal {
    path: PathBuf,
    output: BufWriter<File>,
}

impl Journal {
    pub(super) fn open(root: &Path, stage: &Path) -> Result<Self, EngineError> {
        let path = stage.join("checkpoint-journal");
        let mut output = BufWriter::new(new_file(&path)?);
        if let Some(mut existing) = regular(&root.join(JOURNAL_RELATIVE_PATH))? {
            std::io::copy(&mut existing, &mut output)?;
        }
        Ok(Self { path, output })
    }

    pub(super) fn push(&mut self, record: &TransactionRecord) -> Result<(), EngineError> {
        self.output.write_all(&canonical_bytes(record)?)?;
        Ok(())
    }

    pub(super) fn finish(mut self) -> Result<PathBuf, EngineError> {
        self.output.flush()?;
        self.output.get_ref().sync_all()?;
        Ok(self.path)
    }
}
