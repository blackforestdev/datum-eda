//! Decode the names used in native stackups saved before typed artwork functions.
use crate::board::ArtworkFunction;

const NAMES: [(&str, ArtworkFunction); 4] = [
    ("F.Fab", ArtworkFunction::AssemblyTop),
    ("B.Fab", ArtworkFunction::AssemblyBottom),
    ("F.CrtYd", ArtworkFunction::BoundaryTop),
    ("B.CrtYd", ArtworkFunction::BoundaryBottom),
];
pub(crate) fn decode(name: &str) -> Option<ArtworkFunction> {
    NAMES
        .into_iter()
        .find(|(old, _)| name.eq_ignore_ascii_case(old))
        .map(|(_, value)| value)
}

/// Historical DRC fingerprints include the canonical role spelling in their message.
pub(crate) fn diagnostic_label(
    role: ArtworkFunction,
    layer: Option<&crate::board::StackupLayer>,
) -> &'static str {
    if layer.is_some_and(|l| {
        l.layer_type != crate::board::StackupLayerType::Mechanical || decode(&l.name).is_none()
    }) {
        return role.label();
    }
    NAMES
        .into_iter()
        .find(|(_, value)| *value == role)
        .map_or(role.label(), |(old, _)| old)
}
