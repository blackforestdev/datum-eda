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
        let numbers: std::collections::BTreeSet<_> = self
            .symbol()
            .ok()
            .into_iter()
            .flat_map(|s| s.pin_anchors)
            .filter(|a| a.pin == pin)
            .filter_map(|a| a.number)
            .filter(|n| !n.is_empty())
            .collect();
        let number = numbers.into_iter().collect::<Vec<_>>().join(" / ");
        let name = self
            .unit()
            .ok()
            .and_then(|u| u.pins.get(&pin).map(|p| p.name.clone()))
            .filter(|n| !n.is_empty() && n != "~");
        match (number.is_empty(), name) {
            (false, Some(name)) if name != number => format!("{number} · {name}"),
            (false, _) => number,
            (true, Some(name)) => name,
            (true, None) => pin.to_string(),
        }
    }
}
