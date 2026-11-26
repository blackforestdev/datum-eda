use std::collections::HashMap;

use crate::ir::geometry::{Point, Polygon};
use crate::schematic::ConnectivityDiagnosticInfo;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub mod artwork_function;
pub use artwork_function::ArtworkFunction;
mod board_info;
mod board_root_exports;
mod board_types;
mod dimension;
pub mod graphics;
mod net_graph;
pub mod nominal_geometry;
pub mod nominal_predicates;
pub mod occupied_copper;
pub(crate) mod occupied_region;
mod pad;
mod polygon;
pub mod quadratic3;
pub mod query_pad;
mod radical_sign;
pub mod route_proposal;
mod route_surface;
mod rule_set;
mod stackup;
mod text;
pub mod track_contact;
use net_graph::{BoardNetGraph, PadPoint, nearest_pin_pair, segment_length_nm};

pub use board_root_exports::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Board {
    pub uuid: Uuid,
    pub name: String,
    pub stackup: Stackup,
    #[serde(default)]
    pub pad_expansion_setup: PadExpansionSetup,
    pub outline: Polygon,
    pub packages: HashMap<Uuid, PlacedPackage>,
    pub pads: HashMap<Uuid, PlacedPad>,
    pub tracks: HashMap<Uuid, Track>,
    pub vias: HashMap<Uuid, Via>,
    pub zones: HashMap<Uuid, Zone>,
    pub nets: HashMap<Uuid, Net>,
    pub net_classes: HashMap<Uuid, NetClass>,
    pub rules: RuleSet,
    pub keepouts: Vec<Keepout>,
    pub dimensions: Vec<Dimension>,
    pub texts: Vec<BoardText>,
}

impl Board {
    pub fn stackup_info(&self) -> StackupInfo {
        let mut layers = self.stackup.layers.clone();
        layers.sort_by_key(|layer| layer.id);
        StackupInfo { layers }
    }

    pub fn diagnostics(&self) -> Vec<ConnectivityDiagnosticInfo> {
        let mut diagnostics = Vec::new();
        let mut arc_ids = self
            .tracks
            .values()
            .filter(|track| track.midpoint.is_some())
            .map(|track| track.uuid)
            .collect::<Vec<_>>();
        arc_ids.sort();
        arc_ids.dedup();
        if !arc_ids.is_empty() {
            diagnostics.push(ConnectivityDiagnosticInfo {kind:"nominal_connectivity_unavailable".into(),severity:"warning".into(),message:"legacy airwire estimates do not establish complete nominal arc connectivity; use qualified authority".into(),objects:arc_ids});
        }
        let unrouted_by_net: HashMap<Uuid, usize> = {
            let mut counts = HashMap::new();
            let (airwires, failures) = self.unrouted_with_failures();
            for (net, (pad, error)) in failures {
                diagnostics.push(ConnectivityDiagnosticInfo {
                    kind: "nominal_connectivity_unavailable".into(),
                    severity: "warning".into(),
                    message: format!(
                        "polygon pad {pad} contact on net {net} could not be resolved: {error:?}"
                    ),
                    objects: vec![net, pad],
                });
            }
            for airwire in airwires {
                *counts.entry(airwire.net).or_insert(0) += 1;
            }
            counts
        };

        for net in self.net_info() {
            if net.tracks == 0 && net.vias == 0 && net.zones == 0 {
                diagnostics.push(ConnectivityDiagnosticInfo {
                    kind: "net_without_copper".into(),
                    severity: "info".into(),
                    message: format!("board net {} has no imported copper geometry", net.name),
                    objects: vec![net.uuid],
                });
            } else if net.vias > 0 && net.tracks == 0 && net.zones == 0 {
                diagnostics.push(ConnectivityDiagnosticInfo {
                    kind: "via_only_net".into(),
                    severity: "warning".into(),
                    message: format!("board net {} is represented only by vias", net.name),
                    objects: vec![net.uuid],
                });
            } else if let Some(airwires) = unrouted_by_net.get(&net.uuid) {
                diagnostics.push(ConnectivityDiagnosticInfo {
                    kind: "partially_routed_net".into(),
                    severity: "warning".into(),
                    message: format!(
                        "board net {} still has {} unrouted connection(s)",
                        net.name, airwires
                    ),
                    objects: vec![net.uuid],
                });
            }
        }

        diagnostics.sort_by(|a, b| {
            a.kind
                .cmp(&b.kind)
                .then_with(|| a.message.cmp(&b.message))
                .then_with(|| a.objects.cmp(&b.objects))
        });
        diagnostics
    }

    fn net_pins(&self, net: Uuid) -> Vec<NetPinRef> {
        let mut pins: Vec<_> = self
            .pads
            .values()
            .filter(|pad| pad.net == Some(net))
            .filter_map(|pad| {
                let package = self.packages.get(&pad.package)?;
                Some(NetPinRef {
                    component: package.reference.clone(),
                    pin: pad.name.clone(),
                })
            })
            .collect();
        pins.sort_by(|a, b| {
            a.component
                .cmp(&b.component)
                .then_with(|| a.pin.cmp(&b.pin))
        });
        pins
    }

    fn net_pad_points(&self, net: Uuid) -> Vec<PadPoint> {
        let mut pins: Vec<_> = self
            .pads
            .values()
            .filter(|pad| pad.net == Some(net))
            .filter_map(|pad| {
                let package = self.packages.get(&pad.package)?;
                Some(PadPoint {
                    component: package.reference.clone(),
                    pin: pad.name.clone(),
                    uuid: pad.uuid,
                    position: pad.position,
                    layers: if pad.copper_layers.is_empty() {
                        vec![pad.layer]
                    } else {
                        pad.copper_layers.clone()
                    },
                    shape: pad.shape.clone(),
                    diameter: pad.diameter,
                    width: pad.width,
                    height: pad.height,
                    rotation: pad.rotation,
                    roundrect_rratio_ppm: pad.roundrect_rratio_ppm,
                })
            })
            .collect();
        pins.sort_by(|a, b| {
            a.component
                .cmp(&b.component)
                .then_with(|| a.pin.cmp(&b.pin))
                .then_with(|| a.position.x.cmp(&b.position.x))
                .then_with(|| a.position.y.cmp(&b.position.y))
        });
        pins
    }

    fn net_connected_pin_groups(
        &self,
        net: Uuid,
        pads: &[PadPoint],
    ) -> Result<Vec<Vec<PadPoint>>, net_graph::ContactFailure> {
        let graph = BoardNetGraph::build(self, net, pads)?;
        let mut pad_groups: HashMap<usize, Vec<PadPoint>> = HashMap::new();
        for (pad_idx, pad) in pads.iter().enumerate() {
            let root = graph.root_of_pad(pad_idx);
            pad_groups.entry(root).or_default().push(pad.clone());
        }

        let mut groups: Vec<_> = pad_groups.into_values().collect();
        for group in &mut groups {
            group.sort_by(|a, b| {
                a.component
                    .cmp(&b.component)
                    .then_with(|| a.pin.cmp(&b.pin))
                    .then_with(|| a.position.x.cmp(&b.position.x))
                    .then_with(|| a.position.y.cmp(&b.position.y))
            });
        }
        groups.sort_by(|a, b| {
            a[0].component
                .cmp(&b[0].component)
                .then_with(|| a[0].pin.cmp(&b[0].pin))
        });
        Ok(groups)
    }
}

#[cfg(test)]
mod tests;
