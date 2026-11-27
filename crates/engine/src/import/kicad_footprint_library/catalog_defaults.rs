//! Preserve footprint-level process declarations independently of local pad overrides.
use super::{Node, Result, length, refusal};
use crate::pool::{
    PadstackMaskPolicy, PadstackPastePolicy,
    process::{ConcreteProcessBasis, ProcessBasisSelector},
};

pub(super) fn extract(root: &mut Node) -> Result<Option<ProcessBasisSelector>> {
    let mask = root.child("solder_mask_margin");
    let paste = root.child("solder_paste_margin");
    let mut ratios = root
        .children("solder_paste_ratio")
        .chain(root.children("solder_paste_margin_ratio"));
    let ratio = ratios.next();
    if mask.is_none() && paste.is_none() && ratio.is_none() {
        return Ok(None);
    }
    if ratios.next().is_some()
        || root.children("solder_mask_margin").count() > 1
        || root.children("solder_paste_margin").count() > 1
    {
        return Err(refusal("ambiguous footprint process defaults"));
    }
    let (Some(mask), Some(paste), Some(ratio)) = (mask, paste, ratio) else {
        return Err(refusal(
            "partial footprint process defaults cannot form a native concrete process basis without inventing an inherited value",
        ));
    };
    if root.child("version").and_then(|v| v.atom(1)) != Some("20241229")
        || [mask, paste, ratio].iter().any(|n| n.items().len() != 2)
        || crate::ir::units::parse_ratio_ppm(ratio.required_atom(1)?).ok() != Some(0)
    {
        return Err(refusal(
            "unsupported footprint-level process ratio or source version",
        ));
    }
    let basis = ConcreteProcessBasis {
        mask: PadstackMaskPolicy::ExpansionNm(length(mask, 1)?),
        paste: PadstackPastePolicy::ExpansionNm(length(paste, 1)?),
        paste_ratio_ppm: 0,
        declared_basis: "Footprint process overrides".into(),
        provenance: serde_json::json!({"source":"footprint","mask":mask.required_atom(1)?,"paste":paste.required_atom(1)?,"ratio":ratio.required_atom(1)?}),
    };
    drop(ratios);
    if let Node::List(children) = root {
        children.retain(|n| {
            !matches!(
                n.tag(),
                Some(
                    "solder_mask_margin"
                        | "solder_paste_margin"
                        | "solder_paste_ratio"
                        | "solder_paste_margin_ratio"
                )
            )
        });
    }
    Ok(Some(ProcessBasisSelector::Inline { basis }))
}
