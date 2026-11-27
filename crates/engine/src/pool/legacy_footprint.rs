//! Interpret retired native drawing records without changing their authenticated bytes.
use super::{
    FootprintCurve, FootprintFace,
    footprint_process::{AdhesiveDeposit, BodyFeature, ProcessDefinition},
};
use crate::error::EngineError;
use serde_json::Value;
use uuid::Uuid;

pub(crate) fn classify(
    id: Uuid,
    face: FootprintFace,
    width: i64,
    curve: FootprintCurve,
    process: &mut ProcessDefinition,
    body: &mut Vec<BodyFeature>,
) -> Result<(), EngineError> {
    if width < 0 {
        return Err(EngineError::Validation(
            "Negative source stroke width".into(),
        ));
    }
    if let FootprintCurve::FilledCircle { center, radius } = curve {
        let diameter_nm = radius
            .checked_mul(2)
            .and_then(|d| d.checked_add(width))
            .filter(|d| radius > 0 && *d > 0)
            .ok_or_else(|| {
                EngineError::Validation("Unrepresentable painted adhesive diameter".into())
            })?;
        process.adhesive_deposits.push(AdhesiveDeposit {
            uuid: id,
            face,
            center,
            diameter_nm,
        });
    } else {
        body.push(BodyFeature {
            uuid: id,
            face,
            width_nm: width,
            curve,
        });
    }
    Ok(())
}

fn retired_role(drawing: &Value) -> Option<FootprintFace> {
    match drawing["layer"].as_str() {
        Some("front_adhesive") => Some(FootprintFace::Front),
        Some("back_adhesive") => Some(FootprintFace::Back),
        _ => None,
    }
}

// Preserve unchanged records in an edit. Newly authored geometry uses process or body fields.
pub(crate) fn validate_edit(previous: Option<&Value>, next: &Value) -> Result<(), EngineError> {
    super::courtyard::legacy::validate_edit(previous, next)?;
    for key in ["material", "cure"] {
        if next["process_definition"].get(key).is_some()
            && previous.and_then(|p| p["process_definition"].get(key))
                != next["process_definition"].get(key)
        {
            return Err(EngineError::Validation(
                "Select adhesive material and cure through the process basis".into(),
            ));
        }
    }
    let original = previous.and_then(|v| v["drawings"].as_array());
    for d in next["drawings"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|d| retired_role(d).is_some())
    {
        if !original.is_some_and(|items| items.contains(d)) {
            return Err(EngineError::Validation(
                "Author adhesive geometry as process_definition or a body feature".into(),
            ));
        }
    }
    Ok(())
}

pub fn decode(raw: &mut Value) -> Result<(), EngineError> {
    super::courtyard::legacy::decode(raw)?;
    decode_body_features(raw)
}

/// Interpret retained adhesive and fabrication features on documentation surfaces.
pub fn decode_body_features(raw: &mut Value) -> Result<(), EngineError> {
    // Older native payloads carried fabrication-layer drawings as body features.
    // Some retained a second, byte-identical copy in the ordinary drawing array.
    let mut mirrors = Vec::new();
    for feature in raw
        .get_mut("body_features")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
    {
        let face = match feature.get("layer").and_then(Value::as_str) {
            Some("front_fabrication") => FootprintFace::Front,
            Some("back_fabrication") => FootprintFace::Back,
            _ => continue,
        };
        if feature.get("face").is_some() || feature.get("width_nm").is_some() {
            continue;
        }
        mirrors.push(feature.clone());
        let drawing: super::FootprintDrawing = serde_json::from_value(feature.clone())?;
        *feature = serde_json::to_value(BodyFeature {
            uuid: drawing.uuid,
            face,
            width_nm: drawing.width,
            curve: drawing.curve,
        })?;
    }
    let Some(drawings) = raw.get_mut("drawings").and_then(Value::as_array_mut) else {
        return Ok(());
    };
    drawings.retain(|d| !mirrors.contains(d));
    if !drawings.iter().any(|d| retired_role(d).is_some()) {
        return Ok(());
    }
    let mut deposits = ProcessDefinition::default();
    let mut features = Vec::new();
    for d in std::mem::take(drawings) {
        if let Some(face) = retired_role(&d) {
            classify(
                serde_json::from_value(d["uuid"].clone())?,
                face,
                serde_json::from_value(d["width"].clone())?,
                serde_json::from_value(d["curve"].clone())?,
                &mut deposits,
                &mut features,
            )?;
        } else {
            drawings.push(d);
        }
    }
    fn append<T: serde::Serialize>(
        object: &mut Value,
        key: &str,
        values: Vec<T>,
    ) -> Result<(), EngineError> {
        if values.is_empty() {
            return Ok(());
        }
        let entry = object
            .as_object_mut()
            .ok_or_else(|| EngineError::Validation("Invalid process feature container".into()))?
            .entry(key)
            .or_insert_with(|| serde_json::json!([]));
        let list = entry
            .as_array_mut()
            .ok_or_else(|| EngineError::Validation("Invalid authored process features".into()))?;
        for v in values {
            list.push(serde_json::to_value(v)?);
        }
        Ok(())
    }
    if !deposits.is_empty() {
        let process = raw
            .as_object_mut()
            .unwrap()
            .entry("process_definition")
            .or_insert_with(|| serde_json::json!({}));
        append(process, "adhesive_deposits", deposits.adhesive_deposits)?;
    }
    append(raw, "body_features", features)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn retained_drawings_decode_to_a_painted_deposit_and_an_exact_body_curve() {
        let dot = Uuid::from_u128(10);
        let ring = Uuid::from_u128(11);
        let contour = json!({"kind":"circle_through","center":{"x":0,"y":0},"rim":{"x":10,"y":12}});
        let raw = json!({"drawings":[
            {"uuid":dot,"layer":"back_adhesive","width":100000,"curve":{"kind":"filled_circle","center":{"x":11,"y":12},"radius":400000}},
            {"uuid":ring,"layer":"front_adhesive","width":380000,"curve":contour}
        ]});
        assert!(validate_edit(None, &raw).is_err());
        assert!(validate_edit(Some(&raw), &raw).is_ok());
        let mut decoded = raw.clone();
        decode(&mut decoded).unwrap();
        assert_eq!(decoded["drawings"], json!([]));
        assert_eq!(
            decoded["process_definition"]["adhesive_deposits"],
            json!([{"uuid":dot,"center":{"x":11,"y":12},"face":"back","diameter_nm":900000}])
        );
        assert_eq!(
            decoded["body_features"],
            json!([{"uuid":ring,"face":"front","width_nm":380000,"curve":contour}])
        );
        assert_eq!(raw["drawings"].as_array().unwrap().len(), 2);
        let once = decoded.clone();
        decode(&mut decoded).unwrap();
        assert_eq!(decoded, once);
    }
}
