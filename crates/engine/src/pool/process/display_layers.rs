//! Recognized side names for displaying an existing stackup before process adoption.
use super::{ProcessFace, ProcessSourceCapability};
use crate::pool::FootprintFace;

pub fn named_process_face(name: &str, kind: &str) -> Option<FootprintFace> {
    let named = |aliases: &[&str]| aliases.iter().any(|alias| name.eq_ignore_ascii_case(alias));
    match kind {
        "mask" if named(&["Top Mask", "Top Solder Mask", "F.Mask"]) => Some(FootprintFace::Front),
        "mask" if named(&["Bottom Mask", "Bottom Solder Mask", "B.Mask"]) => {
            Some(FootprintFace::Back)
        }
        "paste" if named(&["Top Paste", "F.Paste"]) => Some(FootprintFace::Front),
        "paste" if named(&["Bottom Paste", "B.Paste"]) => Some(FootprintFace::Back),
        _ => None,
    }
}

impl ProcessSourceCapability {
    pub fn from_named_layers<'a>(
        layers: impl Iterator<Item = (i32, &'a str, &'a str)> + Clone + DoubleEndedIterator,
    ) -> Option<Self> {
        let mut copper = layers.clone().filter(|(_, _, kind)| *kind == "copper");
        let front = copper.next()?.0;
        let back = copper.next_back().map_or(front, |l| l.0);
        let unique = |side, medium| {
            let mut candidates = layers.clone().filter(|(_, name, kind)| {
                *kind == medium && named_process_face(name, kind) == Some(side)
            });
            let id = candidates.next()?.0;
            candidates.next().is_none().then_some(id)
        };
        let face = |side, copper_layer| ProcessFace {
            copper_layer,
            mask_layer: unique(side, "mask"),
            paste_layer: unique(side, "paste"),
        };
        Some(Self {
            version: 1,
            front: face(FootprintFace::Front, front),
            back: face(FootprintFace::Back, back),
        })
    }
}
