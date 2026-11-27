//! Optional typed presentation of a text element owned by a library definition.
use super::FootprintDrawingLayer;
use crate::{
    error::EngineError,
    text::{TextFamilyId, TextFamilySource, TextHAlign, TextRenderIntent, TextVAlign},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextOptions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uuid: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer: Option<FootprintDrawingLayer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub render_intent: Option<TextRenderIntent>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emit_to_fabrication: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height_nm: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke_width_nm: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub h_align: Option<TextHAlign>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub v_align: Option<TextVAlign>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mirrored: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family: Option<TextFamilyId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family_source: Option<TextFamilySource>,
}
impl TextOptions {
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }

    pub fn emits(&self) -> bool {
        emits(self.render_intent, self.emit_to_fabrication)
    }
    pub fn validate(&self) -> Result<(), EngineError> {
        if self.height_nm.is_some_and(|v| v <= 0) || self.stroke_width_nm.is_some_and(|v| v <= 0) {
            return Err(EngineError::Validation(
                "Footprint text height and stroke width must be positive".into(),
            ));
        }
        if self.render_intent == Some(TextRenderIntent::Branding) && self.uuid.is_none() {
            return Err(EngineError::Validation(
                "A footprint branding mark needs its own element UUID".into(),
            ));
        }
        Ok(())
    }
}

impl TextOptions {
    /// An old unlayered silk text follows its placement's existing silk layer.
    pub fn resolve_layer(
        &self,
        layers: &[crate::board::StackupLayer],
        placement: i32,
        legacy: i32,
    ) -> Result<i32, EngineError> {
        use crate::board::StackupLayerType;
        let Some(role) = self.layer else {
            return Ok(legacy);
        };
        let mut copper = layers
            .iter()
            .filter(|l| l.layer_type == StackupLayerType::Copper);
        let front = copper.next().ok_or_else(|| {
            EngineError::Validation("No exterior copper for footprint text".into())
        })?;
        let back = placement != front.id;
        if back && copper.last().is_none_or(|l| l.id != placement) {
            return Err(EngineError::Validation(
                "Cannot place footprint text on an interior layer".into(),
            ));
        }
        let mut matching = layers.iter().filter(|l| role.matches_board_layer(back, l));
        match (matching.next(), matching.next()) {
            (Some(layer), None) => Ok(layer.id),
            _ => Err(EngineError::Validation(
                "The declared footprint text layer is missing or ambiguous".into(),
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FootprintDimension {
    #[serde(flatten)]
    pub measurement_fields: super::fabrication_constraint::DimensionFields,
    pub uuid: Uuid,
    pub from: crate::ir::geometry::Point,
    pub to: crate::ir::geometry::Point,
    pub layer: DimensionLayer,
    #[serde(default)]
    pub text: Option<String>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DimensionLayer {
    Role(FootprintDrawingLayer),
    Board(i32),
}
impl FootprintDimension {
    pub fn placed(
        &self,
        part: &crate::board::PlacedPackage,
        layers: &[crate::board::StackupLayer],
    ) -> Result<crate::board::Dimension, EngineError> {
        use crate::board::StackupLayerType as T;
        let mut copper = layers.iter().filter(|l| l.layer_type == T::Copper);
        let front = copper.next().ok_or_else(|| {
            EngineError::Validation("Missing board exterior for a footprint dimension".into())
        })?;
        let back = part.layer != front.id;
        if back && !copper.last().is_some_and(|l| l.id == part.layer) {
            return Err(EngineError::Validation(
                "Footprint dimension needs an exterior placement".into(),
            ));
        }
        let mut candidates = layers.iter().filter(|l| match self.layer {
            DimensionLayer::Board(id) => l.id == id,
            DimensionLayer::Role(r) => r.matches_board_layer(back, l),
        });
        let layer = match (candidates.next(), candidates.next()) {
            (Some(l), None) => l.id,
            _ => {
                return Err(EngineError::Validation(
                    "Footprint dimension layer is missing or ambiguous".into(),
                ));
            }
        };
        let transform =
            |p| crate::substrate::component_pad_source::place_cardinal_point(p, part, back);
        Ok(crate::board::Dimension {
            uuid: Uuid::new_v5(&part.uuid, self.uuid.as_bytes()),
            from: transform(self.from)?,
            to: transform(self.to)?,
            layer,
            text: self.text.clone(),
        })
    }
}

pub fn emits(intent: Option<TextRenderIntent>, flag: Option<bool>) -> bool {
    match intent.unwrap_or_default() {
        TextRenderIntent::Branding => flag.unwrap_or(false),
        TextRenderIntent::Manufacturing => flag.unwrap_or(true),
        _ => false,
    }
}

impl super::Footprint {
    pub(crate) fn validate_annotations(&self) -> Result<(), EngineError> {
        let mut ids = std::collections::HashSet::new();
        let mut reserve = |id: Uuid| {
            if id.is_nil() || !ids.insert(id) {
                Err(EngineError::Validation(
                    "Duplicate or nil footprint element UUID".into(),
                ))
            } else {
                Ok(())
            }
        };
        self.fabrication.validate(&mut reserve)?;
        for drawing in &self.drawings {
            reserve(drawing.uuid)?;
        }
        for dimension in &self.dimensions {
            reserve(dimension.uuid)?;
            dimension.measurement_fields.measurement()?;
        }
        for primitive in self
            .silkscreen
            .iter()
            .chain(&self.fab)
            .chain(&self.mechanical)
            .chain(&self.assembly)
        {
            if let super::Primitive::Text { options, .. } = primitive {
                options.validate()?;
                if let Some(id) = options.uuid {
                    reserve(id)?;
                }
            }
        }
        let references = self
            .dimensions
            .iter()
            .filter_map(|d| d.measurement_fields.features.as_ref())
            .flat_map(|features| features.iter())
            .chain(
                self.fabrication
                    .board_edge_reference
                    .iter()
                    .map(|r| &r.feature),
            );
        for feature in references {
            if let super::fabrication_constraint::Feature::Element(id) = feature {
                let owned = ids.contains(id)
                    || self.pads.contains_key(id)
                    || self.mounting_holes.iter().any(|h| h.uuid == *id)
                    || self.pour_keepouts.iter().any(|k| k.uuid == *id)
                    || self
                        .mask_openings
                        .iter()
                        .chain(&self.stencil_windows)
                        .any(|w| w.uuid == *id);
                if !owned {
                    return Err(EngineError::Validation(
                        "Constraint references an unknown footprint element".into(),
                    ));
                }
            }
        }
        Ok(())
    }
}

pub fn placed_text_position(
    local: crate::ir::geometry::Point,
    placement: &crate::board::PlacedPackage,
    back: bool,
) -> Result<crate::ir::geometry::Point, EngineError> {
    if placement.rotation.rem_euclid(90) == 0 {
        return crate::substrate::component_pad_source::place_cardinal_point(
            local, placement, back,
        );
    }
    let invalid = || {
        EngineError::Validation("Footprint text position outside supported rotation range".into())
    };
    if local.x.unsigned_abs() > 1 << 52 || local.y.unsigned_abs() > 1 << 52 {
        return Err(invalid());
    }
    let (s, c) = (placement.rotation as f64).to_radians().sin_cos();
    let x = if back { -local.x } else { local.x } as f64;
    let y = local.y as f64;
    Ok(crate::ir::geometry::Point::new(
        placement
            .position
            .x
            .checked_add((x * c - y * s).round() as i64)
            .ok_or_else(invalid)?,
        placement
            .position
            .y
            .checked_add((x * s + y * c).round() as i64)
            .ok_or_else(invalid)?,
    ))
}

pub(super) fn read_primitives<'de, D: serde::Deserializer<'de>>(
    input: D,
) -> Result<Vec<super::Primitive>, D::Error> {
    use serde::de::Error;
    Vec::<serde_json::Value>::deserialize(input)?
        .into_iter()
        .map(|value| {
            let style = value
                .get("Text")
                .map(|v| serde_json::from_value::<TextOptions>(v.clone()))
                .transpose()
                .map_err(D::Error::custom)?;
            let mut primitive = serde_json::from_value(value).map_err(D::Error::custom)?;
            if let (Some(s), super::Primitive::Text { options, .. }) = (style, &mut primitive) {
                *options = s
            }
            Ok(primitive)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pool::Primitive;
    use serde_json::{Value, json};

    #[derive(Deserialize, Serialize)]
    struct FootprintTextFixture {
        #[serde(deserialize_with = "read_primitives")]
        silkscreen: Vec<Primitive>,
    }

    #[test]
    fn shared_symbol_primitive_ignores_unowned_style_while_footprint_owns_it() {
        let legacy = json!({"Text":{"position":{"x":0,"y":0},"rotation":0,"text":"A","layer":17}});
        let shared: Primitive = serde_json::from_value(legacy.clone()).unwrap();
        assert!(matches!(shared,Primitive::Text{options,..} if options.is_empty()));
        assert!(
            serde_json::from_value::<FootprintTextFixture>(json!({"silkscreen":[legacy]})).is_err()
        );
        let fixture = json!({"silkscreen":[{"Text":{"position":{"x":0,"y":0},"rotation":0,"text":"A","layer":"front_silkscreen","height_nm":2000000,"mirrored":true}}]});
        let typed: FootprintTextFixture = serde_json::from_value(fixture.clone()).unwrap();
        assert_eq!(serde_json::to_value(typed).unwrap(), fixture);
    }

    #[test]
    fn legacy_text_keeps_its_exact_fields_after_footprint_roundtrip() {
        let fixture =
            json!({"silkscreen":[{"Text":{"position":{"x":0,"y":0},"rotation":90,"text":"REF"}}]});
        let typed: FootprintTextFixture = serde_json::from_value(fixture.clone()).unwrap();
        let roundtrip: Value = serde_json::to_value(typed).unwrap();
        assert_eq!(roundtrip, fixture);
    }
}
