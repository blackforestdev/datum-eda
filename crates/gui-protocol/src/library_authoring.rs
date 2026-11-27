//! Disposable form intent. Only explicitly changed fields enter a native write.
use crate::library_browser::{LibraryBrowser, LibraryEntry};
use eda_engine::{
    api::native_write::{
        WriteProvenance,
        library_gui::{LibraryDefinitionRequest, build_definition},
        registry::NativeWriteContext,
    },
    ir::units::{LengthUnit, parse_fixed_length},
    substrate::CommitSource,
};
use serde_json::{Map, Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
use uuid::Uuid;

mod database;
mod electrical;
mod entity;
mod package;
mod padstack;
mod part;
mod part_qualification;
mod pin_pad_map;
pub use electrical::ElectricalDraft;
pub use entity::EntityDraft;
pub use part::PartDraft;
pub use pin_pad_map::{MappingGate, MappingName, PinPadMapDraft};

#[derive(Debug, Clone, PartialEq)]
pub struct LibraryField {
    pub key: &'static str,
    pub label: &'static str,
    pub text: String,
    pub editor: crate::single_line_editor::SingleLineEditor,
    pub choices: Vec<(String, String)>,
    pub selector: bool,
}
impl LibraryField {
    fn set_text(&mut self, text: String) {
        self.editor = crate::single_line_editor::SingleLineEditor::at_end(&text);
        self.text = text;
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LibraryDraft {
    pub create: bool,
    pub id: Uuid,
    pub kind: String,
    pub revision: String,
    pub tip: Option<Uuid>,
    pub fields: Vec<LibraryField>,
    pub dirty: BTreeSet<&'static str>,
    pub focused: usize,
    pub offset: usize,
    pub pad_id: Option<Uuid>,
    pub pads: Map<String, Value>,
    pub removed: BTreeSet<String>,
    pub original_pads: BTreeSet<String>,
    pub terminal_id: Option<Uuid>,
    pub terminals: Map<String, Value>,
    pub electrical: ElectricalDraft,
    pub entity: EntityDraft,
    pub part: PartDraft,
    pub pin_pad_map: PinPadMapDraft,
    pub preview: Option<Value>,
    pub refusal: Option<String>,
}
impl LibraryDraft {
    pub fn can_create(kind: &str) -> bool {
        matches!(
            kind,
            "footprints"
                | "padstacks"
                | "packages"
                | "units"
                | "symbols"
                | "entities"
                | "parts"
                | "pin_pad_maps"
        )
    }
    pub fn begin(
        browser: &LibraryBrowser,
        entry: Option<&LibraryEntry>,
        kind: &str,
        revision: String,
        tip: Option<Uuid>,
    ) -> Result<Self, String> {
        if !Self::can_create(kind) {
            return Err(
                "Authoring is available for Unit, Symbol, Entity, Part, Footprint, Padstack, Package and PinPadMap creation"
                    .into(),
            );
        }
        if kind == "symbols" && browser.database.is_none() && browser.choices("units").is_empty() {
            return Err("Create a named Unit before creating its Symbol".into());
        }
        if kind == "footprints"
            && browser.database.is_none()
            && entry.is_none()
            && browser.choices("packages").is_empty()
        {
            return Err(
                "Footprint creation unavailable: no existing named Package in the project pool"
                    .into(),
            );
        }
        if entry.is_some_and(|e| !e.editable()) {
            return Err("This source is available for inspection only".into());
        }
        let mut draft = Self {
            create: entry.is_none(),
            id: entry.map_or_else(Uuid::new_v4, |e| e.id),
            kind: kind.into(),
            revision,
            tip,
            fields: Vec::new(),
            dirty: BTreeSet::new(),
            focused: 0,
            offset: 0,
            pad_id: None,
            pads: Map::new(),
            removed: BTreeSet::new(),
            original_pads: BTreeSet::new(),
            terminal_id: None,
            terminals: Map::new(),
            electrical: ElectricalDraft::default(),
            entity: EntityDraft::default(),
            part: PartDraft::default(),
            pin_pad_map: PinPadMapDraft::default(),
            preview: None,
            refusal: None,
        };
        let raw = entry.map(|e| &e.raw).unwrap_or(&Value::Null);
        if kind == "pin_pad_maps" {
            draft.pin_pad_map_fields(browser);
            if !draft.create {
                draft.hydrate_saved_map(raw)?;
            }
            return Ok(draft);
        }
        if kind == "parts" {
            draft.part_fields(browser, raw)?;
            return Ok(draft);
        }
        draft.field("name", "Name", raw.get("name"), vec![]);
        if matches!(kind, "units" | "symbols") {
            draft.electrical_fields(browser);
            if !draft.create {
                draft.hydrate_saved(raw)?;
            }
        } else if kind == "entities" {
            draft.entity_fields(browser, raw)?;
        } else if kind == "packages" {
            draft.package_fields(raw);
        } else if kind == "padstacks" {
            draft.padstack_fields(raw);
        } else {
            draft.pads = raw
                .get("pads")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            draft.original_pads = draft.pads.keys().cloned().collect();
            draft.field(
                "package",
                "Named Package",
                raw.get("package"),
                named(browser, "packages"),
            );
            let pad = raw
                .get("pads")
                .and_then(Value::as_object)
                .and_then(|p| p.iter().next());
            draft.pad_id = pad.and_then(|(id, _)| Uuid::parse_str(id).ok());
            let pad = pad.map(|(_, v)| v).unwrap_or(&Value::Null);
            draft.field(
                "pad_name",
                "Pad name (blank = no new pad)",
                pad.get("name"),
                vec![],
            );
            draft.field(
                "padstack",
                "Named Padstack",
                pad.get("padstack"),
                named(browser, "padstacks"),
            );
            draft.field("x", "Pad X (nm)", pad.pointer("/position/x"), vec![]);
            draft.field("y", "Pad Y (nm)", pad.pointer("/position/y"), vec![]);
            draft.field("layer", "Pad layer", pad.get("layer"), vec![]);
            draft.field("rotation", "Pad rotation (°)", pad.get("rotation"), vec![]);
        }
        Ok(draft)
    }
    fn field(
        &mut self,
        key: &'static str,
        label: &'static str,
        value: Option<&Value>,
        choices: Vec<(String, String)>,
    ) {
        let text = match value {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Number(n)) => n.to_string(),
            Some(Value::Bool(b)) => b.to_string(),
            _ => String::new(),
        };
        self.fields.push(LibraryField {
            key,
            label,
            editor: crate::single_line_editor::SingleLineEditor::at_end(&text),
            text,
            choices,
            selector: matches!(
                key,
                "shape"
                    | "plated"
                    | "span"
                    | "mask"
                    | "paste"
                    | "package"
                    | "padstack"
                    | "unit"
                    | "pin_type"
                    | "anchor_pin"
                    | "anchor_orientation"
                    | "anchor_decoration"
                    | "body_fill"
                    | "gate_unit"
                    | "gate_symbol"
                    | "part_entity"
                    | "qualification_state"
                    | "deprecated_preference"
                    | "condition_comparison"
                    | "part_package"
                    | "part_footprint"
                    | "part_map"
                    | "map_part"
                    | "map_footprint"
                    | "map_pad"
                    | "map_gate"
                    | "map_pin"
                    | "map_default"
            ),
        });
    }
    pub fn value(&self, key: &str) -> &str {
        self.fields
            .iter()
            .find(|f| f.key == key)
            .map_or("", |f| f.text.as_str())
    }
    pub fn change(&mut self, text: String) {
        if self.kind == "pin_pad_maps" {
            let key = self.fields[self.focused].key;
            match self.before_map_change(key, &text) {
                Ok(true) => return,
                Err(error) => {
                    self.preview = None;
                    self.refusal = Some(error);
                    return;
                }
                Ok(false) => {}
            }
        }
        if self.fields[self.focused].key == "pin_name"
            && self.electrical.pin_id.is_none()
            && !text.trim().is_empty()
        {
            self.electrical.pin_id = Some(Uuid::new_v4());
        }
        if self.fields[self.focused].key == "terminal_name"
            && self.terminal_id.is_none()
            && !text.trim().is_empty()
        {
            self.terminal_id = Some(Uuid::new_v4());
        }
        if self.fields[self.focused].key == "pad_name"
            && self.pad_id.is_none()
            && !text.trim().is_empty()
        {
            self.pad_id = Some(Uuid::new_v4());
        }
        if self.create
            && self.fields[self.focused].key == "gate_name"
            && self.entity.gate_id.is_none()
            && !text.trim().is_empty()
        {
            self.entity.gate_id = Some(Uuid::new_v4());
        }
        let field = &mut self.fields[self.focused];
        field.set_text(text);
        self.dirty.insert(field.key);
        if self.kind == "symbols" && self.fields[self.focused].key == "unit" {
            self.refresh_unit_pin_choices();
        }
        if self.kind == "entities" && self.fields[self.focused].key == "gate_unit" {
            self.refresh_entity_symbols();
        }
        if self.kind == "parts" && self.fields[self.focused].key == "part_package" {
            self.refresh_part_footprints();
        }
        if self.kind == "parts"
            && matches!(
                self.fields[self.focused].key,
                "part_package" | "part_footprint" | "part_entity"
            )
        {
            self.refresh_part_maps();
        }
        if self.kind == "pin_pad_maps" {
            self.after_map_change(self.fields[self.focused].key);
        }
        self.preview = None;
        self.refusal = None;
    }
    pub fn cycle(&mut self, forward: bool) {
        let field = &self.fields[self.focused];
        if field.choices.is_empty() {
            return;
        }
        let n = field.choices.len();
        let index = field.choices.iter().position(|c| c.0 == field.text);
        let next = index.map_or(0, |i| {
            if forward {
                (i + 1) % n
            } else {
                (i + n - 1) % n
            }
        });
        self.change(field.choices[next].0.clone());
    }
    pub fn request(&self) -> Result<LibraryDefinitionRequest, String> {
        let mut fields = Map::new();
        let changed = |keys: &[&str]| self.create || keys.iter().any(|k| self.dirty.contains(k));
        if !matches!(self.kind.as_str(), "parts" | "pin_pad_maps") && changed(&["name"]) {
            fields.insert("name".into(), json!(self.value("name")));
        }
        if matches!(self.kind.as_str(), "units" | "symbols") {
            self.electrical_request(&mut fields)?;
        } else if self.kind == "pin_pad_maps" {
            self.pin_pad_map_request(&mut fields)?;
        } else if self.kind == "parts" {
            self.part_request(&mut fields)?;
        } else if self.kind == "entities" {
            self.entity_request(&mut fields)?;
        } else if self.kind == "packages" {
            self.package_request(&mut fields)?;
        } else if self.kind == "padstacks" {
            self.padstack_request(&mut fields)?;
        } else {
            if changed(&["package"]) {
                fields.insert("package".into(), json!(self.uuid("package")?));
            }
            let mut pads = self.pads.clone();
            for id in &self.removed {
                pads.insert(id.clone(), Value::Null);
            }
            if changed(&["pad_name", "padstack", "x", "y", "layer", "rotation"])
                && !self.value("pad_name").trim().is_empty()
            {
                // Identity is allocated at draft start, never during repeated preview.
                let id = self.pad_id.ok_or("Start a named pad before preview")?;
                let layer = self
                    .value("layer")
                    .parse::<i32>()
                    .map_err(|_| "Enter a positive layer number")?;
                if layer <= 0 {
                    return Err("Enter a positive layer number".into());
                }
                let pad = pads
                    .entry(id.to_string())
                    .or_insert_with(|| json!({"uuid":id}))
                    .as_object_mut()
                    .ok_or("Pad source is not an object")?;
                if !self.value("rotation").is_empty() {
                    let angle = self
                        .value("rotation")
                        .parse::<i32>()
                        .map_err(|_| "Enter pad rotation in whole degrees")?;
                    pad.insert("rotation".into(), json!(angle));
                } else if changed(&["rotation"]) {
                    pad.insert("rotation".into(), json!(0));
                }
                for (key, value) in [
                    ("name", json!(self.value("pad_name"))),
                    ("padstack", json!(self.uuid("padstack")?)),
                    (
                        "position",
                        json!({"x":self.length("x")?,"y":self.length("y")?}),
                    ),
                    ("layer", json!(layer)),
                ] {
                    if key == "position"
                        && let Some(p) = pad.get_mut(key).and_then(Value::as_object_mut)
                    {
                        p.extend(value.as_object().unwrap().clone());
                    } else {
                        pad.insert(key.into(), value);
                    }
                }
            }
            if self.create
                || changed(&[
                    "pad_name", "padstack", "x", "y", "layer", "rotation", "pads",
                ])
                || !self.removed.is_empty()
            {
                if !self.create {
                    for pad in pads.values_mut() {
                        if let Some(raw) = pad.as_object_mut() {
                            raw.retain(|k, _| {
                                ["uuid", "name", "position", "padstack", "layer", "rotation"]
                                    .contains(&k.as_str())
                            });
                        }
                    }
                }
                fields.insert("pads".into(), Value::Object(pads));
            }
        }
        Ok(LibraryDefinitionRequest {
            kind: self.kind.clone(),
            object_id: self.id,
            pool_path: "pool".into(),
            fields,
        })
    }
    fn length(&self, key: &str) -> Result<i64, String> {
        parse_fixed_length(self.value(key), LengthUnit::Nanometer)
            .map(i64::from)
            .map_err(|e| {
                format!(
                    "{}: {e:?}",
                    self.fields.iter().find(|f| f.key == key).unwrap().label
                )
            })
    }
    fn uuid(&self, key: &str) -> Result<Uuid, String> {
        Uuid::parse_str(self.value(key)).map_err(|_| format!("Choose an existing named {key}"))
    }
    pub fn validate_preview(
        &mut self,
        browser: &LibraryBrowser,
        root: &Path,
    ) -> Result<(), String> {
        if self.kind == "footprints" && !self.value("pad_name").is_empty() && self.pad_id.is_none()
        {
            self.pad_id = Some(Uuid::new_v4());
        }
        let request = self.request()?;
        let model = browser
            .basis
            .as_ref()
            .ok_or("Resolved project source unavailable")?;
        let prepared = build_definition(
            &NativeWriteContext {
                model,
                project_root: root,
            },
            WriteProvenance::new("datum-gui", CommitSource::Manual, "Library preview"),
            request,
            self.create,
        )
        .map_err(|e| e.to_string())?;
        // The prepared batch is inspectable, build-only evidence; never a write.
        self.preview = prepared
            .batch
            .operations
            .into_iter()
            .find_map(|op| match op {
                eda_engine::substrate::Operation::CreatePoolLibraryObject { object, .. }
                | eda_engine::substrate::Operation::SetPoolLibraryObject { object, .. } => {
                    Some(object)
                }
                _ => None,
            });
        self.refusal = None;
        Ok(())
    }
    pub fn switch_pad(&mut self, index: Option<usize>, remove: bool) -> Result<(), String> {
        if self.pad_id.is_some() && !self.value("pad_name").is_empty() {
            let request = self.request()?;
            if let Some(pads) = request.fields.get("pads").and_then(Value::as_object) {
                for (id, pad) in pads {
                    if !pad.is_null() {
                        self.pads.insert(id.clone(), pad.clone());
                    }
                }
            }
        }
        if remove && let Some(id) = self.pad_id.take() {
            self.pads.remove(&id.to_string());
            if self.original_pads.contains(&id.to_string()) {
                self.removed.insert(id.to_string());
            }
        }
        let selected = index
            .and_then(|i| self.pads.iter().nth(i))
            .map(|(id, p)| (id.clone(), p.clone()));
        self.pad_id = selected
            .as_ref()
            .and_then(|(id, _)| Uuid::parse_str(id).ok())
            .or_else(|| (!remove).then(Uuid::new_v4));
        let raw = selected.map(|(_, p)| p).unwrap_or(Value::Null);
        for (field, path) in [
            ("pad_name", "/name"),
            ("padstack", "/padstack"),
            ("x", "/position/x"),
            ("y", "/position/y"),
            ("layer", "/layer"),
            ("rotation", "/rotation"),
        ] {
            let f = self.fields.iter_mut().find(|f| f.key == field).unwrap();
            f.set_text(
                raw.pointer(path)
                    .filter(|v| !v.is_null())
                    .map(|v| {
                        v.as_str()
                            .map(str::to_owned)
                            .unwrap_or_else(|| v.to_string())
                    })
                    .unwrap_or_default(),
            );
            self.dirty.remove(field);
        }
        self.dirty.insert("pads");
        self.preview = None;
        Ok(())
    }
}
fn choices(values: &[(&str, &str)]) -> Vec<(String, String)> {
    values
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect()
}
fn named(browser: &LibraryBrowser, kind: &str) -> Vec<(String, String)> {
    browser
        .choices(kind)
        .into_iter()
        .map(|i| {
            let e = &browser.entries[i];
            (e.id.to_string(), format!("{} · {}", e.name, e.source_path))
        })
        .collect()
}

#[cfg(test)]
#[path = "library_authoring/caret_tests.rs"]
mod caret_tests;
