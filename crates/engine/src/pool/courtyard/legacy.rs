//! Compatibility for native placement boundaries saved in the retired drawing collection.
use super::*;
pub(crate) fn needs_upgrade(raw: &Value) -> bool {
    raw.get("drawings")
        .and_then(Value::as_array)
        .is_some_and(|drawings| drawings.iter().any(|d| retired_face(d).is_some()))
}

// Read historical native payloads into the current definition without editing the source revision.
pub(crate) fn decode(raw: &mut Value) -> Result<(), EngineError> {
    convert(raw, false)
}

/// A source write must also retain opaque properties of any retired mirror.
pub(crate) fn migrate_source(raw: &mut Value) -> Result<(), EngineError> {
    convert(raw, true)
}

fn convert(raw: &mut Value, writing_source: bool) -> Result<(), EngineError> {
    let Some(drawings) = raw.get_mut("drawings").and_then(Value::as_array_mut) else {
        return Ok(());
    };
    if !drawings.iter().any(|d| retired_face(d).is_some()) {
        return Ok(());
    }
    let mut front = Vec::new();
    let mut back = Vec::new();
    let mut originals = std::collections::BTreeMap::new();
    for mut d in std::mem::take(drawings) {
        if let Some(face) = retired_face(&d) {
            let stroke = BoundaryStroke {
                uuid: serde_json::from_value(d["uuid"].clone())?,
                width_nm: serde_json::from_value(d["width"].clone())?,
                curve: serde_json::from_value(d["curve"].clone())?,
            };
            // Retain the original curve and extension fields when changing only
            // the retired layer and width keys. A stroke UUID identifies one occurrence.
            let fields = d.as_object_mut().expect("drawing with a layer");
            fields.remove("layer");
            let width = fields.remove("width").expect("validated width");
            if fields.insert("width_nm".into(), width).is_some() {
                return Err(EngineError::Validation(
                    "Ambiguous legacy stroke width".into(),
                ));
            }
            if originals.insert(stroke.uuid, d).is_some() {
                return Err(EngineError::Validation(
                    "Duplicate legacy courtyard stroke UUID".into(),
                ));
            }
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
    if writing_source {
        for polygon in raw.get("courtyard").into_iter().chain(
            raw["additional_courtyards"]
                .as_array()
                .into_iter()
                .flatten(),
        ) {
            if mirrored(polygon) {
                let geometry: Polygon = serde_json::from_value(polygon.clone())?;
                if serde_json::to_value(geometry)? != *polygon {
                    return Err(EngineError::Validation(
                        "Cannot retire a mirrored courtyard polygon with additional properties"
                            .into(),
                    ));
                }
            }
        }
    }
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
            let strokes = boundary
                .outer
                .iter()
                .map(|stroke| {
                    originals
                        .remove(&stroke.uuid)
                        .expect("grouped original stroke")
                })
                .collect::<Vec<_>>();
            output.push(serde_json::json!({"face": face, "outer": strokes}));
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
pub(crate) fn retired_face(d: &Value) -> Option<FootprintFace> {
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
    fn replacing_a_front_contour_retains_the_back_and_unknown_fields() {
        let stroke = |id, layer| {
            json!({"uuid":Uuid::from_u128(id),"width":50,"layer":layer,
            "curve":{"kind":"rectangle","from":{"x":0,"y":0},"to":{"x":10,"y":20}}})
        };
        let back_id = Uuid::from_u128(2);
        let mut raw = json!({"drawings":[stroke(1,"front_courtyard"),stroke(2,"back_courtyard")],
            "courtyard_state":"inherited", "future_payload":{"material":"opaque"}});
        raw["drawings"][1]["opaque_stroke"] = json!(["retained"]);
        raw["drawings"][1]["curve"]["opaque_curve"] = json!({"revision": 4});
        let next = Polygon {
            vertices: vec![Point::new(10, 10), Point::new(25, 10), Point::new(25, 25)],
            closed: true,
        };
        super::super::replace_front_polygon(&mut raw, next.clone()).unwrap();
        assert_eq!(raw["courtyard"], serde_json::to_value(next).unwrap());
        let faces: Vec<CourtyardBoundary> =
            serde_json::from_value(raw["courtyard_boundaries"].clone()).unwrap();
        assert_eq!(faces.len(), 1);
        assert_eq!(faces[0].face, FootprintFace::Back);
        assert_eq!(faces[0].outer[0].uuid, back_id);
        let retained = &raw["courtyard_boundaries"][0]["outer"][0];
        assert_eq!(retained["opaque_stroke"], json!(["retained"]));
        assert_eq!(retained["curve"]["opaque_curve"], json!({"revision": 4}));
        assert_eq!(raw["future_payload"]["material"], "opaque");
        assert!(raw["drawings"].as_array().unwrap().is_empty());
    }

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
