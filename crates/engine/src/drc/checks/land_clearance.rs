//! Check local Padstack clearance against copper at its exact placed geometry.
use super::native_clearance_policy::{ClearancePolicies, ComparisonError};
use super::*;
use crate::board::{
    nominal_geometry::{DistanceBoundary, GeometryError},
    occupied_copper as copper,
    query_pad::QueryPadGeometry,
};
use crate::pool::PadstackClearancePolicy;
use crate::substrate::{
    DesignModel, SourceShardKind,
    component_pad_source::{ComponentPadProjection, component_pad_projection},
};

type Check<T> = Result<T, ComparisonError>;
const STRICT: DistanceBoundary = DistanceBoundary::Strict;

fn local(policy: PadstackClearancePolicy) -> i64 {
    match policy {
        PadstackClearancePolicy::Inherit => 0,
        PadstackClearancePolicy::OverrideNm(n) => n,
    }
}

struct LandCheck<'a> {
    model: &'a DesignModel,
    board: &'a Board,
    projection: &'a ComponentPadProjection,
    policies: ClearancePolicies<'a>,
}

impl LandCheck<'_> {
    fn gap(
        &self,
        a: Uuid,
        b: Uuid,
        na: Option<Uuid>,
        nb: Option<Uuid>,
        layer: LayerId,
    ) -> Check<i64> {
        for (id, net) in [(a, na), (b, nb)] {
            if !net.map_or_else(
                || self.projection.intentionally_netless.contains(&id),
                |n| self.board.nets.contains_key(&n),
            ) {
                return Err(GeometryError::UnknownNetAssignment.into());
            }
        }
        let min = match (na.or(nb), nb.or(na)) {
            (Some(x), Some(y)) => self.policies.required(x, y, layer)?,
            // Neither physical marker belongs to a net class. Use the same board
            // default that the ordinary checker applies without either class.
            _ => super::DEFAULT_COPPER_CLEARANCE_NM,
        };
        Ok([a, b]
            .iter()
            .filter_map(|id| self.projection.electrical_clearances.get(id))
            .fold(min, |v, p| v.max(local(*p))))
    }

    fn compare(
        &self,
        geom: &QueryPadGeometry,
        id: Uuid,
        net: Option<Uuid>,
        layers: Result<Vec<LayerId>, GeometryError>,
        mut within: impl FnMut(i64) -> Result<bool, GeometryError>,
    ) -> Check<Option<(LayerId, i64)>> {
        let pad = geom.terminal();
        if pad.net.is_some() && pad.net == net {
            return Ok(None);
        }
        let peers = layers?;
        for layer in copper::pad_layers(&self.board.stackup, pad)? {
            if !peers.contains(&layer) {
                continue;
            }
            let n = self.gap(pad.uuid, id, pad.net, net, layer)?;
            if within(n)? {
                return Ok(Some((layer, n)));
            }
        }
        Ok(None)
    }

    fn peers(&self, geom: &QueryPadGeometry, findings: &mut Findings) {
        let id = geom.terminal().uuid;
        let board = self.board;
        for t in board.tracks.values() {
            let r = self.compare(
                geom,
                t.uuid,
                Some(t.net),
                copper::track_layers(&board.stackup, t),
                |n| geom.track_within(t, n, STRICT),
            );
            record(findings, id, t.uuid, r);
        }
        for v in board.vias.values() {
            let r = self.compare(
                geom,
                v.uuid,
                Some(v.net),
                copper::via_layers(&board.stackup, v),
                |n| match geom {
                    QueryPadGeometry::Integer(p) => copper::pad_via_within(p, v, n, STRICT),
                    _ => Err(GeometryError::UnsupportedPadGeometry),
                },
            );
            record(findings, id, v.uuid, r);
        }
        for z in board.zones.values() {
            let r = self.compare(geom, z.uuid, Some(z.net), Ok(vec![z.layer]), |n| {
                let fill = self
                    .model
                    .current_zone_fill(z.uuid)
                    .ok_or(GeometryError::UnverifiedFillBasis)?;
                let QueryPadGeometry::Integer(p) = geom else {
                    return Err(GeometryError::UnsupportedPadGeometry);
                };
                for island in &fill.islands {
                    if copper::pad_polygon_within(p, island, n, STRICT)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            });
            record(findings, id, z.uuid, r);
        }
        for (other, terminal) in self
            .projection
            .query_pads
            .iter()
            .map(|(id, g)| (id, g.terminal()))
            .chain(
                board
                    .pads
                    .iter()
                    .filter(|(k, _)| !self.projection.query_pads.contains_key(k)),
            )
        {
            if *other == id
                || *other < id && self.projection.electrical_clearances.contains_key(other)
            {
                continue;
            }
            let r = self.compare(
                geom,
                *other,
                terminal.net,
                copper::pad_layers(&board.stackup, terminal),
                |n| {
                    let QueryPadGeometry::Integer(p) = geom else {
                        return Err(GeometryError::UnsupportedPadGeometry);
                    };
                    if matches!(
                        self.projection.query_pads.get(other),
                        Some(QueryPadGeometry::SourceRelative(_))
                    ) {
                        return Err(GeometryError::UnsupportedPadGeometry);
                    }
                    copper::pads_within(p, terminal, n, STRICT)
                },
            );
            record(findings, id, *other, r);
        }
    }
}

#[derive(Default)]
struct Findings {
    other: Vec<DrcViolation>,
    pairs: std::collections::BTreeMap<[Uuid; 2], DrcViolation>,
}
impl Findings {
    fn take(rows: &mut Vec<DrcViolation>) -> Self {
        let mut items = Self::default();
        for r in rows.drain(..) {
            if r.rule_type == RuleType::ClearanceCopper
                && let [a, b] = r.objects.as_slice()
            {
                items.pairs.insert([*a, *b], r);
            } else {
                items.other.push(r)
            }
        }
        items
    }
    fn finish(mut self) -> Vec<DrcViolation> {
        self.other.extend(self.pairs.into_values());
        self.other
    }
}

fn record(findings: &mut Findings, a: Uuid, b: Uuid, r: Check<Option<(LayerId, i64)>>) {
    let mut objects = vec![a, b];
    objects.sort();
    // Replace the ordinary track/arc peer result for this exact comparison.
    let key = [objects[0], objects[1]];
    let (code, message) = match r {
        Ok(None) => {
            findings.pairs.remove(&key);
            return;
        }
        Ok(Some((layer, n))) => (
            "clearance_copper",
            format!("Copper is closer than {n} nm to the placed land on layer {layer}"),
        ),
        Err(e) => (
            "nominal_geometry_unavailable",
            format!("Cannot verify placed land clearance: {e:?}"),
        ),
    };
    if code == "clearance_copper" && findings.pairs.get(&key).is_some_and(|r| r.code == code) {
        return;
    }
    findings.pairs.insert(
        key,
        DrcViolation {
            id: stable_violation_id(code, RuleType::ClearanceCopper, None, &objects),
            code: code.into(),
            rule_type: RuleType::ClearanceCopper,
            severity: DrcSeverity::Error,
            message,
            location: None,
            objects,
            fingerprint: None,
            standards_basis: None,
            rule_revision: None,
            import_key: None,
            waived: false,
        },
    );
}

pub(in crate::drc) fn apply(
    model: &DesignModel,
    board: &Board,
    mut prior: Option<Vec<DrcViolation>>,
) -> Option<Vec<DrcViolation>> {
    let Ok(raw) = model.materialized_source_shard_value(SourceShardKind::BoardRoot) else {
        return prior;
    };
    if !raw["component_pads"].as_object().is_some_and(|p| {
        p.values()
            .any(|v| v.as_array().is_some_and(|a| !a.is_empty()))
    }) {
        return prior;
    }
    let findings = prior.get_or_insert_with(|| super::run_clearance_checks(board));
    use super::super::zone_fill_projection::same;
    // The native board may store all placed pads in component_pads. Its
    // separate, optional map of standalone board pads then defaults to empty.
    let mut roots = raw.clone();
    roots
        .as_object_mut()?
        .entry("pads")
        .or_insert_with(|| serde_json::json!({}));
    let source = match serde_json::from_value::<crate::connectivity::BoardCopperSource>(roots) {
        Ok(source) => source,
        Err(error) => {
            findings.push(super::native_clearance_unavailable(
                board.uuid,
                format!("Invalid materialized copper source: {error}"),
            ));
            return prior;
        }
    };
    let matches = source.uuid == board.uuid
        && source.stackup == board.stackup
        && same(&source.tracks, &board.tracks)
        && same(&source.vias, &board.vias)
        && same(&source.zones, &board.zones)
        && same(&source.nets, &board.nets)
        && same(&source.net_classes, &board.net_classes);
    if !matches {
        findings.push(super::native_clearance_unavailable(
            board.uuid,
            "Board differs from its materialized copper source".into(),
        ));
        return prior;
    }
    let projection = match component_pad_projection(model, &raw) {
        Ok(p) => p,
        Err(e) => {
            findings.push(super::native_clearance_unavailable(
                board.uuid,
                e.to_string(),
            ));
            return prior;
        }
    };
    for (id, reason) in &projection.unavailable {
        findings.push(super::native_clearance_unavailable(*id, reason.clone()));
    }
    if projection.electrical_clearances.is_empty() {
        return prior;
    }
    for id in &projection.unadopted_packages {
        findings.push(super::native_clearance_unavailable(
            *id,
            "Unadopted package has no authenticated land geometry".into(),
        ));
    }
    if !board
        .pads
        .iter()
        .all(|(id, p)| source.pads.get(id) == Some(p) || projection.pads.get(id) == Some(p))
        || !source
            .pads
            .iter()
            .all(|(id, p)| board.pads.get(id) == Some(p) || projection.pads.get(id) == Some(p))
    {
        findings.push(super::native_clearance_unavailable(
            board.uuid,
            "Board pads differ from the placed copper source".into(),
        ));
        return prior;
    }
    let mut rows = Findings::take(findings);
    let check = LandCheck {
        board,
        model,
        projection: &projection,
        policies: ClearancePolicies::capture(board, Some(model)),
    };
    for id in projection.electrical_clearances.keys() {
        check.peers(&projection.query_pads[id], &mut rows)
    }
    *findings = rows.finish();
    prior
}
