use super::{ConvertedFootprint, Node, Result, drawings, identity, pads, refusal};
use crate::{
    ir::geometry::Polygon,
    pool::{Footprint, Package, PackageTerminal},
};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
};

pub(super) fn convert(
    path: PathBuf,
    text: String,
    node: Node,
    hash: String,
) -> Result<ConvertedFootprint> {
    let name = node.required_atom(1)?.to_owned();
    let filename = path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| refusal("non UTF-8 source identity"))?;
    let parent = path
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .unwrap_or("");
    if parent == "Panelization.pretty" {
        return Err(refusal(
            "panelization source requires panel scope and cannot become a library footprint",
        ));
    }
    if parent == "Symbol.pretty" && filename.contains("Logo") && node.child("pad").is_none() {
        if node.children("fp_poly").any(|p| {
            p.child("fill")
                .is_some_and(|f| matches!(f.atom(1), Some("yes" | "solid")))
        }) {
            return Err(refusal(
                "graphic source: native library graphics cannot preserve this filled polygon mark",
            ));
        }
        return Err(refusal(
            "graphic source: footprint conversion cannot preserve this artwork as a native graphic",
        ));
    }
    let source = if parent.ends_with(".pretty") {
        format!("kicad/{parent}/{filename}")
    } else {
        path.to_string_lossy().into_owned()
    };
    // Only standalone front-oriented definitions. Board instances have another authority.
    if node.child("layer").and_then(|n| n.atom(1)) != Some("F.Cu") || node.child("at").is_some() {
        return Err(refusal(
            "only standalone front-oriented library definitions are supported",
        ));
    }
    let mut warnings = vec![
        "Source library data is unchecked; no manufacturer or standards approval is inferred.".into(),
        "Missing source mask/paste margins remain inherited and unresolved until an explicit project process basis is selected.".into(),
    ];
    let pads::ConvertedPads {
        pads,
        padstacks,
        stencil_windows,
        mask_openings,
        mounting_holes,
    } = pads::convert(&node, &source)?;
    if pads.is_empty() && mounting_holes.is_empty() {
        return Err(refusal("no supported physical pads"));
    }
    let mut graphics = drawings::convert(&node, &source, &mut warnings)?;
    let package_id = identity(&source, "package");
    let footprint_id = identity(&source, "footprint");
    let terminals = pads
        .values()
        .filter(|p| !p.name.is_empty())
        .map(|p| {
            let uuid = identity(&source, &format!("terminal:{}", p.name));
            (
                uuid,
                PackageTerminal {
                    uuid,
                    name: p.name.clone(),
                    role: None,
                },
            )
        })
        .collect();
    let mut tags = HashSet::new();
    if let Some(keywords) = node.child("tags") {
        for field in 1..keywords.items().len() {
            tags.extend(
                keywords
                    .required_atom(field)?
                    .split(|c: char| c.is_whitespace() || c == ',')
                    .filter(|word| !word.is_empty())
                    .map(str::to_owned),
            );
        }
    }
    let attr = node.child("attr");
    graphics.fabrication.assembly.exclude_from_bom =
        attr.is_some_and(|n| n.flag("exclude_from_bom"));
    graphics.fabrication.assembly.exclude_from_pos_files =
        attr.is_some_and(|n| n.flag("exclude_from_pos_files"));
    if attr.is_some_and(|n| n.flag("allow_missing_courtyard"))
        && graphics
            .fabrication
            .courtyard
            .courtyard_boundaries
            .is_empty()
    {
        graphics.fabrication.courtyard.courtyard_state =
            Some(crate::pool::courtyard::CourtyardState::Waived);
    }
    let package = Package {
        uuid: package_id,
        name: name.clone(),
        package_family: None,
        package_code: None,
        mounting_type: node.child("attr").and_then(|attr| {
            match (
                attr.flag("smd"),
                attr.flag("through_hole"),
                attr.flag("board_only"),
            ) {
                (true, true, _) => Some("mixed".into()),
                (true, false, _) => Some("smd".into()),
                (false, true, _) => Some("through_hole".into()),
                (false, false, true) => Some("non_component".into()),
                _ => None,
            }
        }),
        stackup_requirement: None,
        body_dimensions: None,
        terminals,
        pads: HashMap::new(),
        courtyard: Polygon::new(vec![]),
        silkscreen: vec![],
        models_3d: super::models::convert(&node)?,
        body_height_nm: None,
        body_height_mounted_nm: None,
        tags: tags.clone(),
    };
    if node.child("model").is_some() {
        warnings.push(
            "Package model references and transforms retained; external models are not loaded."
                .into(),
        );
    }
    let (pour_keepouts, rule_areas) = super::keepouts::convert(&node, &source)?;
    graphics.fabrication.rule_areas = rule_areas;
    let footprint = Footprint {
        fabrication: graphics.fabrication,
        dimensions: Vec::new(),
        uuid: footprint_id,
        name,
        package: package_id,
        pads,
        courtyard: Polygon::new(vec![]),
        additional_courtyards: vec![],
        silkscreen: graphics.silkscreen,
        fab: graphics.fab,
        assembly: vec![],
        mechanical: graphics.mechanical,
        models_3d: vec![],
        standards_basis: None,
        ipc_basis: None,
        process_aperture_policy: None,
        process_basis: None,
        drawings: graphics.drawings,
        pour_keepouts,
        mounting_holes,
        stencil_windows,
        mask_openings,
        tags,
    };
    footprint
        .validate_annotations()
        .map_err(|e| refusal(format!("invalid footprint annotations: {e}")))?;
    Ok(ConvertedFootprint {
        description: node
            .child("descr")
            .map(|n| n.required_atom(1).map(str::to_owned))
            .transpose()?,
        package,
        footprint,
        padstacks,
        source_path: path,
        source_hash: hash,
        warnings,
        source_document: text,
    })
}
