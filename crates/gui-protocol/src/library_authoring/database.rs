//! Refresh source choices without discarding authored fields, graphics or mappings.
use super::*;

impl LibraryDraft {
    pub fn database_dependency_ids(&self) -> BTreeSet<Uuid> {
        let mut ids = BTreeSet::new();
        for (index, field) in self.fields.iter().enumerate() {
            if self.dependency_kind(index).is_some()
                && let Ok(id) = field.text.parse()
            {
                ids.insert(id);
            }
        }
        for record in self
            .pads
            .values()
            .chain(self.entity.gates.values())
            .chain(self.entity.saved_gates.values())
        {
            for key in ["padstack", "unit", "symbol"] {
                if let Some(id) = record
                    .get(key)
                    .and_then(Value::as_str)
                    .and_then(|s| s.parse().ok())
                {
                    ids.insert(id);
                }
            }
        }
        ids
    }

    pub fn dependency_kind(&self, index: usize) -> Option<&'static str> {
        match self.fields.get(index)?.key {
            "unit" | "gate_unit" => Some("units"),
            "gate_symbol" => Some("symbols"),
            "package" | "part_package" => Some("packages"),
            "padstack" => Some("padstacks"),
            "part_entity" => Some("entities"),
            "part_footprint" | "map_footprint" => Some("footprints"),
            "part_map" => Some("pin_pad_maps"),
            "map_part" => Some("parts"),
            _ => None,
        }
    }

    pub fn refresh_database_choices(&mut self, browser: &LibraryBrowser) -> Result<(), String> {
        let entry = if self.create {
            None
        } else {
            Some(
                browser
                    .entries
                    .iter()
                    .find(|entry| entry.id == self.id)
                    .ok_or("The exact edited definition is unavailable")?,
            )
        };
        let template = Self::begin(browser, entry, &self.kind, self.revision.clone(), self.tip)?;
        for field in &mut self.fields {
            if field.selector
                && let Some(source) = template.fields.iter().find(|f| f.key == field.key)
            {
                field.choices = source.choices.clone();
            }
        }
        self.electrical.unit_pins = template.electrical.unit_pins;
        self.entity.replace_database_sources(template.entity);
        self.part = template.part;
        self.pin_pad_map
            .replace_database_sources(template.pin_pad_map);
        match self.kind.as_str() {
            "symbols" => self.refresh_unit_pin_choices(),
            "entities" => self.refresh_entity_symbols(),
            "parts" => {
                self.refresh_part_footprints();
                self.refresh_part_maps();
            }
            "pin_pad_maps" => self.refresh_map_sources(),
            _ => {}
        }
        self.preview = None;
        Ok(())
    }
}
