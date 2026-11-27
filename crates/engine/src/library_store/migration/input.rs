//! Existing source adapters and frozen footprint conversion, shared by preflight
//! and durable ingestion. Coverage warnings remain separate from engineering.
use super::{
    inventory::{self, Item},
    payload::NativeInput,
};
use crate::{
    error::EngineError,
    library_assets::{AssetDigest, AssetKind, verify_native_snapshot},
    substrate::library_asset_operations::refusal,
};
use serde_json::Value;

pub(super) struct Group {
    pub inputs: Vec<NativeInput>,
    pub warnings: Vec<String>,
}

pub(super) fn read_group(item: &Item) -> Result<Group, EngineError> {
    if item.source_kind == "bundled_native" {
        // Raw native access validates the already shipped record. No original
        // foreign symbol parser or fresh conversion is used by migration.
        let bytes = crate::import::library_bundle::native_record_bytes(&item.locator, &item.name)?;
        if AssetDigest::blob(&bytes).as_str() != item.source_fingerprint {
            return Err(refusal("bundled source changed from frozen inventory"));
        }
        let bytes: std::sync::Arc<[u8]> = bytes.into();
        let value: Value = serde_json::from_slice(&bytes)?;
        verify_native_snapshot(&bytes, &value)?;
        return ["unit", "symbol"]
            .into_iter()
            .map(|field| {
                let object = value.get(field).ok_or_else(|| {
                    refusal("native bundled envelope is missing its engineering payload")
                })?;
                let payload = format!(
                    "{}\n",
                    crate::ir::serialization::to_json_deterministic(object)?
                )
                .into_bytes();
                Ok(NativeInput {
                    kind: if field == "unit" {
                        AssetKind::Unit
                    } else {
                        AssetKind::Symbol
                    },
                    payload,
                    source: bytes.clone(),
                    locator: item.source_key.clone(),
                    schema_version: 1,
                })
            })
            .collect::<Result<Vec<_>, _>>()
            .map(|inputs| Group {
                inputs,
                warnings: vec![],
            });
    }
    let (fingerprint, size) = inventory::fingerprint(&item.locator)?;
    if fingerprint != item.source_fingerprint || size != item.source_bytes {
        return Err(refusal("source changed since migration inventory"));
    }
    if item.source_kind == "installed_footprints" {
        let converted = crate::import::kicad_footprint_library::convert_for_catalog(&item.locator)?;
        if converted.source_hash != fingerprint {
            return Err(refusal("footprint changed during existing conversion"));
        }
        let warnings = converted.warnings;
        let source: std::sync::Arc<[u8]> = converted.source_document.into_bytes().into();
        let mut values = vec![
            (AssetKind::Package, serde_json::to_value(converted.package)?),
            (
                AssetKind::Footprint,
                serde_json::to_value(converted.footprint)?,
            ),
        ];
        let family = item
            .locator
            .parent()
            .and_then(|dir| dir.file_name())
            .and_then(|name| name.to_str())
            .and_then(|name| name.strip_suffix(".pretty"))
            .filter(|name| !name.is_empty());
        for (kind, object) in &mut values {
            if *kind == AssetKind::Footprint
                && let Some(name) = family
            {
                object["library_family"] = Value::String(name.into());
            }
            if let Some(description) = &converted.description {
                object["description"] = Value::String(description.clone());
            }
            // Native tag sets have no order, but a sealed payload does.
            if let Some(tags) = object["tags"].as_array_mut() {
                tags.sort_by(|left, right| left.as_str().cmp(&right.as_str()));
            }
        }
        values.extend(
            converted
                .padstacks
                .into_iter()
                .map(|p| serde_json::to_value(p).map(|v| (AssetKind::Padstack, v)))
                .collect::<Result<Vec<_>, _>>()?,
        );
        return values
            .into_iter()
            .map(|(kind, value)| {
                Ok(NativeInput {
                    kind,
                    payload: format!(
                        "{}\n",
                        crate::ir::serialization::to_json_deterministic(&value)?
                    )
                    .into_bytes(),
                    source: source.clone(),
                    locator: item.source_key.clone(),
                    schema_version: 1,
                })
            })
            .collect::<Result<Vec<_>, _>>()
            .map(|inputs| Group { inputs, warnings });
    }
    let bytes = std::fs::read(&item.locator)?;
    if AssetDigest::blob(&bytes).as_str() != fingerprint {
        return Err(refusal("native source changed during measurement"));
    }
    Ok(Group {
        inputs: vec![NativeInput {
            kind: item.kind,
            payload: bytes.clone(),
            source: bytes.into(),
            locator: item.source_key.clone(),
            schema_version: 1,
        }],
        warnings: vec![],
    })
}
