use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::ir::geometry::Polygon;

use super::{ModelRef, Pad, Primitive};

/// Legacy uniform scales keep their wire representation. Axis scales follow XYZ order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ModelScale {
    Uniform(serde_json::Number),
    Axes([serde_json::Number; 3]),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct PackageBodyDimensions {
    #[serde(default)]
    pub x_nm: Option<i64>,
    #[serde(default)]
    pub y_nm: Option<i64>,
    #[serde(default)]
    pub z_nm: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageTerminal {
    pub uuid: Uuid,
    pub name: String,
    #[serde(default)]
    pub role: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Package {
    pub uuid: Uuid,
    pub name: String,
    #[serde(default)]
    pub package_family: Option<String>,
    #[serde(default)]
    pub package_code: Option<String>,
    #[serde(default)]
    pub mounting_type: Option<String>,
    #[serde(default)]
    pub body_dimensions: Option<PackageBodyDimensions>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stackup_requirement: Option<super::fabrication_constraint::Measurement>,
    #[serde(default)]
    pub terminals: HashMap<Uuid, PackageTerminal>,
    #[serde(default)]
    pub pads: HashMap<Uuid, Pad>,
    #[serde(default = "empty_polygon")]
    pub courtyard: Polygon,
    #[serde(default)]
    pub silkscreen: Vec<Primitive>,
    #[serde(default)]
    pub models_3d: Vec<ModelRef>,
    #[serde(default)]
    pub body_height_nm: Option<i64>,
    #[serde(default)]
    pub body_height_mounted_nm: Option<i64>,
    #[serde(default)]
    pub tags: HashSet<String>,
}

fn empty_polygon() -> Polygon {
    Polygon::new(Vec::new())
}

impl Package {
    pub(crate) fn validate_stackup_requirement(&self) -> Result<(), crate::error::EngineError> {
        if let Some(r) = &self.stackup_requirement {
            r.validate_board_thickness()?;
        }
        Ok(())
    }
}
