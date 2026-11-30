//! Read-only source-library acquisition, independent of board/project import.
use std::path::{Path, PathBuf};

use super::{
    ids_sidecar::compute_source_hash_bytes,
    kicad_library::sexpr::{self, Node},
};
use crate::{
    error::EngineError,
    pool::{Footprint, Package, Padstack},
};

mod catalog_defaults;
mod convert;
mod copper;
mod curved_courtyard;
mod custom_pads;
mod drawings;
mod keepouts;
mod layer_outlines;
mod models;
mod mounting_holes;
mod pads;
#[cfg(test)]
mod polygon_tests;
mod slots;
#[cfg(test)]
mod tests;
mod text;

type Result<T> = std::result::Result<T, EngineError>;
fn refusal(reason: impl Into<String>) -> EngineError {
    EngineError::Import(format!("KiCad footprint library: {}", reason.into()))
}

#[derive(Debug, Clone)]
pub struct FootprintSummary {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ConvertedFootprint {
    pub description: Option<String>,
    pub package: Package,
    pub footprint: Footprint,
    pub padstacks: Vec<Padstack>,
    pub source_path: PathBuf,
    pub source_hash: String,
    pub warnings: Vec<String>,
    /// Retained as provenance, never executed or treated as a native model.
    pub source_document: String,
}

impl ConvertedFootprint {
    /// A pad use remains distinct even when several uses share one definition.
    pub fn unique_padstack_definitions(&self) -> Result<Vec<&Padstack>> {
        let mut definitions = std::collections::BTreeMap::new();
        for stack in &self.padstacks {
            if let Some(previous) = definitions.insert(stack.uuid, stack)
                && previous != stack
            {
                return Err(refusal(format!(
                    "Padstack {} identifies different definitions",
                    stack.uuid
                )));
            }
        }
        Ok(definitions.into_values().collect())
    }
}

/// Identity of the installed-footprint adapter used by checkpointed catalog migration.
pub(crate) fn conversion_identity() -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    hash.update(b"datum-kicad-footprint-conversion-v1\n");
    hash.update(include_bytes!(concat!(env!("OUT_DIR"), "/footprint_sources.bin")).as_slice());
    hash.finalize().into()
}

fn read(path: &Path) -> Result<(PathBuf, String, Node)> {
    let path = path.canonicalize()?;
    if path.extension().and_then(|s| s.to_str()) != Some("kicad_mod") {
        return Err(refusal("choose a .kicad_mod library source"));
    }
    let text = std::fs::read_to_string(&path)?;
    let node = parse_document(&text)?;
    Ok((path, text, node))
}

fn parse_document(text: &str) -> Result<Node> {
    let node = sexpr::parse(text)?;
    if !matches!(node.tag(), Some("footprint" | "module")) {
        return Err(refusal("expected footprint or module root"));
    }
    Ok(node)
}

/// Restore using the recorded locator for identity and the verified database
/// blob for geometry. The source installation may have moved since migration.
pub(crate) fn convert_retained(path: &Path, text: String) -> Result<ConvertedFootprint> {
    if path.extension().and_then(|s| s.to_str()) != Some("kicad_mod") {
        return Err(refusal("expected retained KiCad footprint locator"));
    }
    let node = parse_document(&text)?;
    let hash = compute_source_hash_bytes(text.as_bytes());
    convert::convert(path.to_owned(), text, node, hash)
}

pub fn catalog(path: &Path) -> Result<FootprintSummary> {
    let (_, _, node) = read(path)?;
    Ok(FootprintSummary {
        name: node.required_atom(1)?.into(),
        description: node
            .child("descr")
            .and_then(|n| n.atom(1))
            .map(str::to_owned),
    })
}

/// Conversion never writes or silently substitutes an unsupported pad shape.
pub fn convert(path: &Path) -> Result<ConvertedFootprint> {
    let (path, text, node) = read(path)?;
    let source_hash = compute_source_hash_bytes(text.as_bytes());
    convert::convert(path, text, node, source_hash)
}

/// Build catalog records only when source defaults can retain their declaring scope.
pub(crate) fn convert_for_catalog(path: &Path) -> Result<ConvertedFootprint> {
    let (path, text, mut node) = read(path)?;
    let basis = catalog_defaults::extract(&mut node)?;
    let attr = node.child("attr");
    if attr.is_some_and(|a| a.flag("allow_soldermask_bridges")) {
        return Err(refusal(
            "catalog converter has no mapping for the authored solder-mask bridge permission",
        ));
    }
    let source_hash = compute_source_hash_bytes(text.as_bytes());
    let mut result = convert::convert(path, text, node, source_hash)?;
    result.footprint.process_basis = basis;
    Ok(result)
}

fn length(node: &Node, index: usize) -> Result<i64> {
    crate::ir::units::parse_fixed_length(
        node.required_atom(index)?,
        crate::ir::units::LengthUnit::Millimeter,
    )
    .map(|v| v.get())
    .map_err(|e| refusal(format!("invalid source length: {e:?}")))
}

fn point(node: &Node) -> Result<crate::ir::geometry::Point> {
    Ok(crate::ir::geometry::Point::new(
        length(node, 1)?,
        length(node, 2)?,
    ))
}

fn identity(source: &str, kind: &str) -> uuid::Uuid {
    uuid::Uuid::new_v5(
        &uuid::Uuid::NAMESPACE_URL,
        format!("datum:kicad-footprint:{source}:{kind}").as_bytes(),
    )
}
