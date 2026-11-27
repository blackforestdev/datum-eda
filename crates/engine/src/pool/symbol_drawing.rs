//! A Symbol body can fill the interior of a closed drawing independently of its stroke.
use super::Primitive;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolDrawing {
    pub geometry: Primitive,
    pub filled: bool,
}

impl SymbolDrawing {
    /// An interior may be painted with no outline stroke.
    pub fn valid_width(width: i64, filled: bool) -> bool {
        width > 0 || (filled && width == 0)
    }
}

impl From<Primitive> for SymbolDrawing {
    fn from(geometry: Primitive) -> Self {
        Self {
            geometry,
            filled: false,
        }
    }
}

impl<'de> Deserialize<'de> for SymbolDrawing {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        let raw = Value::deserialize(deserializer)?;
        let filled = raw
            .as_object()
            .and_then(|obj| obj.values().next())
            .and_then(|shape| shape.get("filled"))
            .map(|v| {
                v.as_bool()
                    .ok_or_else(|| D::Error::custom("Symbol drawing filled must be a boolean"))
            })
            .transpose()?
            .unwrap_or(false);
        let geometry = serde_json::from_value(raw).map_err(D::Error::custom)?;
        if filled {
            match &geometry {
                Primitive::Rect { min, max, width }
                    if min.x < max.x && min.y < max.y && *width >= 0 =>
                {
                    ()
                }
                Primitive::Circle { radius, width, .. } if *radius > 0 && *width >= 0 => (),
                Primitive::Polygon { polygon, width } if *width >= 0 => {
                    crate::board::occupied_copper::validate_polygon(polygon).map_err(|reason| {
                        D::Error::custom(format!("invalid filled Symbol polygon: {reason:?}"))
                    })?;
                }
                _ => {
                    return Err(D::Error::custom(
                        "Symbol body fill requires a closed rectangle, circle or polygon with an interior",
                    ));
                }
            }
        }
        Ok(Self { geometry, filled })
    }
}

impl Serialize for SymbolDrawing {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::Error;
        if !self.filled {
            return self.geometry.serialize(serializer);
        }
        let mut shape = serde_json::to_value(&self.geometry).map_err(S::Error::custom)?;
        let fields = shape
            .as_object_mut()
            .and_then(|v| v.values_mut().next())
            .and_then(Value::as_object_mut)
            .ok_or_else(|| S::Error::custom("invalid Symbol drawing"))?;
        fields.insert("filled".into(), true.into());
        shape.serialize(serializer)
    }
}
