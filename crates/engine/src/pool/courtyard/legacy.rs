//! Compatibility for native placement boundaries saved in the retired drawing collection.
use super::*;
// Read historical native payloads into the current definition without editing the source revision.
pub(crate) fn decode(raw: &mut Value) -> Result<(), EngineError> {
    let Some(drawings) = raw.get_mut("drawings").and_then(Value::as_array_mut) else {
        return Ok(());
    };
    if !drawings.iter().any(|d| retired_face(d).is_some()) {
        return Ok(());
    }
    let mut front = Vec::new();
    let mut back = Vec::new();
    for d in std::mem::take(drawings) {
        if let Some(face) = retired_face(&d) {
            let stroke = BoundaryStroke {
                uuid: serde_json::from_value(d["uuid"].clone())?,
                width_nm: serde_json::from_value(d["width"].clone())?,
                curve: serde_json::from_value(d["curve"].clone())?,
            };
            match face {
                FootprintFace::Front => front.push(stroke),
                FootprintFace::Back => back.push(stroke),
            }
        } else {
            drawings.push(d)
        }
    }
    let mirrored = |raw_poly: &Value| -> bool {
        let Ok(poly) = serde_json::from_value::<Polygon>(raw_poly.clone()) else {
            return false;
        };
        if !poly.closed || poly.vertices.len() < 3 {
            return false;
        }
        let edge = |a: Point, b: Point| {
            let pair = ((a.x, a.y), (b.x, b.y));
            if pair.0 <= pair.1 {
                pair
            } else {
                (pair.1, pair.0)
            }
        };
        let polygon_edges = |pts: &[Point]| {
            pts.iter()
                .copied()
                .zip(pts.iter().copied().cycle().skip(1))
                .map(|(a, b)| edge(a, b))
                .collect::<std::collections::BTreeSet<_>>()
        };
        let required = polygon_edges(&poly.vertices);
        let mut available = std::collections::BTreeSet::new();
        for d in &front {
            match &d.curve {
                FootprintCurve::Line { from, to } => {
                    available.insert(edge(*from, *to));
                }
                FootprintCurve::Rectangle { from, to } => available.extend(polygon_edges(&[
                    *from,
                    Point::new(from.x, to.y),
                    *to,
                    Point::new(to.x, from.y),
                ])),
                FootprintCurve::Outline { vertices } => available.extend(polygon_edges(vertices)),
                _ => (),
            }
        }
        required.is_subset(&available)
    };
    if mirrored(&raw["courtyard"]) {
        raw["courtyard"] = serde_json::json!({"vertices":[],"closed":false});
    }
    if let Some(extra) = raw
        .get_mut("additional_courtyards")
        .and_then(Value::as_array_mut)
    {
        extra.retain(|p| !mirrored(p));
    }
    let output = raw
        .as_object_mut()
        .unwrap()
        .entry("courtyard_boundaries")
        .or_insert_with(|| serde_json::json!([]))
        .as_array_mut()
        .ok_or_else(|| EngineError::Validation("Invalid courtyard boundaries".into()))?;
    for (outer, face) in [(front, FootprintFace::Front), (back, FootprintFace::Back)] {
        for boundary in CourtyardBoundary::from_strokes(face, outer) {
            output.push(serde_json::to_value(boundary)?);
        }
    }
    Ok(())
}

/// Mark new revision envelopes while keeping the exact authored payload unchanged.
/// Retained revisions with the retired drawing encoding continue to use the decoder.
pub(crate) fn mark_revision(
    raw: &Value,
    extensions: &mut Option<std::collections::BTreeMap<String, Value>>,
) {
    if !raw["drawings"]
        .as_array()
        .is_some_and(|rows| rows.iter().any(|d| retired_face(d).is_some()))
    {
        extensions
            .get_or_insert_with(Default::default)
            .insert("datum.courtyard_schema".into(), Value::from(2));
    }
}
pub(crate) fn legacy_boundary_present(drawings: &str) -> bool {
    crate::library_assets::reader_view::read(drawings.as_bytes())
        .ok()
        .and_then(|v| {
            v.as_array()
                .map(|rows| rows.iter().any(|d| retired_face(d).is_some()))
        })
        .unwrap_or(false)
}
fn retired_face(d: &Value) -> Option<FootprintFace> {
    match d.get("layer")?.as_str()? {
        "front_courtyard" => Some(FootprintFace::Front),
        "back_courtyard" => Some(FootprintFace::Back),
        _ => None,
    }
}

pub(crate) fn validate_edit(previous: Option<&Value>, next: &Value) -> Result<(), EngineError> {
    for d in next["drawings"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|d| retired_face(d).is_some())
    {
        if !previous
            .and_then(|p| p["drawings"].as_array())
            .is_some_and(|rows| rows.contains(d))
        {
            return Err(EngineError::Validation(
                "Author placement boundaries in courtyard_boundaries".into(),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn only_the_duplicated_historical_front_polygon_is_replaced() {
        let p = |x, y| json!({"x": x,"y": y});
        let mirror = json!({"vertices":[p(0,0),p(2,0),p(2,2),p(0,2)],"closed":true});
        let independent = json!({"vertices":[p(5,5),p(7,5),p(5,7)],"closed":true});
        let mut historical = json!({
            "courtyard":independent, "additional_courtyards":[mirror,independent],
            "drawings":[
                {"uuid":Uuid::from_u128(1),"width":50,"layer":"front_courtyard",
                    "curve":{"kind":"rectangle","from":p(0,0),"to":p(2,2)}},
                {"uuid":Uuid::from_u128(2),"width":50,"layer":"front_courtyard",
                    "curve":{"kind":"line","from":p(5,5),"to":p(7,5)}}
            ]
        });
        decode(&mut historical).unwrap();
        assert_eq!(historical["courtyard"], independent);
        assert_eq!(historical["additional_courtyards"], json!([independent]));
        assert_eq!(
            historical["courtyard_boundaries"].as_array().unwrap().len(),
            2
        );
    }
}
