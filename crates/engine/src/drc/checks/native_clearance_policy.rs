//! Per-check native policy projection over the already captured DesignModel.
//! This has no persistence or write path and never narrows authored priorities.
use super::*;
use crate::board::nominal_geometry::GeometryError;
use crate::error::EngineError;
use crate::rules::native_policy::PolicyRules;
use crate::substrate::DesignModel;
use std::collections::{BTreeMap, BTreeSet};

pub(in crate::drc) fn has_native_clearance_policy(
    model: &DesignModel,
) -> Result<bool, EngineError> {
    crate::rules::native_policy::has_rule_kind(model, "clearance_copper")
}

pub(super) enum ComparisonError {
    Geometry(GeometryError),
    Policy(String),
}

impl std::fmt::Debug for ComparisonError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Geometry(error) => std::fmt::Debug::fmt(error, f),
            Self::Policy(reason) => write!(f, "native clearance policy: {reason}"),
        }
    }
}

impl From<GeometryError> for ComparisonError {
    fn from(error: GeometryError) -> Self {
        Self::Geometry(error)
    }
}

type NetMinimum = Result<Option<i64>, String>;

pub(super) struct ClearancePolicies<'a> {
    board: &'a Board,
    native: Option<BTreeMap<(Uuid, LayerId), NetMinimum>>,
    netless: BTreeMap<LayerId, NetMinimum>,
}

impl<'a> ClearancePolicies<'a> {
    pub(super) fn capture(board: &'a Board, model: Option<&DesignModel>) -> Self {
        let mut netless = BTreeMap::new();
        let native = model.map(|model| {
            // Decode once per check; select once per actual Net/layer rather
            // than decoding the entire Rule source for every geometric pair.
            let rules = PolicyRules::from_model(model);
            let layers = board
                .tracks
                .values()
                .map(|track| track.layer)
                .chain(
                    board
                        .stackup
                        .layers
                        .iter()
                        .filter(|layer| layer.layer_type == crate::board::StackupLayerType::Copper)
                        .map(|layer| layer.id),
                )
                .collect::<BTreeSet<_>>();
            let mut policies = BTreeMap::new();
            let minimum = |net: Option<&crate::board::Net>, layer| -> NetMinimum {
                rules
                    .as_ref()
                    .map_err(ToString::to_string)?
                    .select_on_layer("clearance_copper", net, layer)
                    .map_err(|e| e.to_string())?
                    .map(|rule| {
                        rule["params"]["min_nm"]
                            .as_i64()
                            .ok_or_else(|| "Native clearance minimum is not an integer".to_owned())
                    })
                    .transpose()
            };
            for layer in &layers {
                netless.insert(*layer, minimum(None, *layer));
                for net in board.nets.values() {
                    let class = board.net_classes.get(&net.class);
                    let value = minimum(Some(net), *layer)
                        .map(|rule| rule.or_else(|| class.map(|c| c.clearance)));
                    policies.insert((net.uuid, *layer), value);
                }
            }
            policies
        });
        Self {
            board,
            native,
            netless,
        }
    }

    pub(super) fn netless(&self, layer: LayerId) -> Result<i64, ComparisonError> {
        if self.native.is_none() {
            return Ok(super::DEFAULT_COPPER_CLEARANCE_NM);
        }
        self.netless
            .get(&layer)
            .ok_or_else(|| ComparisonError::Policy("Uncaptured copper layer".into()))?
            .as_ref()
            .map(|n| n.unwrap_or(super::DEFAULT_COPPER_CLEARANCE_NM))
            .map_err(|e| ComparisonError::Policy(e.clone()))
    }
    pub(super) fn required(
        &self,
        a: Uuid,
        b: Uuid,
        layer: LayerId,
    ) -> Result<i64, ComparisonError> {
        let Some(native) = &self.native else {
            return Ok(super::required_clearance_nm(self.board, a, b));
        };
        let get = |net| {
            native
                .get(&(net, layer))
                .ok_or_else(|| {
                    ComparisonError::Policy("Net/layer has no captured source policy".into())
                })?
                .as_ref()
                .copied()
                .map_err(|reason| ComparisonError::Policy(reason.clone()))
        };
        Ok(match (get(a)?, get(b)?) {
            (Some(a), Some(b)) => a.max(b),
            (Some(value), None) | (None, Some(value)) => value,
            // The legacy checker already uses this only when both classes are
            // absent. An applicable-policy error never reaches this fallback.
            (None, None) => super::DEFAULT_COPPER_CLEARANCE_NM,
        })
    }
}

pub(in crate::drc) fn native_clearance_unavailable(board: Uuid, reason: String) -> DrcViolation {
    let objects = vec![board];
    let code = "nominal_geometry_unavailable";
    DrcViolation {
        id: stable_violation_id(code, RuleType::ClearanceCopper, None, &objects),
        code: code.into(),
        rule_type: RuleType::ClearanceCopper,
        severity: DrcSeverity::Error,
        message: format!("Native clearance cannot certify its source: {reason}"),
        location: None,
        objects,
        fingerprint: None,
        standards_basis: None,
        rule_revision: None,
        import_key: None,
        waived: false,
    }
}
