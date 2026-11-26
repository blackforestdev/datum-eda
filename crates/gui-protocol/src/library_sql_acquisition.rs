//! Disposable SQL source pages and exact-closure previews; no project mutation.
use super::{
    FootprintAcquisitionPreview, LibraryAcquisition, LibraryAcquisitionPreview,
    NativePartAcquisitionPreview,
    catalog::{LibrarySourceSymbol, SourceAvailability, SourceCatalog},
};
use eda_engine::api::native_write::library_acquisition::AssetRevisionRef;
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::PathBuf};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq)]
pub struct SqlRow {
    pub reference: Option<AssetRevisionRef>,
    pub kind: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SqlAcquisition {
    pub path: PathBuf,
    pub store_id: Option<Uuid>,
    pub generation: Option<u64>,
    pub rows: BTreeMap<String, SqlRow>,
    pub query: String,
    pub include_unavailable: bool,
    pub total_matches: Option<usize>,
    pub offset: usize,
    pub next_offset: Option<usize>,
    pub kinds: Vec<String>,
    pub preview_reference: Option<AssetRevisionRef>,
    pub preview_digest: Option<String>,
    pub configuration: Option<
        Box<crate::library_browser::component_resolution::configuration::ComponentConfiguration>,
    >,
}

impl SqlAcquisition {
    pub fn selected_reference(
        &self,
        acquisition: &LibraryAcquisition,
    ) -> Result<&AssetRevisionRef, String> {
        if acquisition.selected_source.as_ref() != Some(&self.path) {
            return Err("Selected source is not this SQL library".into());
        }
        acquisition
            .selected
            .as_ref()
            .and_then(|key| self.rows.get(key))
            .and_then(|row| row.reference.as_ref())
            .ok_or_else(|| "Exact SQL selection unavailable".into())
    }
    pub fn new(path: PathBuf, kinds: Vec<String>) -> Self {
        Self {
            path,
            store_id: None,
            generation: None,
            rows: BTreeMap::new(),
            query: String::new(),
            include_unavailable: true,
            total_matches: None,
            offset: 0,
            next_offset: None,
            kinds,
            preview_reference: None,
            preview_digest: None,
            configuration: None,
        }
    }

    pub fn row(&self, source: &LibrarySourceSymbol) -> Option<&SqlRow> {
        (source.path == self.path)
            .then(|| self.rows.get(&source.name))
            .flatten()
    }

    pub fn describe(&mut self, value: &Value) -> Result<(), String> {
        let id = value["store_id"]
            .as_str()
            .and_then(|id| id.parse().ok())
            .ok_or("SQL library store identity unavailable")?;
        let generation = value["generation"]
            .as_u64()
            .ok_or("SQL library generation unavailable")?;
        if self.store_id.is_some_and(|expected| expected != id)
            || self
                .generation
                .is_some_and(|expected| expected != generation)
        {
            return Err("SQL library changed; refresh its source before selecting".into());
        }
        self.store_id = Some(id);
        self.generation = Some(generation);
        Ok(())
    }

    pub fn page(&mut self, replies: &[Value]) -> Result<SourceCatalog, String> {
        let mut catalog = SourceCatalog::default();
        if self.offset == 0 {
            self.rows.clear();
            self.preview_reference = None;
            self.preview_digest = None;
        }
        self.next_offset = None;
        self.total_matches = Some(0);
        for reply in replies {
            self.total_matches = match (self.total_matches, reply["total_matches"].as_u64()) {
                (Some(total), Some(count)) => Some(
                    total
                        .checked_add(
                            usize::try_from(count)
                                .map_err(|_| "SQL match count exceeds this host")?,
                        )
                        .ok_or("SQL match count overflow")?,
                ),
                _ => None,
            };
            self.describe(reply)?;
            if reply["complete"] != json!(true) {
                return Err("Incomplete SQL search page".into());
            }
            if let Some(offset) = reply["next_offset"].as_u64() {
                let offset = usize::try_from(offset).map_err(|_| "Invalid SQL page offset")?;
                self.next_offset = Some(self.next_offset.map_or(offset, |old| old.max(offset)));
            }
            for entry in reply["results"]
                .as_array()
                .ok_or("SQL library results unavailable")?
            {
                let kind = entry["kind"]
                    .as_str()
                    .ok_or("SQL library kind unavailable")?;
                if !self.kinds.iter().any(|expected| expected == kind) {
                    return Err("SQL search returned a different asset kind".into());
                }
                let supported = match entry["status"].as_str() {
                    Some("supported") => true,
                    Some("unavailable" | "refused") => false,
                    _ => return Err("SQL library availability unavailable".into()),
                };
                let reference: Option<AssetRevisionRef> = if supported {
                    Some(
                        serde_json::from_value(entry["asset"].clone())
                            .map_err(|e| e.to_string())?,
                    )
                } else {
                    None
                };
                let key = if let Some(reference) = &reference {
                    reference.asset_id.to_string()
                } else {
                    format!(
                        "unavailable:{}",
                        entry["source_key"]
                            .as_str()
                            .ok_or("Refused source identity unavailable")?
                    )
                };
                let name = entry["name"]
                    .as_str()
                    .ok_or("SQL library name unavailable")?
                    .to_owned();
                if self
                    .rows
                    .insert(
                        key.clone(),
                        SqlRow {
                            reference,
                            kind: kind.into(),
                            name: name.clone(),
                        },
                    )
                    .is_some()
                {
                    return Err("Ambiguous SQL source identity".into());
                }
                catalog.symbols.push(LibrarySourceSymbol {
                    path: self.path.clone(),
                    name: key,
                    label: name,
                    description: entry["description"].as_str().unwrap_or("").into(),
                    availability: if supported {
                        SourceAvailability::Supported
                    } else {
                        SourceAvailability::Unavailable
                    },
                });
            }
        }
        catalog
            .notices
            .push("SQLite library · exact revisions; project adoption is deliberate".into());
        Ok(catalog)
    }

    pub fn request(
        &self,
        acquisition: &LibraryAcquisition,
    ) -> Result<eda_engine::api::native_write::library_acquisition::LibraryAcquisitionRequest, String>
    {
        let row = acquisition
            .selected
            .as_ref()
            .and_then(|key| self.rows.get(key))
            .ok_or("Choose a current SQL library result")?;
        let root = row
            .reference
            .as_ref()
            .ok_or("This SQL definition is unavailable")?;
        let preview = acquisition
            .preview
            .as_ref()
            .ok_or("Preview the exact SQL definition")?;
        if acquisition.loading
            || preview.source_path != self.path
            || preview.source_digest.is_empty()
            || self.preview_reference.as_ref() != Some(root)
            || self.preview_digest.as_deref() != Some(preview.source_digest.as_str())
        {
            return Err("Wait for the current SQL preview".into());
        }
        acquisition.validate_preview_kind(preview)?;
        Ok(eda_engine::api::native_write::library_acquisition::LibraryAcquisitionRequest {
            source_format: "datum_sql".into(), source_path: self.path.clone(),
            symbol_name: serde_json::to_string(&json!({"store_id":self.store_id.ok_or("SQL store unavailable")?,
                "expected_generation":self.generation.ok_or("SQL generation unavailable")?,"root":root})).map_err(|e| e.to_string())?,
            expected_source_hash: preview.source_digest.clone(),
        })
    }

    pub fn preview(
        &self,
        source: &LibrarySourceSymbol,
        reply: &Value,
    ) -> Result<LibraryAcquisitionPreview, String> {
        let row = self.row(source).ok_or("SQL selection changed")?;
        let root = row
            .reference
            .as_ref()
            .ok_or("SQL definition is unavailable")?;
        let mut checked = self.clone();
        checked.describe(reply)?;
        let roots: Vec<AssetRevisionRef> =
            serde_json::from_value(reply["roots"].clone()).map_err(|e| e.to_string())?;
        if !roots.contains(root) {
            return Err("SQL closure does not include its selected revision".into());
        }
        let mut objects = BTreeMap::new();
        let mut selected_found = false;
        for asset in reply["assets"]
            .as_array()
            .ok_or("SQL closure unavailable")?
        {
            let reference: AssetRevisionRef =
                serde_json::from_value(asset["asset"].clone()).map_err(|e| e.to_string())?;
            selected_found |= &reference == root;
            let kind = asset["kind"]
                .as_str()
                .ok_or("SQL asset kind unavailable")?
                .to_owned();
            let raw = eda_engine::library_editor_payload(
                asset["payload_json"]
                    .as_str()
                    .ok_or("SQL payload unavailable")?,
            )
            .map_err(|e| e.to_string())?;
            if raw["uuid"].as_str().and_then(|s| s.parse::<Uuid>().ok()) != Some(reference.asset_id)
                || objects.insert((kind, reference.asset_id), raw).is_some()
            {
                return Err("SQL closure contains ambiguous native identity".into());
            }
        }
        if !selected_found {
            return Err("Selected SQL revision is absent".into());
        }
        let get = |kind: &str, id: Uuid| {
            objects
                .get(&(kind.to_owned(), id))
                .cloned()
                .ok_or_else(|| format!("SQL {kind} dependency unavailable"))
        };
        let root_raw = get(&row.kind, root.asset_id)?;
        let id = |raw: &Value, key: &str| {
            raw[key]
                .as_str()
                .and_then(|s| s.parse::<Uuid>().ok())
                .ok_or_else(|| format!("SQL native {key} relationship unavailable"))
        };
        let stacks = || {
            objects
                .iter()
                .filter(|((kind, _), _)| kind == "padstack")
                .map(|(_, raw)| raw.clone())
                .collect::<Vec<_>>()
        };
        let mut preview = LibraryAcquisitionPreview {
            name: row.name.clone(),
            source_path: self.path.clone(),
            source_digest: reply["closure_digest"]
                .as_str()
                .ok_or("SQL closure digest unavailable")?
                .into(),
            unit: Value::Null,
            symbol: Value::Null,
            native_part: None,
            footprint: None,
            notices: vec![
                "Exact SQLite source preview; Cancel leaves the Project unchanged".into(),
            ],
        };
        match row.kind.as_str() {
            "symbol" => {
                preview.unit = get("unit", id(&root_raw, "unit")?)?;
                preview.symbol = root_raw;
            }
            "footprint" => {
                preview.footprint = Some(FootprintAcquisitionPreview {
                    package: get("package", id(&root_raw, "package")?)?,
                    footprint: root_raw,
                    padstacks: stacks(),
                });
            }
            "part" => {
                let entity = get("entity", id(&root_raw, "entity")?)?;
                let package = get("package", id(&root_raw, "package")?)?;
                let footprint = get("footprint", id(&root_raw, "default_footprint")?)?;
                let pin_pad_map = get("pin_pad_map", id(&root_raw, "default_pin_pad_map")?)?;
                let gates = entity["gates"]
                    .as_object()
                    .ok_or("SQL Part gates unavailable")?;
                let gate_symbols = gates
                    .values()
                    .map(|gate| {
                        Ok((
                            gate["name"].as_str().unwrap_or("Gate").into(),
                            get("unit", id(gate, "unit")?)?,
                            get("symbol", id(gate, "symbol")?)?,
                        ))
                    })
                    .collect::<Result<Vec<_>, String>>()?;
                let (_, unit, symbol) = gate_symbols.first().ok_or("SQL Part has no gates")?;
                preview.unit = unit.clone();
                preview.symbol = symbol.clone();
                preview.native_part = Some(NativePartAcquisitionPreview {
                    part: root_raw,
                    entity: entity.clone(),
                    package,
                    footprint,
                    pin_pad_map,
                    gate_count: gates.len(),
                    object_count: objects.len(),
                    padstacks: stacks(),
                    gate_symbols,
                });
            }
            _ => return Err("This SQL asset is not a placeable component source".into()),
        }
        Ok(preview)
    }
}

impl LibraryAcquisition {
    /// The saved Project remains the authority after deliberate adoption.
    pub fn sql_needs_adoption(&self, library: &crate::library_browser::LibraryBrowser) -> bool {
        let Some(sql) = &self.sql else {
            return false;
        };
        let Ok(reference) = sql.selected_reference(self) else {
            return false;
        };
        let Some(preview) = &self.preview else {
            return false;
        };
        let exact = serde_json::to_value(reference).ok();
        let active = library
            .revision_inspection
            .as_ref()
            .and_then(|inspection| inspection["library"]["available_assets"].as_array())
            .is_some_and(|rows| {
                rows.iter()
                    .any(|row| row["active"] == true && exact.as_ref() == Some(&row["revision"]))
            });
        if !active {
            return true;
        }
        if let Some(part) = &preview.native_part {
            return !part.in_project(library);
        }
        let matches = |kind: &str, raw: &Value| {
            let Some(id) = raw["uuid"].as_str().and_then(|id| id.parse::<Uuid>().ok()) else {
                return false;
            };
            let entries = library
                .database
                .as_ref()
                .map(|database| &database.project_entries)
                .unwrap_or(&library.entries)
                .iter()
                .filter(|entry| entry.id == id && entry.kind == kind)
                .collect::<Vec<_>>();
            entries.len() == 1 && entries[0].warning.is_none() && entries[0].raw == *raw
        };
        if let Some(footprint) = &preview.footprint {
            return !matches("footprints", &footprint.footprint)
                || !matches("packages", &footprint.package)
                || footprint
                    .padstacks
                    .iter()
                    .any(|stack| !matches("padstacks", stack));
        }
        !matches("symbols", &preview.symbol) || !matches("units", &preview.unit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn continued_names_keep_the_selected_closure_and_reject_a_changed_generation() {
        let (mut sql, catalog, closure) = symbol_source();
        let original = sql
            .row(&catalog.symbols[0])
            .unwrap()
            .reference
            .clone()
            .unwrap();
        sql.preview_reference = Some(original.clone());
        sql.preview_digest = closure["closure_digest"].as_str().map(str::to_owned);
        let digest = sql.preview_digest.clone();
        let second = AssetRevisionRef {
            asset_id: Uuid::new_v4(),
            ..original.clone()
        };
        let page = json!({"store_id":sql.store_id,"generation":4,"complete":true,
            "next_offset":64,"results":[{"asset":second,"kind":"symbol","name":"A_later",
                "description":"Resistor, US symbol","status":"supported"}]});
        sql.offset = 32;
        let appended = sql.page(&[page.clone()]).unwrap();
        assert_eq!(appended.symbols.len(), 1);
        assert_eq!(sql.rows.len(), 2);
        assert_eq!(sql.preview_reference, Some(original));
        assert_eq!(sql.preview_digest, digest);
        assert_eq!(sql.next_offset, Some(64));
        let mut acquisition = LibraryAcquisition::begin("revision".into(), None);
        acquisition.component_picker = true;
        acquisition.sources = catalog.symbols;
        acquisition.sources.extend(appended.symbols);
        acquisition.names = acquisition
            .sources
            .iter()
            .map(|s| s.label.clone())
            .collect();
        acquisition.sql = Some(sql.clone());
        assert_eq!(acquisition.results(), vec![0, 1]);
        let mut stale = page.clone();
        stale["generation"] = json!(5);
        assert!(sql.page(&[stale]).is_err());
        assert_eq!(sql.rows.len(), 2);
        sql.offset = 0;
        sql.page(&[page]).unwrap();
        assert_eq!(sql.rows.len(), 1);
        assert!(sql.preview_reference.is_none());
    }

    #[test]
    fn sql_mixed_page_keeps_supported_symbols_and_unavailable_source_evidence() {
        let (mut sql, catalog, _) = symbol_source();
        let reference = sql.row(&catalog.symbols[0]).unwrap().reference.clone();
        let page = json!({"store_id":sql.store_id,"generation":sql.generation,
            "complete":true,"next_offset":null,"results":[
                {"asset":null,"kind":"symbol","name":"Unsupported source",
                 "description":" ","status":"unavailable","source_key":"source#unsupported",
                 "reason":"unsupported engineering construct"},
                {"asset":reference,"kind":"symbol","name":"R",
                 "description":"Resistor","status":"supported"}]});
        let catalog = sql.page(&[page]).unwrap();
        assert_eq!(catalog.symbols.len(), 2);
        assert!(catalog.symbols[0].is_unavailable());
        assert!(sql.row(&catalog.symbols[0]).unwrap().reference.is_none());
        assert!(!catalog.symbols[1].is_unavailable());
        assert_eq!(sql.row(&catalog.symbols[1]).unwrap().reference, reference);
    }

    #[test]
    fn full_match_count_is_distinct_from_loaded_rows_and_stale_query_count() {
        let (mut sql, catalog, _) = symbol_source();
        let reference = sql
            .row(&catalog.symbols[0])
            .unwrap()
            .reference
            .clone()
            .unwrap();
        sql.query = "resistor".into();
        sql.include_unavailable = false;
        let catalog = sql.page(&[json!({"store_id":sql.store_id,"generation":4,
            "complete":true,"next_offset":32,"total_matches":97,"results":[
                {"asset":reference,"kind":"symbol","name":"R","description":"Resistor","status":"supported"}
            ]})]).unwrap();
        let mut acquisition = LibraryAcquisition::begin("rev".into(), None);
        acquisition.search = "resistor".into();
        acquisition.names = catalog.symbols.iter().map(|s| s.label.clone()).collect();
        acquisition.sources = catalog.symbols;
        acquisition.sql = Some(sql);
        assert_eq!(acquisition.results().len(), 1);
        assert_eq!(acquisition.total_results(), Some(97));
        acquisition.search = "res".into();
        assert_eq!(
            acquisition.total_results(),
            None,
            "typing cannot reuse a different query total"
        );
        acquisition.search = "resistor".into();
        acquisition.include_unavailable = true;
        assert_eq!(
            acquisition.total_results(),
            None,
            "availability changes need a fresh counted query"
        );
    }

    fn symbol_source() -> (SqlAcquisition, SourceCatalog, Value) {
        let converted = eda_engine::import::library_bundle::preview(
            std::path::Path::new("kicad/Device.kicad_sym"),
            "R",
        )
        .unwrap();
        let store_id = Uuid::new_v4();
        let root = AssetRevisionRef {
            asset_id: converted.symbol.uuid,
            revision_id: serde_json::from_value(json!(format!("sha256:{}", "ab".repeat(32))))
                .unwrap(),
        };
        let unit = AssetRevisionRef {
            asset_id: converted.unit.uuid,
            revision_id: serde_json::from_value(json!(format!("sha256:{}", "cd".repeat(32))))
                .unwrap(),
        };
        let mut sql = SqlAcquisition::new("library.sqlite".into(), vec!["symbol".into()]);
        let catalog = sql
            .page(&[json!({"store_id":store_id,"generation":4,"complete":true,
            "next_offset":null,"results":[{"asset":root,"kind":"symbol","name":"R",
                "description":"Resistor","status":"supported"}]})])
            .unwrap();
        let closure = json!({"store_id":store_id,"generation":4,"roots":[root],
            "closure_digest":format!("sha256:{}", "ef".repeat(32)),"assets":[
                {"asset":root,"kind":"symbol","payload_json":serde_json::to_string(&converted.symbol).unwrap()},
                {"asset":unit,"kind":"unit","payload_json":serde_json::to_string(&converted.unit).unwrap()}]});
        (sql, catalog, closure)
    }

    #[test]
    fn sql_symbols_remain_schematic_only_and_stale_closures_refuse() {
        let (sql, catalog, mut closure) = symbol_source();
        let source = &catalog.symbols[0];
        let preview = sql.preview(source, &closure).unwrap();
        assert_eq!(preview.symbol["name"], "R");
        assert!(preview.native_part.is_none() && preview.footprint.is_none());
        closure["generation"] = json!(5);
        assert!(
            sql.preview(source, &closure)
                .unwrap_err()
                .contains("changed")
        );
        closure["generation"] = json!(4);
        closure["assets"].as_array_mut().unwrap().pop();
        assert!(sql.preview(source, &closure).is_err());
    }

    #[test]
    fn refused_entries_cannot_be_resolved_or_acquired() {
        let (mut sql, _, _) = symbol_source();
        let catalog = sql
            .page(&[json!({"store_id":sql.store_id,"generation":4,
            "complete":true,"next_offset":null,"results":[{"asset":null,"kind":"symbol",
                "name":"Unsupported","description":"Unsupported source feature",
                "status":"refused","source_key":"source/unsupported"}]})])
            .unwrap();
        assert!(catalog.symbols[0].is_unavailable());
        assert!(sql.row(&catalog.symbols[0]).unwrap().reference.is_none());
        assert!(sql.preview(&catalog.symbols[0], &Value::Null).is_err());
    }

    #[test]
    fn acquisition_requires_the_previewed_exact_root_and_keeps_server_property_matches() {
        let (mut sql, catalog, closure) = symbol_source();
        let preview = sql.preview(&catalog.symbols[0], &closure).unwrap();
        let mut acquisition = LibraryAcquisition::begin("revision".into(), None);
        acquisition.source = super::super::AcquisitionSource::BundledSymbols;
        acquisition.selected = Some(catalog.symbols[0].name.clone());
        acquisition.selected_source = Some(sql.path.clone());
        acquisition.preview = Some(preview.clone());
        sql.query = "property-only-match".into();
        acquisition.search = sql.query.clone();
        acquisition.names = vec![catalog.symbols[0].label.clone()];
        acquisition.sources = catalog.symbols;
        acquisition.sql = Some(sql.clone());
        assert!(acquisition.request().is_err());
        sql.preview_reference = Some(sql.selected_reference(&acquisition).unwrap().clone());
        sql.preview_digest = Some(preview.source_digest);
        acquisition.sql = Some(sql);
        assert_eq!(acquisition.request().unwrap().source_format, "datum_sql");
        assert_eq!(acquisition.results(), vec![0]);
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../test-harness/testdata/library/native_authored_baseline_v1");
        let model = eda_engine::substrate::ProjectResolver::new(&root)
            .resolve()
            .unwrap();
        let browser = crate::library_browser::LibraryBrowser::capture(std::sync::Arc::new(model));
        let mut configuration = crate::library_browser::component_resolution::configuration::ComponentConfiguration::begin(
            acquisition.preview.clone().unwrap(), None, String::new(), "10k".into()
        ).unwrap();
        configuration.picker = Some(acquisition.clone());
        // A qualified external preview is configurable, never an adopted Project source.
        assert!(acquisition.sql_needs_adoption(&browser));
        configuration.verify_sources(&browser).unwrap();
        configuration.symbol_preview.symbol["name"] = json!("different source");
        assert!(configuration.verify_sources(&browser).is_err());
        acquisition.selected = Some(Uuid::new_v4().to_string());
        assert!(acquisition.request().is_err());
    }
}
