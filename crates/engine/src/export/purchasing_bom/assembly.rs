use super::*;
use crate::substrate::component_pad_source::{
    ComponentPadSource, PinnedPadLibrarySource, source_value,
};

pub(super) type Contacts = BTreeMap<Uuid, (Uuid, Uuid)>;

pub(super) fn contacts(value: &Value) -> Result<Contacts, EngineError> {
    if value.is_null() {
        return Ok(Contacts::new());
    }
    let pairs: BTreeMap<Uuid, crate::pool::PadMapEntry> = serde_json::from_value(value.clone())?;
    Ok(pairs
        .into_iter()
        .map(|(pad, p)| (pad, (p.gate, p.pin)))
        .collect())
}

pub(super) fn default_contacts(model: &DesignModel, part: &Value) -> Result<Contacts, EngineError> {
    let id: Option<Uuid> = serde_json::from_value(part["default_pin_pad_map"].clone())?;
    let Some(id) = id else {
        return contacts(&part["pad_map"]);
    };
    let object = model
        .objects
        .get(&id)
        .filter(|o| o.domain == "pool" && o.kind == "pin_pad_maps")
        .ok_or_else(|| invalid("Part default PinPadMap is unavailable"))?;
    let shard = model
        .source_shards
        .iter()
        .find(|s| s.shard_id == object.source_shard_id)
        .ok_or_else(|| invalid("PinPadMap has no resolved source"))?;
    let map = model.materialized_source_shard_value_by_relative_path(&shard.relative_path)?;
    if map["part"] != part["uuid"]
        || (!map["footprint"].is_null()
            && !part["default_footprint"].is_null()
            && map["footprint"] != part["default_footprint"])
    {
        return Err(invalid(
            "Part default PinPadMap belongs to a different Part or Footprint",
        ));
    }
    contacts(&map["mappings"])
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Assembly {
    pub land: Option<Uuid>,
    land_revision: Option<String>,
    pub contacts: Contacts,
}

pub(super) fn selected(
    model: &DesignModel,
    board: &Value,
    placement: &Placement,
    part: &Candidate,
) -> Result<Assembly, EngineError> {
    let initial = Assembly {
        land: part.footprint,
        land_revision: None,
        contacts: part.contacts.clone(),
    };
    let Some(instance) = placement.occurrence else {
        return Ok(initial);
    };
    let key = instance.to_string();
    let mut sources = None;
    if let Some(pads) = board["component_pads"][&key].as_array() {
        for raw in pads {
            let pad: ComponentPadSource = serde_json::from_value(raw.clone())?;
            if let Some(binding) = pad.source_binding {
                if binding.package_id != instance
                    || binding.part.object_id != placement.part
                    || binding.package.object_id != placement.package
                {
                    return Err(invalid(
                        "BOM placement disagrees with its frozen physical source",
                    ));
                }
                let pins = (binding.land_pattern, binding.pin_pad_map);
                if sources.as_ref().is_some_and(|other| other != &pins) {
                    return Err(invalid(
                        "Placed pads do not identify one assembly requirement",
                    ));
                }
                sources = Some(pins);
            }
        }
    }
    if sources.is_none()
        && let Some(value) = board["component_padless_footprint_pins"].get(&key)
    {
        let land: PinnedPadLibrarySource = serde_json::from_value(value.clone())?;
        sources = Some((land, None));
    }
    let Some((land, map)) = sources else {
        return Ok(initial);
    };
    let connectivity = if let Some(pin) = map {
        contacts(&source_value(model, &pin)?["mappings"])?
    } else {
        initial.contacts
    };
    Ok(Assembly {
        land: Some(land.object_id),
        land_revision: Some(land.record_hash),
        contacts: connectivity,
    })
}
