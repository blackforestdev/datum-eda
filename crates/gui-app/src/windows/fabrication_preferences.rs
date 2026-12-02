//! Draft physical settings for a project's PCB. All calculations use canonical nanometers.
use super::*;
use datum_gui_protocol::{
    GlobalPreferenceControlUi as Control, single_line_editor::SingleLineEditor,
};
use eda_engine::api::native_write::process::FabricationSettings;
use eda_engine::ir::units::{LengthUnit, parse_fixed_length};

pub(super) const SECTION: &str = "fabrication";
pub(super) const MASK: &str = "fabrication.mask";
pub(super) const WEB: &str = "fabrication.minimum_web";
pub(super) const PASTE: &str = "fabrication.paste";
pub(super) const RATIO: &str = "fabrication.ratio";
pub(super) const FOIL: &str = "fabrication.stencil";
pub(super) const PROFILE: &str = "fabrication.profile";
pub(super) const CANCEL: &str = "fabrication.cancel";
pub(super) const APPLY: &str = "fabrication.apply";
const STANDARD_UM: [i64; 5] = [100, 120, 150, 180, 200];
const SPECIAL_UM: [i64; 9] = [30, 40, 50, 60, 80, 250, 300, 400, 500];

pub(super) struct Draft {
    pub saved: FabricationSettings,
    pub legacy_foil: bool,
    pub highlighted: Option<usize>,
    pub mask: String,
    pub paste: String,
    pub web: String,
    pub ratio: String,
    pub foil: i64,
    pub filter: String,
    pub editor: SingleLineEditor,
    pub editing: Option<String>,
}

fn decimal(value: i128, places: u32) -> String {
    let scale = 10_i128.pow(places);
    let n = value.abs();
    let fraction = format!("{:0width$}", n % scale, width = places as usize);
    let fraction = fraction.trim_end_matches('0');
    let sign = if value < 0 { "-" } else { "" };
    if fraction.is_empty() {
        format!("{sign}{}", n / scale)
    } else {
        format!("{sign}{}.{fraction}", n / scale)
    }
}

fn metric(nm: i64) -> String {
    format!("{} mm", decimal(nm.into(), 6))
}

fn length(text: &str) -> Result<i64> {
    let lower = text.trim().to_ascii_lowercase();
    let normalized = if let Some(number) = lower
        .strip_suffix('"')
        .or_else(|| lower.strip_suffix("inches"))
        .or_else(|| lower.strip_suffix("inch"))
    {
        format!("{} in", number.trim())
    } else if let Some(number) = lower.strip_suffix("mils") {
        format!("{} mil", number.trim())
    } else {
        lower
    };
    let nm = parse_fixed_length(&normalized, LengthUnit::Millimeter)
        .map_err(|_| anyhow::anyhow!("Enter an exact length in mm, mil or in."))?;
    Ok(nm.get())
}

fn percent(text: &str) -> Result<i32> {
    // One percent is 10,000 ppm. Accept decimals exactly, down to one ppm.
    let text = text.trim().trim_end_matches('%').trim();
    let negative = text.starts_with('-');
    let digits = text.trim_start_matches(['-', '+']);
    anyhow::ensure!(text.len() - digits.len() <= 1, "Enter a signed percentage.");
    let (whole, frac) = digits.split_once('.').unwrap_or((digits, ""));
    anyhow::ensure!(!whole.is_empty() || !frac.is_empty(), "Enter a percentage.");
    anyhow::ensure!(
        whole
            .bytes()
            .chain(frac.bytes())
            .all(|c| c.is_ascii_digit()),
        "Enter a decimal percentage."
    );
    let frac = frac.trim_end_matches('0');
    anyhow::ensure!(
        frac.len() <= 4,
        "Enter a percentage representable to one ppm."
    );
    let value: i64 = format!("{}{frac:0<4}", whole).parse()?;
    Ok(i32::try_from(if negative { -value } else { value })?)
}

fn thickness_label(nm: i64) -> String {
    format!(
        "{} · {:.3} mil · {:.6} in",
        metric(nm),
        nm as f64 / 25400.,
        nm as f64 / 25400000.
    )
}

pub(super) fn presets(filter: &str) -> Vec<(String, String)> {
    let needle = filter
        .to_ascii_lowercase()
        .split_whitespace()
        .collect::<String>();
    let needle = needle
        .replace("inches", "in")
        .replace("inch", "in")
        .replace("mils", "mil");
    let mut choices = Vec::new();
    let custom = length(filter).ok().filter(|n| *n > 0);
    let mut exact_preset = false;
    for (group, values) in [
        ("Standard", STANDARD_UM.as_slice()),
        ("Special", SPECIAL_UM.as_slice()),
    ] {
        for &um in values {
            let nm = um * 1000;
            let label = format!("{group} · {}", thickness_label(nm));
            let compact = label.to_lowercase().replace(' ', "");
            let exact = custom == Some(nm);
            exact_preset |= exact;
            if exact || compact.contains(&needle) {
                choices.push((nm.to_string(), label));
            }
        }
    }
    if !exact_preset && let Some(nm) = custom {
        choices.push((nm.to_string(), format!("Custom · {}", thickness_label(nm))));
    }
    choices
}

impl Draft {
    pub fn new(saved: FabricationSettings) -> Self {
        Self {
            mask: metric(saved.mask_nm),
            web: metric(saved.minimum_web_nm),
            paste: format!("{} mm", decimal(-i128::from(saved.paste_nm), 6)),
            ratio: decimal(i128::from(saved.ratio_ppm), 4),
            foil: saved.thickness_nm,
            saved,
            legacy_foil: false,
            highlighted: None,
            filter: String::new(),
            editor: Default::default(),
            editing: None,
        }
    }
    pub fn parsed(&self) -> Result<FabricationSettings> {
        let settings = FabricationSettings {
            mask_nm: length(&self.mask)?,
            minimum_web_nm: length(&self.web)?,
            paste_nm: length(&self.paste)?
                .checked_neg()
                .context("Paste margin is out of range.")?,
            ratio_ppm: percent(&self.ratio)?,
            thickness_nm: self.foil,
        };
        settings.validate()?;
        Ok(settings)
    }
    pub fn field(&mut self, key: &str) -> Option<(&mut SingleLineEditor, &mut String)> {
        let text = match key {
            MASK => &mut self.mask,
            WEB => &mut self.web,
            PASTE => &mut self.paste,
            RATIO => &mut self.ratio,
            FOIL => &mut self.filter,
            _ => return None,
        };
        Some((&mut self.editor, text))
    }
    pub fn begin(&mut self, key: &str) {
        self.editing = Some(key.to_owned());
        if key == FOIL {
            self.filter.clear();
            self.highlighted = None;
        }
        if let Some((editor, text)) = self.field(key) {
            editor.select_all(text);
        }
    }
    pub fn rows(&self, scope: &str) -> Vec<GlobalPreferenceRowUi> {
        let saved_summary = format!(
            "Saved board · mask {} · paste {}{}",
            metric(self.saved.mask_nm),
            metric(self.saved.paste_nm),
            if self.legacy_foil {
                " · stencil 0.12 mm (factory assumption)".into()
            } else {
                format!(" · stencil {}", metric(self.saved.thickness_nm))
            }
        );
        let row =
            |key: &str, label: &str, description: &str, control: Control| GlobalPreferenceRowUi {
                key: key.into(),
                section_id: SECTION.into(),
                label: label.into(),
                description: description.into(),
                aliases: Vec::new(),
                scope: scope.into(),
                provenance: saved_summary.clone(),
                explanation_lines: vec![description.into()],
                control,
                changed: false,
                writable: true,
                unavailable_reason: None,
                reset_description: String::new(),
            };
        let entry = |value: &str| Control::Identity {
            value: Some(value.to_owned()),
            placeholder: String::new(),
        };
        let settings = self.parsed();
        let mut apply = row(
            APPLY,
            "Apply to project",
            "Save these fabrication settings as one undoable edit.",
            Control::Structured {
                value_summary: String::new(),
                action_label: "Apply to project".into(),
            },
        );
        apply.writable = settings
            .as_ref()
            .is_ok_and(|s| *s != self.saved || self.legacy_foil);
        if let Err(error) = settings {
            apply.unavailable_reason = Some(error.to_string());
            apply.provenance = error.to_string();
        }
        let choices = presets(&self.filter);
        let foil_value = if self.editing.as_deref() == Some(FOIL) {
            self.highlighted
                .and_then(|i| choices.get(i))
                .map(|(v, _)| v.clone())
                .unwrap_or_else(|| {
                    if self.filter.is_empty() {
                        "Filter sizes…".into()
                    } else {
                        self.filter.clone()
                    }
                })
        } else {
            metric(self.foil)
        };
        vec![
            row(
                PROFILE,
                "Process profile",
                "Load the general SMT defaults or restore the saved board values.",
                Control::SingleChoice {
                    value: "Select profile".into(),
                    choices: vec![
                        ("factory".into(), "Datum general SMT".into()),
                        ("saved".into(), "Saved board settings".into()),
                    ],
                },
            ),
            row(
                MASK,
                "Mask expansion per edge",
                "Positive values open the mask outward from copper.",
                entry(&self.mask),
            ),
            row(
                WEB,
                "Minimum mask web",
                "Minimum web between mask openings. Zero leaves this check unqualified.",
                entry(&self.web),
            ),
            row(
                PASTE,
                "Paste reduction per edge",
                "Positive values reduce the paste aperture inward from copper.",
                entry(&self.paste),
            ),
            row(
                RATIO,
                "Relative paste adjustment",
                "Additional signed adjustment to each copper dimension (%)",
                entry(&self.ratio),
            ),
            row(
                FOIL,
                "Stencil thickness",
                "JLCPCB: standard at no extra cost; special at extra cost. Type to filter.",
                Control::SingleChoice {
                    value: foil_value,
                    choices,
                },
            ),
            apply,
            row(
                CANCEL,
                "Cancel edits",
                "Restore the saved project settings.",
                Control::Structured {
                    value_summary: String::new(),
                    action_label: "Cancel edits".into(),
                },
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn foil_presets_and_exact_edits() {
        let all = presets("");
        assert_eq!(all.len(), 14);
        assert!(all[..5].iter().all(|(_, l)| l.starts_with("Standard")));
        assert_eq!(presets("4.724 mil")[0].0, "120000");
        assert_eq!(
            presets("0.005 in"),
            vec![(
                "127000".into(),
                format!("Custom · {}", thickness_label(127000))
            )]
        );
        assert_eq!(percent("-1.0025").unwrap(), -10025);
        assert!(percent("1.00001").is_err());
    }
}
