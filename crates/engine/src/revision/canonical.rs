use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::{error::EngineError, ir::serialization::to_json_deterministic};

use super::model::AlgorithmQualifiedDigest;

pub(crate) fn canonical_bytes<T: Serialize>(value: &T) -> Result<Vec<u8>, EngineError> {
    let mut bytes = to_json_deterministic(value)?.into_bytes();
    bytes.push(b'\n');
    Ok(bytes)
}

pub(crate) fn digest_bytes(bytes: &[u8]) -> AlgorithmQualifiedDigest {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    AlgorithmQualifiedDigest(format!("sha256:{:x}", hasher.finalize()))
}

pub(super) fn digest_reader(
    mut reader: impl std::io::Read,
) -> Result<AlgorithmQualifiedDigest, EngineError> {
    let mut hasher = Sha256::new();
    std::io::copy(&mut reader, &mut hasher)?;
    Ok(AlgorithmQualifiedDigest(format!(
        "sha256:{:x}",
        hasher.finalize()
    )))
}

pub(super) fn same_bytes(left: std::fs::File, right: std::fs::File) -> Result<bool, EngineError> {
    use std::io::{BufRead, BufReader};
    let mut left = BufReader::new(left);
    let mut right = BufReader::new(right);
    loop {
        let a = left.fill_buf()?;
        let b = right.fill_buf()?;
        let common = a.len().min(b.len());
        if common == 0 {
            return Ok(a.is_empty() && b.is_empty());
        }
        if a[..common] != b[..common] {
            return Ok(false);
        }
        left.consume(common);
        right.consume(common);
    }
}

pub(crate) fn validate_digest(value: &AlgorithmQualifiedDigest) -> Result<(), EngineError> {
    let Some(hex) = value.0.strip_prefix("sha256:") else {
        return Err(EngineError::Validation(format!(
            "revision integrity digest `{}` is not algorithm-qualified sha256",
            value.0
        )));
    };
    if hex.len() != 64
        || !hex
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
    {
        return Err(EngineError::Validation(format!(
            "revision integrity digest `{}` must contain 64 lowercase hexadecimal digits",
            value.0
        )));
    }
    Ok(())
}
