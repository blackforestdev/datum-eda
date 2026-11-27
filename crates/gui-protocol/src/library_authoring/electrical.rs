//! Disposable Unit pin and Symbol anchor intent; creation through the shared writer.
use super::*;
use std::collections::BTreeMap;

mod anchor_designator;
mod graphics;
mod pin_metadata;
mod saved;
mod symbol_fields;
pub use graphics::GraphicDraft;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ElectricalDraft {
    pub original: Option<Value>,
    pub graphics: GraphicDraft,
    pub symbol_fields: symbol_fields::SymbolFieldDraft,
    pub unit_label: Option<String>,
    pub pin_id: Option<Uuid>,
    pin_metadata: BTreeMap<Uuid, pin_metadata::PinMetadataDraft>,
    pub pins: Map<String, Value>,
    pub anchors: Map<String, Value>,
    pub anchor_id: Option<Uuid>,
    cleared_designators: std::collections::BTreeSet<Uuid>,
    pub new_anchor: bool,
    pub unit_pins: BTreeMap<String, Vec<(String, String)>>,
}

impl ElectricalDraft {
    /// Display choices only; retained names remain unchanged for admission checks.
    pub fn named_unit_pin_choices(&self, unit: &str) -> Vec<(String, String)> {
        let Ok(unit) = unit.parse::<Uuid>() else {
            return Vec::new();
        };
        let mut choices = self
            .unit_pins
            .iter()
            .find(|(id, _)| id.parse::<Uuid>().ok() == Some(unit))
            .map(|(_, pins)| pins.clone())
            .unwrap_or_default();
        let mut counts = BTreeMap::<String, usize>::new();
        for (_, name) in &choices {
            *counts.entry(name.trim().to_owned()).or_default() += 1;
        }
        for (id, name) in &mut choices {
            let label = name.trim();
            if label.is_empty() || counts.get(label).copied().unwrap_or(0) > 1 {
                *name = format!(
                    "{} · {id}",
                    if label.is_empty() {
                        "Logical pin"
                    } else {
                        label
                    }
                );
            }
        }
        choices
    }

    pub fn selected_new_pin(&self) -> bool {
        self.pin_id.is_some_and(|id| {
            self.pins
                .keys()
                .any(|key| key.parse::<Uuid>().ok() == Some(id))
                && self
                    .original
                    .as_ref()
                    .and_then(|raw| raw["pins"].as_object())
                    .is_some_and(|pins| !pins.keys().any(|k| k.parse::<Uuid>().ok() == Some(id)))
        })
    }
}
fn pin_key(pins: &Map<String, Value>, id: Uuid) -> Result<String, String> {
    let matches: Vec<_> = pins
        .keys()
        .filter(|k| k.parse::<Uuid>().ok() == Some(id))
        .collect();
    if matches.len() != 1 {
        return Err("Logical pin identity is missing or ambiguous".into());
    }
    Ok(matches[0].clone())
}

impl LibraryDraft {
    pub(super) fn electrical_fields(&mut self, browser: &LibraryBrowser) {
        if self.kind == "units" {
            self.electrical.pin_id = Some(Uuid::new_v4());
            self.field("pin_name", "Pin name", None, vec![]);
            self.field(
                "pin_type",
                "Electrical type",
                None,
                [
                    "Input",
                    "Output",
                    "Bidirectional",
                    "Passive",
                    "PowerIn",
                    "PowerOut",
                    "OpenCollector",
                    "OpenEmitter",
                    "TriState",
                    "NoConnect",
                ]
                .into_iter()
                .map(|s| (s.into(), s.into()))
                .collect(),
            );
            return;
        }
        self.electrical.unit_pins = browser
            .entries
            .iter()
            .filter(|e| e.kind == "units" && e.warning.is_none())
            .map(|e| {
                let pins = e
                    .raw
                    .get("pins")
                    .and_then(Value::as_object)
                    .into_iter()
                    .flat_map(|m| m.iter())
                    .filter_map(|(id, pin)| {
                        Some((
                            id.parse::<Uuid>().ok()?.to_string(),
                            pin.get("name")?.as_str()?.into(),
                        ))
                    })
                    .collect();
                (e.id.to_string(), pins)
            })
            .collect();
        if self.create {
            self.field("grid_pitch_nm", "Symbol grid pitch (nm)", None, vec![]);
        }
        self.field("unit", "Named Unit", None, named(browser, "units"));
        for (key, label) in [
            ("rect_min_x", "Body minimum X (nm)"),
            ("rect_min_y", "Body minimum Y (nm)"),
            ("rect_max_x", "Body maximum X (nm)"),
            ("rect_max_y", "Body maximum Y (nm)"),
            ("rect_width", "Body stroke width (nm)"),
        ] {
            self.field(key, label, None, vec![]);
        }
        self.field(
            "body_fill",
            "Body fill",
            None,
            choices(&[("false", "Outline"), ("true", "Filled")]),
        );
        self.field("anchor_pin", "Named Unit pin", None, vec![]);
        self.field("anchor_x", "Anchor X (nm)", None, vec![]);
        self.field("anchor_y", "Anchor Y (nm)", None, vec![]);
        self.field(
            "anchor_orientation",
            "Pin stub direction",
            None,
            choices(&[
                ("Left", "Left"),
                ("Right", "Right"),
                ("Up", "Up"),
                ("Down", "Down"),
            ]),
        );
        self.field("anchor_length", "Pin stub length (nm)", None, vec![]);
        self.field(
            "anchor_decoration",
            "Pin decoration",
            None,
            choices(&[
                ("none", "None"),
                ("inverted", "Inverted"),
                ("clock", "Clock"),
                ("inverted_clock", "Inverted clock"),
                ("active_low", "Active low"),
                ("edge_triggered", "Edge triggered"),
                ("differential", "Differential"),
            ]),
        );
    }

    pub(super) fn refresh_unit_pin_choices(&mut self) {
        let choices = self
            .electrical
            .named_unit_pin_choices(&self.electrical_unit());
        if let Some(field) = self.fields.iter_mut().find(|f| f.key == "anchor_pin") {
            field.choices = choices;
            // Retain authored intent; a changed Unit must explicitly resolve old anchors.
        }
    }

    pub fn electrical_pins(&self) -> Result<Map<String, Value>, String> {
        if !self.create && !self.electrical.selected_new_pin() {
            return self.saved_pins();
        }
        let mut pins = self.electrical.pins.clone();
        let name = self.value("pin_name").trim();
        if !name.is_empty() {
            let id = self
                .electrical
                .pin_id
                .ok_or("Add a pin before entering its name")?;
            if self.value("pin_type").is_empty() {
                return Err("Choose the pin electrical type".into());
            }
            pins.insert(
                id.to_string(),
                json!({"name":name,"electrical_type":self.value("pin_type")}),
            );
        } else if !self.value("pin_type").is_empty()
            || self
                .electrical
                .pin_id
                .is_some_and(|id| pins.contains_key(&id.to_string()))
        {
            return Err("Enter a pin name, or remove the draft pin".into());
        }
        Ok(pins)
    }

    pub fn electrical_anchors(&self) -> Result<Map<String, Value>, String> {
        if !self.create && !self.electrical.new_anchor {
            return self.saved_anchors();
        }
        let mut anchors = self.electrical.anchors.clone();
        if !self.value("anchor_pin").is_empty() {
            let pin = self.uuid("anchor_pin")?;
            let matches = anchors
                .values()
                .filter(|row| row["pin"].as_str().and_then(|s| s.parse::<Uuid>().ok()) == Some(pin))
                .count();
            if matches > 1 {
                return Err("Symbol anchor identity is ambiguous".into());
            }
            if !self.create && matches == 0 && self.original_anchor(pin) {
                if anchors
                    .keys()
                    .any(|key| key.parse::<Uuid>().ok() == Some(pin))
                {
                    return Err(
                        "Adding the original pin conflicts with its saved anchor correction".into(),
                    );
                }
                return Err(
                    "This anchor was removed in this draft; choose a different Unit pin or cancel"
                        .into(),
                );
            }
            if matches == 1 && self.electrical.anchor_id != Some(pin) {
                return Err(
                    "This Unit pin already has an anchor; select that anchor to edit it".into(),
                );
            }
            if let Some(previous) = self.electrical.anchor_id {
                let key = pin_key(&anchors, previous)?;
                anchors.remove(&key);
            }
            if self.value("anchor_orientation").is_empty() {
                return Err("Choose the pin stub direction".into());
            }
            anchors.insert(
                pin.to_string(),
                json!({
                    "pin":pin,
                    "position":{"x":self.length("anchor_x")?,"y":self.length("anchor_y")?},
                    "style":{"orientation":self.value("anchor_orientation"),
                        "length_nm":self.length("anchor_length")?,"decoration":if self.value("anchor_decoration").is_empty() {"none"} else {self.value("anchor_decoration")}}
                }),
            );
        } else if (!self.create && self.electrical.new_anchor)
            || self.electrical.anchor_id.is_some()
            || [
                "anchor_x",
                "anchor_y",
                "anchor_orientation",
                "anchor_length",
                "anchor_decoration",
            ]
            .into_iter()
            .any(|key| !self.value(key).is_empty())
        {
            return Err("Choose a named Unit pin for this anchor".into());
        }
        Ok(anchors)
    }

    pub(super) fn electrical_request(&self, fields: &mut Map<String, Value>) -> Result<(), String> {
        if self.kind == "symbols" && (self.create || self.dirty.contains("grid_pitch_nm")) {
            let value = self.value("grid_pitch_nm").trim();
            let pitch = if value.is_empty() {
                Value::Null
            } else {
                let pitch = self.length("grid_pitch_nm")?;
                if pitch <= 0 {
                    return Err("Symbol grid pitch must be positive".into());
                }
                json!(pitch)
            };
            let old = self
                .electrical
                .original
                .as_ref()
                .and_then(|o| o.get("grid_pitch_nm"))
                .unwrap_or(&Value::Null);
            if &pitch != old {
                fields.insert("grid_pitch_nm".into(), pitch);
            }
        }
        if !self.create {
            return self.saved_request(fields);
        }
        if self.kind == "units" {
            fields.insert("pins".into(), self.electrical_pins()?.into());
        } else {
            fields.insert("unit".into(), json!(self.uuid("unit")?));
            let mut body = json!({"Rect":{
                "min":{"x":self.length("rect_min_x")?,"y":self.length("rect_min_y")?},
                "max":{"x":self.length("rect_max_x")?,"y":self.length("rect_max_y")?},
                "width":self.length("rect_width")?
            }});
            if self.value("body_fill") == "true" {
                body["Rect"]["filled"] = true.into();
            }
            fields.insert("drawings".into(), json!([body]));
            fields.insert(
                "pin_anchors".into(),
                self.electrical_anchors()?
                    .into_iter()
                    .map(|(_, anchor)| anchor)
                    .collect::<Vec<_>>()
                    .into(),
            );
        }
        Ok(())
    }

    pub fn switch_pin(&mut self, index: Option<usize>, remove: bool) -> Result<(), String> {
        if self.kind != "units" {
            return Err("Logical pin authoring requires a Unit draft".into());
        }
        if !self.create && remove && self.electrical.pin_id.is_none() {
            return Err("Select an existing logical pin to remove".into());
        }
        let selected = if let Some(index) = index {
            let key = self
                .electrical
                .pins
                .keys()
                .nth(index)
                .ok_or("Choose an existing logical pin")?;
            let id = key.parse().map_err(|_| "Logical pin identity is invalid")?;
            Some(pin_key(&self.electrical.pins, id)?)
        } else {
            None
        };
        let pins = if remove {
            None
        } else {
            Some(self.electrical_pins()?)
        };
        self.leave_pin_metadata(remove)?;
        if remove {
            if let Some(id) = self.electrical.pin_id {
                if let Ok(key) = pin_key(&self.electrical.pins, id) {
                    self.electrical.pins.remove(&key);
                } else if !self.create {
                    return Err("Select an existing logical pin to remove".into());
                }
            }
        } else if let Some(pins) = pins {
            self.electrical.pins = pins;
        }
        let raw = selected
            .as_ref()
            .and_then(|id| self.electrical.pins.get(id))
            .cloned();
        self.electrical.pin_id = selected
            .and_then(|id| id.parse().ok())
            .or_else(|| (!remove).then(Uuid::new_v4));
        if !self.create && index.is_none() && !remove {
            // The explicit Add action owns this disposable row immediately.
            // Merely typing with no selection cannot create a saved pin.
            self.electrical.pins.insert(
                self.electrical.pin_id.unwrap().to_string(),
                json!({"name":"","electrical_type":""}),
            );
        }
        for (key, target) in [("pin_name", "name"), ("pin_type", "electrical_type")] {
            let value = raw
                .as_ref()
                .and_then(|r| {
                    r.get(target).and_then(Value::as_str).or_else(|| {
                        (target == "electrical_type")
                            .then(|| r.get("direction").and_then(Value::as_str))
                            .flatten()
                    })
                })
                .unwrap_or("");
            self.fields
                .iter_mut()
                .find(|f| f.key == key)
                .unwrap()
                .set_text(value.into());
        }
        self.bind_pin_metadata();
        self.preview = None;
        self.refusal = None;
        Ok(())
    }

    fn original_anchor(&self, id: Uuid) -> bool {
        self.electrical
            .original
            .as_ref()
            .and_then(|raw| raw["pin_anchors"].as_array())
            .is_some_and(|rows| {
                rows.iter()
                    .any(|r| r["pin"].as_str().and_then(|s| s.parse::<Uuid>().ok()) == Some(id))
            })
    }
    fn anchor_editor_fields(&mut self) {
        if self.electrical.new_anchor || self.electrical.anchor_id.is_some() {
            if !self.fields.iter().any(|f| f.key == "anchor_pin") {
                self.field("anchor_pin", "Named Unit pin", None, vec![]);
                let pin = self.fields.pop().unwrap();
                let index = self
                    .fields
                    .iter()
                    .position(|f| f.key == "anchor_x")
                    .unwrap();
                self.fields.insert(index, pin);
            }
            self.refresh_unit_pin_choices();
        } else {
            self.fields.retain(|f| f.key != "anchor_pin");
        }
    }

    pub fn switch_anchor(&mut self, index: Option<usize>, remove: bool) -> Result<(), String> {
        if self.kind != "symbols" {
            return Err("Pin anchor authoring requires a Symbol draft".into());
        }
        if !self.create
            && remove
            && self.electrical.anchor_id.is_none()
            && !self.electrical.new_anchor
        {
            return Err("Select an existing anchor to remove".into());
        }
        let selected = if let Some(index) = index {
            let key = self
                .electrical
                .anchors
                .keys()
                .nth(index)
                .ok_or("Choose an existing anchor")?;
            let id = key
                .parse()
                .map_err(|_| "Anchor pin identity is malformed")?;
            Some(pin_key(&self.electrical.anchors, id)?)
        } else {
            None
        };
        if remove {
            if let Some(id) = self.electrical.anchor_id {
                let key = pin_key(&self.electrical.anchors, id)?;
                if !self.create && !self.electrical.new_anchor {
                    let buffered = self.electrical.anchors[&key]["pin"]
                        .as_str()
                        .and_then(|s| s.parse::<Uuid>().ok());
                    let desired = self.value("anchor_pin").parse::<Uuid>().ok();
                    if desired.map_or(buffered != Some(id), |target| target != id) {
                        return Err(
                            "Resolve this anchor's pin correction before removing the same row"
                                .into(),
                        );
                    }
                }
                self.electrical.anchors.remove(&key);
            }
        } else {
            self.electrical.anchors = self.electrical_anchors()?;
        }
        if remove && let Some(id) = self.electrical.anchor_id {
            self.electrical.cleared_designators.remove(&id);
        }
        let raw = selected
            .as_ref()
            .and_then(|id| self.electrical.anchors.get(id))
            .cloned();
        self.electrical.anchor_id = selected.and_then(|id| id.parse().ok());
        if !self.create {
            self.electrical.new_anchor = !remove
                && self
                    .electrical
                    .anchor_id
                    .is_none_or(|id| !self.original_anchor(id));
            self.anchor_editor_fields();
        }
        for (key, pointer) in [
            ("anchor_pin", "/pin"),
            ("anchor_x", "/position/x"),
            ("anchor_y", "/position/y"),
            ("anchor_orientation", "/style/orientation"),
            ("anchor_length", "/style/length_nm"),
            ("anchor_decoration", "/style/decoration"),
        ] {
            let value = raw.as_ref().and_then(|r| {
                let flat = match key {
                    "anchor_orientation" => r.get("orientation"),
                    "anchor_length" => r.get("length_nm"),
                    "anchor_decoration" => r.get("decoration"),
                    _ => None,
                };
                flat.filter(|v| !v.is_null()).or_else(|| r.pointer(pointer))
            });
            let Some(field) = self.fields.iter_mut().find(|f| f.key == key) else {
                continue;
            };
            let text = value
                .filter(|v| !v.is_null())
                .map_or_else(String::new, |v| {
                    v.as_str()
                        .map(str::to_owned)
                        .unwrap_or_else(|| v.to_string())
                });
            field.set_text(if key == "anchor_pin" {
                text.parse::<Uuid>()
                    .map(|pin| pin.to_string())
                    .unwrap_or(text)
            } else {
                text
            });
        }
        self.preview = None;
        self.refusal = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod add_pin_tests;

#[cfg(test)]
mod add_anchor_tests;

#[cfg(test)]
mod remove_anchor_tests;

#[cfg(test)]
mod remove_pin_tests;

#[cfg(test)]
mod relink_anchor_tests;

#[cfg(test)]
mod line_tests;

#[cfg(test)]
mod rect_tests;

#[cfg(test)]
mod text_tests;

#[cfg(test)]
mod symbol_field_tests;

#[cfg(test)]
mod pin_metadata_tests;

#[cfg(test)]
mod anchor_designator_tests;

#[cfg(test)]
#[path = "electrical/circle_tests.rs"]
mod circle_tests;

#[cfg(test)]
#[path = "electrical/arc_tests.rs"]
mod arc_tests;
