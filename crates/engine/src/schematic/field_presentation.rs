//! Placed-symbol text overrides. Absent attributes use the automatic sheet layout.
use super::Point;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldAppearance {
    /// Absolute sheet anchor, like an explicitly positioned custom field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<Point>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height_nm: Option<i64>,
    /// Clockwise quarter-turn orientation on the sheet. Missing in legacy projects.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotation_deg: Option<i32>,
}

impl FieldAppearance {
    fn is_empty(&self) -> bool {
        self.position.is_none() && self.height_nm.is_none() && self.rotation_deg.is_none()
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolFieldPresentation {
    #[serde(default, skip_serializing_if = "FieldAppearance::is_empty")]
    pub reference: FieldAppearance,
    #[serde(default, skip_serializing_if = "FieldAppearance::is_empty")]
    pub value: FieldAppearance,
}

impl SymbolFieldPresentation {
    pub(crate) fn is_empty(&self) -> bool {
        self.reference.is_empty() && self.value.is_empty()
    }

    pub(crate) fn transform_positions<E>(
        &mut self,
        transform: impl Fn(Point) -> Result<Point, E>,
    ) -> Result<(), E> {
        for field in [&mut self.reference, &mut self.value] {
            field.position = field.position.map(&transform).transpose()?;
        }
        Ok(())
    }

    pub(crate) fn named_fields(&self) -> [(&'static str, &FieldAppearance); 2] {
        [("reference", &self.reference), ("value", &self.value)]
    }
}
