use std::collections::{HashMap, HashSet};

use rusqlite::{Connection, params, types::Type};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::ir::geometry::{Arc, LayerId, Point, Polygon};

pub mod courtyard;
pub mod fabrication_constraint;
mod footprint;
mod frozen_footprints;
pub use frozen_footprints::FrozenFootprints;
pub(crate) use frozen_footprints::LoadedCourtyards;
pub mod footprint_annotation;
mod footprint_artwork_limit;
pub mod footprint_constraints;
pub mod footprint_copper;
pub mod footprint_process;
pub mod instance_delta;
pub mod layer_span;
pub mod legacy_footprint;
pub mod package_constraints;
pub mod pad_orientation;
pub mod padstack_bore;
pub mod parametric;
pub mod rule_area;
pub use footprint_artwork_limit::ArtworkRangeFinding;
mod footprint_courtyard;
mod footprint_drawing;
mod ipc_footprint;
mod library_graph;
mod library_graph_diagnostics;
mod library_graph_diagnostics_ipc;
mod library_graph_pin_pad_map_compat;
pub use footprint_courtyard::{OpenCourtyard, open_source_courtyard};
mod footprint_keepout;
pub use footprint_keepout::CopperPourKeepout;
mod mounting_hole;
mod slot_bore;
pub use mounting_hole::MountingHole;
pub use slot_bore::SlotBore;
mod package;
mod pad_chamfer;
mod padstack;
mod polygon_land;
pub use pad_chamfer::{PadChamfer, PadCorner};
mod source_corner;
pub use polygon_land::{LandAnchor, PolygonLand};
pub use source_corner::SourceCornerRadius;
mod pin;
pub mod pin_numbers;
mod pin_pad_map;
pub mod process;
mod symbol;
mod symbol_drawing;
pub use symbol_drawing::SymbolDrawing;

pub use footprint::{Footprint, FootprintFace, ProcessOpening, StencilFace, StencilWindow};
pub use footprint_drawing::{
    FootprintCurve, FootprintDrawing, FootprintDrawingLayer, FootprintDrawingProjection,
    placed_footprint_drawings,
};
pub use ipc_footprint::{
    GeneratedIpcFootprint, IpcDensityLevel, IpcFootprintBasis, IpcJValues, IpcSoicSpec,
    IpcSourceDimensions, IpcTwoTerminalChipSpec, generate_ipc7351b_soic,
    generate_ipc7351b_two_terminal_chip,
};
pub use library_graph::{
    LibraryGraph, LibraryGraphDiagnostic, LibraryGraphLegacyPinPadMapMigrationReport,
    LibraryGraphValidationReport, LibraryGraphValidationSummary, LibraryGraphValidationTier,
    LibraryModelBlob,
};
pub use package::{ModelScale, Package, PackageBodyDimensions, PackageTerminal};
pub use padstack::{
    PadFunction, PadZoneConnection, Padstack, PadstackAntipad, PadstackAperture,
    PadstackClearancePolicy, PadstackLayerSpan, PadstackMaskGeometry, PadstackMaskPolicy,
    PadstackPastePolicy, PadstackProcessFaces, PadstackThermal,
};
pub use pin::{AlternateName, LibraryPinElectricalType, Pin, PinDirection, Unit};
pub use pin_pad_map::PinPadMap;
pub use symbol::{
    LibraryCheckState, LibraryCheckStatus, LibraryObjectProvenance, LibrarySymbolField, Symbol,
    SymbolPinAnchor, SymbolPinDecoration, SymbolPinOrientation, SymbolPinStyle,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gate {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub swap_group: Option<u32>,
    pub uuid: Uuid,
    pub name: String,
    pub unit: Uuid,
    pub symbol: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entity {
    pub uuid: Uuid,
    pub name: String,
    pub prefix: String,
    pub manufacturer: String,
    pub gates: HashMap<Uuid, Gate>,
    pub tags: HashSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pad {
    #[serde(default, skip_serializing_if = "pad_orientation::is_zero")]
    pub rotation: i32,
    pub uuid: Uuid,
    pub name: String,
    pub position: Point,
    pub padstack: Uuid,
    pub layer: LayerId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PadMapEntry {
    pub gate: Uuid,
    pub pin: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    #[serde(flatten, default)]
    pub qualification: part_qualification::PartQualification,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub simulation: Option<simulation::SimulationModel>,
    pub uuid: Uuid,
    pub entity: Uuid,
    pub package: Uuid,
    #[serde(default)]
    pub default_footprint: Option<Uuid>,
    #[serde(default)]
    pub default_pin_pad_map: Option<Uuid>,
    /// Printed pin numbers specific to this Part, keyed by Unit and logical pin.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub pin_number_overrides: HashMap<Uuid, HashMap<Uuid, String>>,
    pub pad_map: HashMap<Uuid, PadMapEntry>,
    pub mpn: String,
    pub manufacturer: String,
    #[serde(default)]
    pub manufacturer_jep106: Option<u16>,
    pub value: String,
    pub description: String,
    pub datasheet: String,
    pub parametric: HashMap<String, parametric::PartParameter>,
    pub orderable_mpns: Vec<String>,
    #[serde(default)]
    pub packaging_options: Vec<PackagingOption>,
    pub tags: HashSet<String>,
    pub lifecycle: Lifecycle,
    pub base: Option<Uuid>,
    #[serde(default)]
    pub behavioural_models: Vec<ModelAttachment>,
    #[serde(default)]
    pub thermal: Option<ThermalSpec>,
    #[serde(default)]
    pub supply_chain_offers: Option<Vec<SupplyOffer>>,
    #[serde(default)]
    pub last_supply_chain_check: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PackagingKind {
    Reel {
        tape_width_mm: u16,
        reel_diameter_inch: u8,
        qty_per_reel: u32,
    },
    Tray {
        qty_per_tray: u32,
    },
    Tube {
        qty_per_tube: u32,
    },
    Bag {
        qty_per_bag: u32,
    },
    Cut {
        qty: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackagingOption {
    #[serde(flatten)]
    pub kind: PackagingKind,
    pub mpn_suffix: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThermalSpec {
    pub theta_ja_c_per_w: Option<serde_json::Number>,
    pub theta_jc_top_c_per_w: Option<serde_json::Number>,
    pub theta_jc_bot_c_per_w: Option<serde_json::Number>,
    pub theta_jb_c_per_w: Option<serde_json::Number>,
    pub max_junction_c: Option<serde_json::Number>,
    pub thermal_reference: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelProvenance {
    pub source: String,
    pub vendor: Option<String>,
    pub fetched_at: Option<String>,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModelRole {
    Spice,
    Ibis,
    IbisIss,
    IbisAmi,
    Touchstone,
    VerilogA,
    VerilogAms,
    VhdlAms,
    CompactThermal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpiceDialect {
    Berkeley3,
    Ngspice,
    LTspice,
    PSpice,
    HSpice,
    Xyce,
    Spectre,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EncryptionScheme {
    IbisBird176,
    PSpiceEncryptIt,
    HSpiceAvantHash,
    LTspiceObfuscation,
    SpectreEncrypt,
    Other(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ModelFormatMetadata {
    Spice {
        ngspice_validates: Option<bool>,
    },
    Ibis {
        ibis_version: String,
        has_ami: bool,
    },
    IbisAmi {
        ami_version: String,
        platform_binaries: HashMap<String, String>,
    },
    Touchstone {
        ports: u32,
        frequency_start_hz: serde_json::Number,
        frequency_end_hz: serde_json::Number,
    },
    None,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelAttachment {
    pub uuid: Uuid,
    pub model_uuid: Uuid,
    pub role: ModelRole,
    pub dialect: Option<SpiceDialect>,
    pub model_names: Vec<String>,
    pub encrypted: bool,
    pub encryption_scheme: Option<EncryptionScheme>,
    pub provenance: Option<ModelProvenance>,
    pub format_metadata: ModelFormatMetadata,
    #[serde(default)]
    pub reviewed: Option<ModelReviewState>,
    #[serde(default)]
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ModelReviewState {
    pub approved: bool,
    #[serde(default)]
    pub reviewed_by: Option<String>,
    #[serde(default)]
    pub reviewed_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupplyPriceBreak {
    pub qty: u32,
    pub price: serde_json::Number,
    pub currency: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupplyOffer {
    pub distributor: String,
    pub price_breaks: Vec<SupplyPriceBreak>,
    pub stock: Option<u32>,
    pub lead_time_weeks: Option<u32>,
    pub link: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lifecycle {
    Active,
    Nrnd,
    Eol,
    Obsolete,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelRef {
    pub path: String,
    #[serde(default)]
    pub format: ModelFormat,
    #[serde(default)]
    pub transform: Transform3D,
    #[serde(default)]
    pub provenance: Option<ModelProvenance>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Point3D {
    pub x: i64,
    pub y: i64,
    pub z: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Euler3D {
    pub roll_tenths_deg: i32,
    pub pitch_tenths_deg: i32,
    pub yaw_tenths_deg: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transform3D {
    pub translation_nm: Point3D,
    pub rotation_tenths_deg: Euler3D,
    pub scale: ModelScale,
}

impl Default for Transform3D {
    fn default() -> Self {
        Self {
            translation_nm: Point3D::default(),
            rotation_tenths_deg: Euler3D::default(),
            scale: ModelScale::Uniform(
                serde_json::Number::from_f64(1.0).expect("finite unit scale"),
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ModelFormat {
    #[default]
    Step,
    Wrl,
    Iges,
    Obj,
    Gltf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Primitive {
    Line {
        from: Point,
        to: Point,
        width: i64,
    },
    Rect {
        min: Point,
        max: Point,
        width: i64,
    },
    Circle {
        center: Point,
        radius: i64,
        width: i64,
    },
    Polygon {
        polygon: Polygon,
        width: i64,
    },
    Arc {
        arc: Arc,
        width: i64,
    },
    Text {
        #[serde(flatten, skip_deserializing, default)]
        options: footprint_annotation::TextOptions,
        text: String,
        position: Point,
        rotation: i32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Pool {
    pub units: HashMap<Uuid, Unit>,
    pub symbols: HashMap<Uuid, Symbol>,
    pub entities: HashMap<Uuid, Entity>,
    pub padstacks: HashMap<Uuid, Padstack>,
    pub packages: HashMap<Uuid, Package>,
    #[serde(deserialize_with = "footprint::read_saved_map")]
    pub footprints: HashMap<Uuid, Footprint>,
    pub pin_pad_maps: HashMap<Uuid, PinPadMap>,
    pub parts: HashMap<Uuid, Part>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartSummary {
    pub uuid: Uuid,
    pub mpn: String,
    pub manufacturer: String,
    pub value: String,
    pub package_uuid: Uuid,
    pub package: String,
}

pub struct PoolIndex {
    conn: Connection,
}

impl PoolIndex {
    pub fn open_in_memory() -> Result<Self, rusqlite::Error> {
        let conn = Connection::open_in_memory()?;
        let index = Self { conn };
        index.init_schema()?;
        Ok(index)
    }

    pub fn open(path: impl AsRef<std::path::Path>) -> Result<Self, rusqlite::Error> {
        let conn = Connection::open(path)?;
        let index = Self { conn };
        index.init_schema()?;
        Ok(index)
    }

    fn init_schema(&self) -> Result<(), rusqlite::Error> {
        self.conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS parts (
                uuid TEXT PRIMARY KEY,
                mpn TEXT NOT NULL,
                manufacturer TEXT NOT NULL,
                value TEXT NOT NULL,
                description TEXT NOT NULL,
                package_uuid TEXT NOT NULL,
                package_name TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS part_tags (
                part_uuid TEXT NOT NULL,
                tag TEXT NOT NULL,
                PRIMARY KEY (part_uuid, tag)
            );

            CREATE TABLE IF NOT EXISTS part_parametric (
                part_uuid TEXT NOT NULL,
                key TEXT NOT NULL,
                value TEXT NOT NULL,
                PRIMARY KEY (part_uuid, key)
            );
            "#,
        )?;
        Ok(())
    }

    pub fn insert_part(&self, part: &Part, package_name: &str) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            r#"
            INSERT OR REPLACE INTO parts
                (uuid, mpn, manufacturer, value, description, package_uuid, package_name)
            VALUES
                (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            "#,
            params![
                part.uuid.to_string(),
                part.mpn,
                part.manufacturer,
                part.value,
                part.description,
                part.package.to_string(),
                package_name
            ],
        )?;

        self.conn.execute(
            "DELETE FROM part_tags WHERE part_uuid = ?1",
            params![part.uuid.to_string()],
        )?;
        for tag in &part.tags {
            self.conn.execute(
                "INSERT INTO part_tags (part_uuid, tag) VALUES (?1, ?2)",
                params![part.uuid.to_string(), tag],
            )?;
        }

        self.conn.execute(
            "DELETE FROM part_parametric WHERE part_uuid = ?1",
            params![part.uuid.to_string()],
        )?;
        for (key, parameter) in &part.parametric {
            let value = match parameter {
                parametric::PartParameter::Legacy(text) => text.clone(),
                parametric::PartParameter::Defined(value) => serde_json::to_string(value)
                    .map_err(|err| rusqlite::Error::ToSqlConversionFailure(Box::new(err)))?,
            };
            self.conn.execute(
                "INSERT INTO part_parametric (part_uuid, key, value) VALUES (?1, ?2, ?3)",
                params![part.uuid.to_string(), key, value],
            )?;
        }

        Ok(())
    }

    pub fn rebuild_from_pool(&self, pool: &Pool) -> Result<(), rusqlite::Error> {
        self.conn.execute("DELETE FROM part_tags", [])?;
        self.conn.execute("DELETE FROM part_parametric", [])?;
        self.conn.execute("DELETE FROM parts", [])?;

        for part in pool.parts.values() {
            let package_name = pool
                .packages
                .get(&part.package)
                .map(|p| p.name.as_str())
                .unwrap_or("");
            self.insert_part(part, package_name)?;
        }

        Ok(())
    }

    pub fn search_keyword(&self, query: &str) -> Result<Vec<PartSummary>, rusqlite::Error> {
        let pattern = format!("%{}%", query.to_lowercase());
        let mut stmt = self.conn.prepare(
            r#"
            SELECT DISTINCT p.uuid, p.mpn, p.manufacturer, p.value, p.package_uuid, p.package_name
            FROM parts p
            LEFT JOIN part_tags t ON t.part_uuid = p.uuid
            WHERE lower(p.mpn) LIKE ?1
               OR lower(p.manufacturer) LIKE ?1
               OR lower(p.value) LIKE ?1
               OR lower(p.description) LIKE ?1
               OR lower(p.package_name) LIKE ?1
               OR lower(t.tag) LIKE ?1
            ORDER BY p.manufacturer, p.mpn
            "#,
        )?;

        let rows = stmt.query_map(params![pattern], |row| {
            Ok(PartSummary {
                uuid: parse_stored_uuid(row.get::<_, String>(0)?, 0)?,
                mpn: row.get(1)?,
                manufacturer: row.get(2)?,
                value: row.get(3)?,
                package_uuid: parse_stored_uuid(row.get::<_, String>(4)?, 4)?,
                package: row.get(5)?,
            })
        })?;

        rows.collect()
    }

    pub fn search_parametric(
        &self,
        key: &str,
        value: &str,
    ) -> Result<Vec<PartSummary>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT p.uuid, p.mpn, p.manufacturer, p.value, p.package_uuid, p.package_name
            FROM parts p
            JOIN part_parametric pp ON pp.part_uuid = p.uuid
            WHERE pp.key = ?1 AND pp.value = ?2
            ORDER BY p.manufacturer, p.mpn
            "#,
        )?;

        let rows = stmt.query_map(params![key, value], |row| {
            Ok(PartSummary {
                uuid: parse_stored_uuid(row.get::<_, String>(0)?, 0)?,
                mpn: row.get(1)?,
                manufacturer: row.get(2)?,
                value: row.get(3)?,
                package_uuid: parse_stored_uuid(row.get::<_, String>(4)?, 4)?,
                package: row.get(5)?,
            })
        })?;

        rows.collect()
    }
}

fn parse_stored_uuid(value: String, column_index: usize) -> Result<Uuid, rusqlite::Error> {
    Uuid::parse_str(&value).map_err(|err| {
        rusqlite::Error::FromSqlConversionFailure(column_index, Type::Text, Box::new(err))
    })
}

#[cfg(test)]
#[path = "tests/mod_tests_pool.rs"]
mod tests;

pub(crate) mod panel_intent;

pub mod part_qualification;
pub mod simulation;

pub mod artwork_kind;
pub mod library_artwork;
