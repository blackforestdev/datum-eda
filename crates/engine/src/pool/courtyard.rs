//! Typed placement clearance and its independently verified derivation inputs.
use super::{FootprintCurve, FootprintFace, IpcDensityLevel};
use crate::{
    error::EngineError,
    ir::geometry::{Point, Polygon},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CourtyardState {
    Waived,
    Inherited,
    DerivedVerified,
    Unresolved,
}

impl CourtyardState {
    pub fn display_label(self) -> &'static str {
        match self {
            Self::Waived => "Waived",
            Self::Inherited => "Inherited",
            Self::DerivedVerified => "Derived (verified)",
            Self::Unresolved => "Unresolved (clearance unknown)",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Waived => "waived",
            Self::Inherited => "inherited",
            Self::DerivedVerified => "derived_verified",
            Self::Unresolved => "unresolved",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoundaryStroke {
    pub uuid: Uuid,
    pub width_nm: i64,
    pub curve: FootprintCurve,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CourtyardBoundary {
    pub face: FootprintFace,
    pub outer: Vec<BoundaryStroke>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holes: Vec<Vec<BoundaryStroke>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CourtyardDefinition {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub courtyard_state: Option<CourtyardState>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub courtyard_boundaries: Vec<CourtyardBoundary>,
}

impl CourtyardDefinition {
    pub fn state(&self, has_polygon: bool, package: &Value) -> CourtyardState {
        let inherited = !self.courtyard_boundaries.is_empty() || has_polygon;
        match self.courtyard_state {
            Some(CourtyardState::Waived) => CourtyardState::Waived,
            Some(CourtyardState::Inherited) if inherited => CourtyardState::Inherited,
            _ if verified_rectangle(package).is_some() => CourtyardState::DerivedVerified,
            _ if inherited => CourtyardState::Inherited,
            _ => CourtyardState::Unresolved,
        }
    }
}

/// Author a new front contour while retaining the independent back face and
/// unknown fields on the original payload. Older stored sources are upgraded
/// before the edit so their back-face strokes survive the new revision.
pub fn replace_front_polygon(raw: &mut Value, polygon: Polygon) -> Result<(), EngineError> {
    legacy::decode(raw)?;
    let fields = raw
        .as_object_mut()
        .ok_or_else(|| EngineError::Validation("Expected a Footprint object".into()))?;
    if let Some(boundaries) = fields.get_mut("courtyard_boundaries") {
        let boundaries = boundaries.as_array_mut().ok_or_else(|| {
            EngineError::Validation("Invalid Footprint courtyard boundaries".into())
        })?;
        boundaries.retain(|boundary| boundary["face"] != "front");
        if boundaries.is_empty() {
            fields.remove("courtyard_boundaries");
        }
    }
    fields.remove("additional_courtyards");
    fields.insert("courtyard".into(), serde_json::to_value(polygon)?);
    Ok(())
}

pub fn verified_rectangle(package: &Value) -> Option<Polygon> {
    if package.get("body_dimensions_basis")?.as_str()? != "verified"
        || package.get("density_class_basis")?.as_str()? != "verified"
    {
        return None;
    }
    let density: IpcDensityLevel =
        serde_json::from_value(package.get("density_class")?.clone()).ok()?;
    let body = package.get("body_dimensions")?;
    let half_extent = |field: &str| {
        let span = body.get(field)?.as_i64()?;
        if span <= 0 {
            return None;
        }
        (span / 2)
            .checked_add(span % 2)?
            .checked_add(density.courtyard_excess_nm())
    };
    let x = half_extent("x_nm")?;
    let y = half_extent("y_nm")?;
    Some(Polygon {
        vertices: vec![
            Point::new(-x, -y),
            Point::new(x, -y),
            Point::new(x, y),
            Point::new(-x, y),
        ],
        closed: true,
    })
}

impl CourtyardBoundary {
    /// Historical face-level lists may hold several disjoint contours.
    pub(crate) fn from_strokes(face: FootprintFace, strokes: Vec<BoundaryStroke>) -> Vec<Self> {
        let ends = |s: &BoundaryStroke| match s.curve {
            FootprintCurve::Line { from, to } | FootprintCurve::Arc { from, to, .. } => {
                Some([(from.x, from.y), (to.x, to.y)])
            }
            _ => None,
        };
        let mut at = std::collections::BTreeMap::<_, Vec<usize>>::new();
        for (i, s) in strokes.iter().enumerate() {
            for v in ends(s).into_iter().flatten() {
                at.entry(v).or_default().push(i)
            }
        }
        let mut items: Vec<_> = strokes.into_iter().map(Some).collect();
        let mut result = Vec::new();
        for i in 0..items.len() {
            if items[i].is_none() {
                continue;
            }
            let mut pending = vec![i];
            let mut outer = Vec::new();
            while let Some(index) = pending.pop() {
                if let Some(s) = items[index].take() {
                    for v in ends(&s).into_iter().flatten() {
                        if let Some(neighbors) = at.remove(&v) {
                            pending.extend(neighbors)
                        }
                    }
                    outer.push((index, s));
                }
            }
            outer.sort_by_key(|(i, _)| *i);
            result.push(Self {
                face,
                outer: outer.into_iter().map(|(_, s)| s).collect(),
                holes: vec![],
            });
        }
        result
    }
}

impl CourtyardBoundary {
    pub fn validate(
        &self,
        mut reserve: impl FnMut(Uuid) -> Result<(), EngineError>,
    ) -> Result<(), EngineError> {
        for ring in std::iter::once(&self.outer).chain(&self.holes) {
            if ring.is_empty() {
                return Err(EngineError::Validation("Empty courtyard boundary".into()));
            }
            for stroke in ring {
                reserve(stroke.uuid)?;
                if stroke.width_nm < 0 {
                    return Err(EngineError::Validation(
                        "Negative courtyard stroke width".into(),
                    ));
                }
                if stroke.range_finding(self.face).is_some() {
                    continue;
                }
                for g in stroke.curve.projected_geometry(Ok)? {
                    g.validate().map_err(|e| {
                        EngineError::Validation(format!("Invalid courtyard boundary: {e:?}"))
                    })?;
                }
            }
        }
        Ok(())
    }
}

impl BoundaryStroke {
    pub fn range_finding(&self, face: FootprintFace) -> Option<super::ArtworkRangeFinding> {
        super::footprint_artwork_limit::curve_range(
            &self.curve,
            self.uuid,
            self.width_nm,
            crate::board::ArtworkFunction::boundary(face == FootprintFace::Back),
        )
    }
}

impl CourtyardBoundary {
    pub fn strokes(&self) -> impl Iterator<Item = &BoundaryStroke> {
        self.outer.iter().chain(self.holes.iter().flatten())
    }
}

pub(crate) mod legacy;

pub fn selected_package(
    model: &crate::substrate::DesignModel,
    placement: Uuid,
) -> Result<Value, EngineError> {
    use crate::substrate::component_pad_source::{placement_producer, source_value};
    let Some(pin) = placement_producer(model, placement)?
        .and_then(|p| p.pointer("/pad_source_transition/target_package"))
    else {
        return Ok(Value::Null);
    };
    source_value(model, &serde_json::from_value(pin.clone())?)
}

#[derive(Debug, Serialize)]
pub struct PlacedClearance {
    #[serde(skip)]
    pub uses_typed_boundaries: bool,
    pub component: Uuid,
    pub courtyard_state: CourtyardState,
    pub boundaries: Vec<PlacedBoundary>,
}
#[derive(Debug, Serialize)]
pub struct PlacedBoundary {
    pub face: FootprintFace,
    pub outer: Vec<PlacedStroke>,
    pub holes: Vec<Vec<PlacedStroke>>,
}
#[derive(Debug, Serialize)]
pub struct PlacedStroke {
    pub source: Uuid,
    pub uuid: Uuid,
    pub width_nm: i64,
    pub geometry: Vec<crate::board::graphics::GraphicGeometry>,
}

impl PlacedStroke {
    pub fn range_finding(&self, face: FootprintFace) -> Option<super::ArtworkRangeFinding> {
        let [crate::board::graphics::GraphicGeometry::Arc { from, midpoint, to }] =
            self.geometry.as_slice()
        else {
            return None;
        };
        super::footprint_artwork_limit::curve_range(
            &FootprintCurve::Arc {
                from: *from,
                midpoint: *midpoint,
                to: *to,
            },
            self.source,
            self.width_nm,
            crate::board::ArtworkFunction::boundary(face == FootprintFace::Back),
        )
    }
}

impl super::Footprint {
    pub fn resolved_courtyard(&self, package: &Value) -> (CourtyardState, Vec<CourtyardBoundary>) {
        let definition = &self.fabrication.courtyard;
        let has_legacy = std::iter::once(&self.courtyard)
            .chain(&self.additional_courtyards)
            .any(|p| p.closed && p.vertices.len() >= 3);
        let state = definition.state(has_legacy, package);
        let polygon_boundary = |p: &Polygon, ordinal: usize| {
            let id = Uuid::new_v5(
                &self.uuid,
                format!("placement-boundary-{ordinal}").as_bytes(),
            );
            CourtyardBoundary {
                face: FootprintFace::Front,
                outer: vec![BoundaryStroke {
                    uuid: id,
                    width_nm: 0,
                    curve: FootprintCurve::Outline {
                        vertices: p.vertices.clone(),
                    },
                }],
                holes: vec![],
            }
        };
        let contours = match state {
            CourtyardState::Waived | CourtyardState::Unresolved => Vec::new(),
            CourtyardState::DerivedVerified => verified_rectangle(package)
                .iter()
                .map(|p| polygon_boundary(p, 0))
                .collect(),
            CourtyardState::Inherited => {
                let mut contours = definition.courtyard_boundaries.clone();
                contours.extend(
                    std::iter::once(&self.courtyard)
                        .chain(&self.additional_courtyards)
                        .filter(|p| p.closed && p.vertices.len() >= 3)
                        .enumerate()
                        .map(|(i, p)| polygon_boundary(p, i)),
                );
                contours
            }
        };
        (state, contours)
    }
    pub fn placed_courtyard(
        &self,
        package: &Value,
        part: &crate::board::PlacedPackage,
        stack: &crate::board::Stackup,
    ) -> Result<PlacedClearance, EngineError> {
        let front = stack
            .layers
            .iter()
            .find(|l| l.layer_type == crate::board::StackupLayerType::Copper)
            .ok_or_else(|| {
                EngineError::Validation("Courtyard requires an exterior copper face".into())
            })?;
        let back = part.layer != front.id;
        let place = |s: &BoundaryStroke| -> Result<PlacedStroke, EngineError> {
            Ok(PlacedStroke {
                source: s.uuid,
                uuid: Uuid::new_v5(&part.uuid, s.uuid.as_bytes()),
                width_nm: s.width_nm,
                geometry: s.curve.projected_geometry(|p| {
                    crate::substrate::component_pad_source::place_cardinal_point(p, part, back)
                })?,
            })
        };
        let (state, boundaries) = self.resolved_courtyard(package);
        let mut placed = Vec::new();
        for b in boundaries {
            let face = if back ^ (b.face == FootprintFace::Back) {
                FootprintFace::Back
            } else {
                FootprintFace::Front
            };
            let ring = |r: &[BoundaryStroke]| r.iter().map(place).collect::<Result<Vec<_>, _>>();
            placed.push(PlacedBoundary {
                face,
                outer: ring(&b.outer)?,
                holes: b.holes.iter().map(|h| ring(h)).collect::<Result<_, _>>()?,
            });
        }
        Ok(PlacedClearance {
            uses_typed_boundaries: state == CourtyardState::DerivedVerified
                || self.fabrication.courtyard.courtyard_state.is_some()
                || !self.fabrication.courtyard.courtyard_boundaries.is_empty(),
            component: part.uuid,
            courtyard_state: state,
            boundaries: placed,
        })
    }
}

pub fn placements(
    model: &crate::substrate::DesignModel,
    board: &Value,
) -> Result<Vec<PlacedClearance>, EngineError> {
    placements_from(model, &mut super::FrozenFootprints::for_model(model, board))
}

pub fn placements_from(
    model: &crate::substrate::DesignModel,
    sources: &mut super::FrozenFootprints<'_>,
) -> Result<Vec<PlacedClearance>, EngineError> {
    let board = sources.board();
    use crate::substrate::component_pad_source::{
        PinnedPadLibrarySource, placement_producer, source_value,
    };
    let mut result = Vec::new();
    let Some(packages) = board["packages"].as_object().filter(|p| !p.is_empty()) else {
        return Ok(result);
    };
    let stack = serde_json::from_value(board["stackup"].clone())?;
    for (owner, raw_part) in packages {
        let part: crate::board::PlacedPackage = serde_json::from_value(raw_part.clone())?;
        let fp = match sources.get(owner)? {
            Some(footprint) => footprint,
            None => {
                let Some(transition) = placement_producer(model, part.uuid)?
                    .and_then(|v| v.get("pad_source_transition"))
                else {
                    continue;
                };
                let pattern: PinnedPadLibrarySource =
                    serde_json::from_value(transition["target_land_pattern"].clone())?;
                let package: PinnedPadLibrarySource =
                    serde_json::from_value(transition["target_package"].clone())?;
                if pattern.object_id == package.object_id {
                    continue;
                }
                super::Footprint::from_persisted(source_value(model, &pattern)?)?
            }
        };
        result.push(fp.placed_courtyard(&selected_package(model, part.uuid)?, &part, &stack)?);
    }
    Ok(result)
}
