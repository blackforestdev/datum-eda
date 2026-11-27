//! Physical contacts through unassigned, filled copper on a placed footprint.
use super::*;
use crate::board::graphics::GraphicGeometry;
use crate::pool::Footprint;
use serde_json::Value;

#[derive(Clone, Debug, Default)]
pub(crate) struct FootprintConductors {
    regions: Vec<(Uuid, Uuid, LayerId, Polygon)>,
    groups: Vec<(Uuid, BTreeSet<Uuid>)>,
}

impl FootprintConductors {
    pub(crate) fn capture(board: &Value) -> Result<Self, crate::error::EngineError> {
        let mut result = Self::default();
        let Some(sources) = board["component_footprint_sources"].as_object() else {
            return Ok(result);
        };
        let stack: Stackup = serde_json::from_value(board["stackup"].clone())?;
        for (key, raw) in sources {
            if !["net_tie_pad_groups", "copper_shapes"]
                .iter()
                .any(|k| raw.get(*k).is_some())
            {
                continue;
            }
            let fp = Footprint::from_frozen_source(
                raw,
                board["component_courtyard_projections"].get(key),
            )?;
            let package: crate::board::PlacedPackage =
                serde_json::from_value(board["packages"][key].clone())?;
            let copper = &fp.fabrication.copper;
            for graphic in copper.placed(&package, &stack)? {
                if let GraphicGeometry::Polygon { outer, .. } = graphic.geometry {
                    result.regions.push((
                        graphic.uuid,
                        package.uuid,
                        graphic.layer,
                        Polygon::new(outer),
                    ));
                }
            }
            let Some(pads) = board["component_pads"][key].as_array() else {
                continue;
            };
            for group in &copper.net_tie_pad_groups {
                let mut members = BTreeSet::new();
                for row in pads {
                    let Some(binding) = row.get("source_binding") else {
                        continue;
                    };
                    let pattern = serde_json::from_value::<Uuid>(
                        binding["land_pattern"]["object_id"].clone(),
                    )?;
                    let library_pad = serde_json::from_value::<Uuid>(
                        binding["library_pad"]["object_id"].clone(),
                    )?;
                    if pattern == fp.uuid
                        && fp
                            .pads
                            .get(&library_pad)
                            .is_some_and(|p| group.contains(&p.name))
                    {
                        members.insert(serde_json::from_value(row["uuid"].clone())?);
                    }
                }
                result.groups.push((package.uuid, members));
            }
        }
        Ok(result)
    }
    pub(crate) fn placed_regions(&self) -> impl Iterator<Item = (Uuid, LayerId, &Polygon)> {
        self.regions
            .iter()
            .map(|(id, _, layer, polygon)| (*id, *layer, polygon))
    }
    pub(crate) fn into_fill_regions(self) -> impl Iterator<Item = (LayerId, Polygon)> {
        self.regions
            .into_iter()
            .map(|(_, _, layer, polygon)| (layer, polygon))
    }

    pub(super) fn direct_tie(&self, a: &Node, b: &Node) -> bool {
        a.reference.class == "pads"
            && b.reference.class == "pads"
            && self.groups.iter().any(|(_, g)| {
                g.contains(&a.reference.source_id) && g.contains(&b.reference.source_id)
            })
    }
}

/// Each region is net-neutral. Form connected islands first so a disconnected
/// region on the same footprint cannot authorize or create a crossing.
#[derive(Default)]
pub(super) struct BridgeContacts {
    pub(super) links: Vec<CopperIsland>,
}
pub(super) struct CopperIsland {
    pub(super) source: Uuid,
    pub(super) layer: LayerId,
    pub(super) contacts: Vec<usize>,
    pub(super) allowed_groups: Vec<BTreeSet<Uuid>>,
}
impl BridgeContacts {
    pub(super) fn build(
        source: &FootprintConductors,
        nodes: &[Node],
    ) -> Result<Self, PhysicalQueryFailure> {
        let mut islands: Vec<(Vec<Node>, BTreeSet<Uuid>)> = Vec::new();
        for (id, owner, layer, poly) in &source.regions {
            let shape =
                Shape::Fill(copper::CertifiedPolygon::new(poly).map_err(|e| geometry([*id], e))?);
            let region = Node {
                reference: reference("footprint_copper", *id),
                net: None,
                layers: vec![*layer],
                bounds: bounds::Bounds::new(&shape),
                shape,
            };
            let mut members = Vec::new();
            let mut owners = BTreeSet::from([*owner]);
            for i in (0..islands.len()).rev() {
                let mut connected = false;
                for peer in &islands[i].0 {
                    if contact(&region, peer)
                        .map_err(|e| geometry([*id, peer.reference.source_id], e))?
                    {
                        connected = true;
                        break;
                    }
                }
                if connected {
                    let (others, who) = islands.swap_remove(i);
                    members.extend(others);
                    owners.extend(who);
                }
            }
            members.push(region);
            islands.push((members, owners));
        }
        let mut links = Vec::new();
        for (regions, owners) in islands {
            let id = regions.iter().map(|r| r.reference.source_id).min().unwrap();
            let mut touched = vec![];
            for (i, n) in nodes.iter().enumerate() {
                for r in &regions {
                    if contact(r, n).map_err(|e| geometry([id, n.reference.source_id], e))? {
                        touched.push(i);
                        break;
                    }
                }
            }
            let mut groups = Vec::new();
            for (owner, group) in &source.groups {
                if owners.len() != 1 || !owners.contains(owner) {
                    continue;
                }
                let pads: Vec<_> = touched
                    .iter()
                    .map(|i| &nodes[*i])
                    .filter(|n| {
                        n.reference.class == "pads" && group.contains(&n.reference.source_id)
                    })
                    .collect();
                let mut local = group.clone();
                for index in &touched {
                    let node = &nodes[*index];
                    // The entrance must actually terminate on a pad of the same net.
                    // A net label, remote trace, or a through trace alone confers no tie membership.
                    let endpoints: Vec<Point> = match &node.shape {
                        Shape::Track(t) => vec![t.from, t.to],
                        Shape::Via(v) => vec![v.position],
                        _ => continue,
                    };
                    let mut landing = false;
                    let mut foreign_pad = false;
                    for pad in &pads {
                        if node.net != pad.net {
                            foreign_pad |= contact(node, pad).map_err(|e| {
                                geometry([node.reference.source_id, pad.reference.source_id], e)
                            })?;
                            continue;
                        }
                        for point in &endpoints {
                            landing |= occupied(pad, *point)
                                .map_err(|e| geometry([pad.reference.source_id], e))?;
                        }
                    }
                    if landing && !foreign_pad {
                        local.insert(node.reference.source_id);
                    }
                }
                groups.push(local);
            }
            links.push(CopperIsland {
                source: id,
                layer: regions[0].layers[0],
                contacts: touched,
                allowed_groups: groups,
            });
        }
        Ok(Self { links })
    }
}
