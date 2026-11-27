//! Display typed placement boundaries independently of fabrication artwork.
use super::*;
pub(crate) fn append(
    model: &eda_engine::substrate::DesignModel,
    board_value: &Value,
    board_graphics: &mut Vec<BoardGraphicPrimitive>,
    notices: &mut Vec<String>,
) -> anyhow::Result<std::collections::BTreeMap<String, eda_engine::pool::courtyard::CourtyardState>>
{
    let mut states = std::collections::BTreeMap::new();
    let stack: eda_engine::board::Stackup = serde_json::from_value(board_value["stackup"].clone())?;
    for view in eda_engine::pool::courtyard::placements(model, &board_value)? {
        let key = view.component.to_string();
        states.insert(key.clone(), view.courtyard_state);
        let pkg = &board_value["packages"][&key];
        let reference = pkg["reference"].as_str().unwrap_or(&key);
        if view.uses_typed_boundaries
            || view.courtyard_state == eda_engine::pool::courtyard::CourtyardState::Unresolved
        {
            notices.push(format!(
                "{} courtyard: {}",
                reference,
                view.courtyard_state.as_str()
            ));
        }
        if !view.uses_typed_boundaries {
            continue;
        }
        for boundary in view.boundaries {
            let role = eda_engine::board::ArtworkFunction::boundary(
                boundary.face == eda_engine::pool::FootprintFace::Back,
            );
            let Some(layer) = stack
                .layers
                .iter()
                .find(|l| l.artwork_function() == Some(role))
            else {
                notices.push(format!("{}: {} has no display layer", reference, role));
                continue;
            };
            for stroke in boundary.outer.iter().chain(boundary.holes.iter().flatten()) {
                if let Some(unavailable) = stroke.range_finding(boundary.face) {
                    notices.push(format!("{}: {}", reference, unavailable.message()));
                    continue;
                }
                for (index, geometry) in stroke.geometry.iter().enumerate() {
                    let (kind, path, holes) = display_geometry(geometry)?;
                    board_graphics.push(BoardGraphicPrimitive {
                        object_id: format!("courtyard:{}:{index}", stroke.uuid),
                        source_object_uuid: key.clone(),
                        object_kind: "footprint".into(),
                        primitive_kind: kind.into(),
                        layer_id: layer_id(layer.id),
                        path,
                        holes,
                        width_nm: (stroke.width_nm > 0).then_some(stroke.width_nm),
                    });
                }
            }
        }
    }
    Ok(states)
}
