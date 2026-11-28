use std::collections::{HashMap, HashSet};

use crate::error::EngineError;
use crate::ir::ids::{import_uuid, namespace_eagle};
use crate::pool::{
    Entity, Gate, Lifecycle, Pad, PadMapEntry, Padstack, Part, Pin, PinPadMap, Pool, Symbol, Unit,
};

use super::parser::{RawDeviceset, RawPackage, RawSymbol};
use super::pool_builder_landpattern::{eagle_body_package, eagle_footprint};

pub(super) fn build_pool(
    library_name: &str,
    raw_symbols: Vec<RawSymbol>,
    raw_packages: Vec<RawPackage>,
    raw_devicesets: Vec<RawDeviceset>,
) -> Result<Pool, EngineError> {
    let ns = namespace_eagle();
    let mut pool = Pool::default();

    let mut unit_by_symbol = HashMap::new();
    let mut pin_by_symbol_and_name = HashMap::new();
    let mut symbol_by_name = HashMap::new();

    for raw in raw_symbols {
        let unit_uuid = import_uuid(&ns, &format!("lbr:{library_name}:unit:{}", raw.name));
        let symbol_uuid = import_uuid(&ns, &format!("lbr:{library_name}:symbol:{}", raw.name));

        let mut pins = HashMap::new();
        for pin in raw.pins {
            let pin_uuid = import_uuid(
                &ns,
                &format!("lbr:{library_name}:symbol:{}:pin:{}", raw.name, pin.name),
            );
            pin_by_symbol_and_name.insert((raw.name.clone(), pin.name.clone()), pin_uuid);
            pins.insert(
                pin_uuid,
                Pin {
                    number: None,
                    uuid: pin_uuid,
                    name: pin.name,
                    direction: pin.direction,
                    swap_group: 0,
                    alternates: Vec::new(),
                },
            );
        }

        pool.units.insert(
            unit_uuid,
            Unit {
                uuid: unit_uuid,
                name: raw.name.clone(),
                manufacturer: String::new(),
                pins,
                tags: HashSet::new(),
            },
        );
        pool.symbols.insert(
            symbol_uuid,
            Symbol {
                uuid: symbol_uuid,
                name: raw.name.clone(),
                unit: unit_uuid,
                fields: Vec::new(),
                grid_pitch_nm: None,
                default_refdes_prefix: None,
                style_profile_assertions: Vec::new(),
                standards_basis: None,
                check_state: None,
                provenance: None,
                drawings: Vec::new(),
                pin_anchors: Vec::new(),
            },
        );

        unit_by_symbol.insert(raw.name.clone(), unit_uuid);
        symbol_by_name.insert(raw.name, symbol_uuid);
    }

    let mut package_pad_by_name = HashMap::new();
    let mut package_footprint_by_name = HashMap::new();

    for raw in raw_packages {
        let package_uuid = import_uuid(&ns, &format!("lbr:{library_name}:package:{}", raw.name));
        let footprint_uuid =
            import_uuid(&ns, &format!("lbr:{library_name}:footprint:{}", raw.name));
        package_footprint_by_name.insert(raw.name.clone(), footprint_uuid);
        let mut pads = HashMap::new();

        for pad in raw.pads {
            let padstack_uuid = import_uuid(
                &ns,
                &format!(
                    "lbr:{library_name}:package:{}:padstack:{}",
                    raw.name, pad.name
                ),
            );
            let pad_uuid = import_uuid(
                &ns,
                &format!("lbr:{library_name}:package:{}:pad:{}", raw.name, pad.name),
            );
            package_pad_by_name.insert((raw.name.clone(), pad.name.clone()), pad_uuid);

            let mut padstack = Padstack {
                drill_nm: pad.drill_nm,
                ..Padstack::new(padstack_uuid, pad.padstack_name)
            };
            // Shared content-addressed identity + name de-embed (PM068 D2(b)), so
            // identical padstack content across any import mints one identity and
            // matches the Coalesce remap survivor.
            let (_address, padstack_uuid) =
                crate::substrate::padstack_content_address::content_identity(
                    &serde_json::to_value(&padstack)?,
                )?;
            padstack.uuid = padstack_uuid;
            padstack.name = String::new();
            pool.padstacks.insert(padstack_uuid, padstack);

            pads.insert(
                pad_uuid,
                Pad {
                    rotation: 0,
                    uuid: pad_uuid,
                    name: pad.name,
                    position: pad.position,
                    padstack: padstack_uuid,
                    layer: pad.layer,
                },
            );
        }

        pool.packages.insert(
            package_uuid,
            eagle_body_package(package_uuid, raw.name.clone()),
        );
        pool.footprints.insert(
            footprint_uuid,
            eagle_footprint(footprint_uuid, package_uuid, raw.name, pads, raw.silkscreen),
        );
    }

    for raw in raw_devicesets {
        let entity_uuid = import_uuid(&ns, &format!("lbr:{library_name}:deviceset:{}", raw.name));
        let mut gates = HashMap::new();
        let mut gate_by_name = HashMap::new();

        for gate in raw.gates {
            let symbol_uuid = *symbol_by_name.get(&gate.symbol).ok_or_else(|| {
                EngineError::Import(format!(
                    "deviceset {} gate {} references unknown symbol {}",
                    raw.name, gate.name, gate.symbol
                ))
            })?;
            let unit_uuid = *unit_by_symbol.get(&gate.symbol).ok_or_else(|| {
                EngineError::Import(format!(
                    "deviceset {} gate {} references unknown unit for symbol {}",
                    raw.name, gate.name, gate.symbol
                ))
            })?;
            let gate_uuid = import_uuid(
                &ns,
                &format!(
                    "lbr:{library_name}:deviceset:{}:gate:{}",
                    raw.name, gate.name
                ),
            );
            gate_by_name.insert(gate.name.clone(), gate_uuid);
            gates.insert(
                gate_uuid,
                Gate {
                    swap_group: None,
                    uuid: gate_uuid,
                    name: gate.name,
                    unit: unit_uuid,
                    symbol: symbol_uuid,
                },
            );
        }

        pool.entities.insert(
            entity_uuid,
            Entity {
                uuid: entity_uuid,
                name: raw.name.clone(),
                prefix: raw.prefix.clone(),
                manufacturer: String::new(),
                gates,
                tags: HashSet::new(),
            },
        );

        let package_by_name: HashMap<_, _> = pool
            .packages
            .values()
            .map(|pkg| (pkg.name.clone(), pkg.uuid))
            .collect();

        for device in raw.devices {
            let part_uuid = import_uuid(
                &ns,
                &format!("lbr:{library_name}:{}:{}", raw.name, device.name),
            );
            let package_uuid = *package_by_name.get(&device.package).ok_or_else(|| {
                EngineError::Import(format!(
                    "device {} in deviceset {} references unknown package {}",
                    device.name, raw.name, device.package
                ))
            })?;
            let footprint_uuid =
                *package_footprint_by_name
                    .get(&device.package)
                    .ok_or_else(|| {
                        EngineError::Import(format!(
                            "device {} in deviceset {} references unknown footprint for package {}",
                            device.name, raw.name, device.package
                        ))
                    })?;
            let pin_pad_map_uuid = import_uuid(
                &ns,
                &format!(
                    "lbr:{library_name}:{}:{}:pin-pad-map",
                    raw.name, device.name
                ),
            );

            let mut pad_map = HashMap::new();
            let mut mappings = HashMap::new();
            for connect in device.connects {
                let gate_uuid = *gate_by_name.get(&connect.gate).ok_or_else(|| {
                    EngineError::Import(format!(
                        "device {} in deviceset {} references unknown gate {}",
                        device.name, raw.name, connect.gate
                    ))
                })?;
                let gate = pool
                    .entities
                    .get(&entity_uuid)
                    .and_then(|entity| entity.gates.get(&gate_uuid))
                    .ok_or_else(|| {
                        EngineError::Import(format!(
                            "gate {} in deviceset {} was not materialized",
                            connect.gate, raw.name
                        ))
                    })?;
                let symbol = pool.symbols.get(&gate.symbol).ok_or_else(|| {
                    EngineError::Import(format!(
                        "gate {} in deviceset {} references missing symbol",
                        connect.gate, raw.name
                    ))
                })?;
                let pin_uuid = *pin_by_symbol_and_name
                    .get(&(symbol.name.clone(), connect.pin.clone()))
                    .ok_or_else(|| {
                        EngineError::Import(format!(
                            "connect {}.{} references unknown pin {}",
                            raw.name, device.name, connect.pin
                        ))
                    })?;
                let pad_uuid = *package_pad_by_name
                    .get(&(device.package.clone(), connect.pad.clone()))
                    .ok_or_else(|| {
                        EngineError::Import(format!(
                            "connect {}.{} references unknown pad {}",
                            raw.name, device.name, connect.pad
                        ))
                    })?;

                let entry = PadMapEntry {
                    gate: gate_uuid,
                    pin: pin_uuid,
                };
                pad_map.insert(pad_uuid, entry.clone());
                mappings.insert(pad_uuid, entry);
            }

            let value = if device.name.is_empty() {
                raw.name.clone()
            } else {
                format!("{} {}", raw.name, device.name)
            };

            pool.parts.insert(
                part_uuid,
                Part {
                    uuid: part_uuid,
                    entity: entity_uuid,
                    package: package_uuid,
                    default_footprint: Some(footprint_uuid),
                    qualification: Default::default(),
                    simulation: None,
                    pin_number_overrides: Default::default(),
                    default_pin_pad_map: Some(pin_pad_map_uuid),
                    pad_map,
                    mpn: String::new(),
                    manufacturer: String::new(),
                    manufacturer_jep106: None,
                    value,
                    description: String::new(),
                    datasheet: String::new(),
                    parametric: HashMap::new(),
                    orderable_mpns: Vec::new(),
                    packaging_options: Vec::new(),
                    tags: HashSet::new(),
                    lifecycle: Lifecycle::Unknown,
                    base: None,
                    behavioural_models: Vec::new(),
                    thermal: None,
                    supply_chain_offers: None,
                    last_supply_chain_check: None,
                },
            );
            pool.pin_pad_maps.insert(
                pin_pad_map_uuid,
                PinPadMap {
                    uuid: pin_pad_map_uuid,
                    part: part_uuid,
                    footprint: Some(footprint_uuid),
                    mappings,
                    tags: HashSet::new(),
                },
            );
        }
    }

    Ok(pool)
}
