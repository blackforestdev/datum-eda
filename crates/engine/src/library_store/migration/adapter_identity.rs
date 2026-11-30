//! Compose independent, domain-separated conversion and sealing identities.
use sha2::{Digest, Sha256};
use std::sync::OnceLock;

pub(super) const VERSION: u64 = 2;

pub(super) fn fingerprint() -> &'static str {
    static ID: OnceLock<String> = OnceLock::new();
    ID.get_or_init(|| {
        let mut sealing = Sha256::new();
        sealing.update(b"datum-library-migration-sealing-v2\n");
        sealing.update(include_bytes!(concat!(env!("OUT_DIR"), "/sealing_sources.bin")).as_slice());
        let mut job = Sha256::new();
        job.update(b"datum-library-migration-adapters-v2\n");
        job.update(crate::import::kicad_footprint_library::conversion_identity());
        job.update(sealing.finalize());
        format!("sha256:{:x}", job.finalize())
    })
}

pub(super) fn matches(request: &serde_json::Value) -> bool {
    request["adapter_identity_version"].as_u64() == Some(VERSION)
        && request["adapter_fingerprint"].as_str() == Some(fingerprint())
}

pub(super) fn verify(request: &serde_json::Value) -> Result<(), crate::error::EngineError> {
    use crate::substrate::library_asset_operations::refusal;
    if request["adapter_identity_version"].as_u64() != Some(VERSION) {
        return Err(refusal(
            "migration checkpoint has a legacy or unsupported conversion identity; preserve it and resume with its original build, or begin a new explicit plan",
        ));
    }
    if !matches(request) {
        return Err(refusal(
            "migration adapter code differs from the frozen job; preserve the checkpoint and resume with its original adapter or choose a new explicit plan",
        ));
    }
    Ok(())
}
