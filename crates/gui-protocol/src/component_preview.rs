//! Disposable preview camera values; all navigation math belongs to shared viewport.
use super::{ComponentConfiguration, ConfigurationControl};
use uuid::Uuid;

// Existing panel budget, shared with navigation so a narrow host retains the
// attainable detail of a full-height square inspection surface.
pub const PREVIEW_PANEL_MAX_HEIGHT: f32 = 320.;
pub const PREVIEW_PANEL_CHROME_HEIGHT: f32 = 54.;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PreviewCamera {
    pub center: Option<(f64, f64)>,
    pub zoom: Option<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewAction {
    ZoomIn,
    ZoomOut,
    Fit,
    Left,
    Right,
    Up,
    Down,
}

impl ComponentConfiguration {
    pub fn preview_controls(&self) -> Vec<ConfigurationControl> {
        let mut controls = Vec::new();
        for physical in [false, true] {
            if physical && self.footprint_preview.is_none() {
                continue;
            }
            for action in [
                PreviewAction::ZoomOut,
                PreviewAction::ZoomIn,
                PreviewAction::Fit,
                PreviewAction::Left,
                PreviewAction::Right,
                PreviewAction::Up,
                PreviewAction::Down,
            ] {
                controls.push(ConfigurationControl::Preview(physical, action));
            }
        }
        controls
    }

    /// Keep electrical names visible while numbers disambiguate hidden/repeated names.
    pub fn pin_label(&self, pin: Uuid) -> String {
        let unit = self.unit().ok();
        let logical = unit.as_ref().and_then(|unit| unit.pins.get(&pin));
        let number = self
            .bound_pin_numbers
            .get(&pin)
            .cloned()
            .or_else(|| {
                logical
                    .and_then(|p| p.number.as_deref())
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| {
                self.symbol_preview.symbol["pin_anchors"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|a| a["pin"].as_str().and_then(|s| s.parse::<Uuid>().ok()) == Some(pin))
                    .filter_map(|a| a["number"].as_str())
                    .filter(|s| !s.is_empty())
                    .collect::<std::collections::BTreeSet<_>>()
                    .into_iter()
                    .collect::<Vec<_>>()
                    .join(" / ")
            });
        let name = logical
            .map(|p| p.name.clone())
            .filter(|n| !n.is_empty() && n != "~");
        match (number.is_empty(), name) {
            (false, Some(name)) if name != number => format!("{number} · {name}"),
            (false, _) => number,
            (true, Some(name)) => name,
            (true, None) => pin.to_string(),
        }
    }
}
