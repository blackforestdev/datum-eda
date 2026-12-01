//! Per-placement reference and value ink. The symbol owns electrical identity;
//! the projected text UUID identifies the individual field for presentation edits.
use super::*;
use eda_engine::schematic::PlacedSymbol;
use uuid::Uuid;

const FIELD_HEIGHT_NM: i64 = 1_270_000;

impl BoardTextPrimitive {
    pub fn schematic_symbol_text_field(&self) -> Option<(Uuid, &'static str)> {
        let (key, field) = match self.layer_id.as_str() {
            "L210" => ("refdes", "reference"),
            "L211" => ("value", "value"),
            _ => return None,
        };
        let owner = self.source_object_uuid.as_ref()?.parse().ok()?;
        (text_uuid(owner, key) == self.text_uuid.parse::<Uuid>().ok()?).then_some((owner, field))
    }
}

pub(super) struct BodyBounds {
    pub right: i64,
    pub top: i64,
    pub bottom: i64,
}

impl BodyBounds {
    pub(super) fn at(center: PointNm) -> Self {
        Self {
            right: center.x,
            top: center.y,
            bottom: center.y,
        }
    }

    pub(super) fn include_graphics(
        &mut self,
        graphics: &[BoardGraphicPrimitive],
        minimum_stroke: i64,
    ) {
        for graphic in graphics {
            let width = graphic.width_nm.unwrap_or(0).max(minimum_stroke);
            let radius = width / 2 + width % 2;
            for &point in &graphic.path {
                self.include(point, radius);
            }
        }
    }

    pub(super) fn include(&mut self, point: PointNm, radius: i64) {
        self.right = self.right.max(point.x.saturating_add(radius));
        self.top = self.top.min(point.y.saturating_sub(radius));
        self.bottom = self.bottom.max(point.y.saturating_add(radius));
    }
}

pub(super) fn push_fields(
    sink: &mut SchematicTextSink,
    points: &mut Vec<PointNm>,
    placed: &PlacedSymbol,
    mut bounds: BodyBounds,
) {
    let center = point_nm(placed.position);
    for pin in &placed.pins {
        bounds.include(point_nm(pin.position), PIN_TERMINAL_RADIUS_NM);
    }
    let vertical_pair = matches!(&placed.pins[..], [a, b]
        if a.position.x == b.position.x && a.position.y != b.position.y);
    let reference = if placed.reference.is_empty() {
        placed.lib_id.as_deref().unwrap_or("")
    } else {
        &placed.reference
    };
    for (key, content, appearance, layer, above) in [
        (
            "refdes",
            reference,
            &placed.field_presentation.reference,
            SCHEMATIC_REFDES_TEXT_LAYER_INT,
            true,
        ),
        (
            "value",
            placed.value.as_str(),
            &placed.field_presentation.value,
            SCHEMATIC_VALUE_TEXT_LAYER_INT,
            false,
        ),
    ] {
        let height = appearance.height_nm.unwrap_or(FIELD_HEIGHT_NM);
        let gap = height / 2;
        let (anchor, align) = if vertical_pair {
            (
                PointNm {
                    x: bounds.right.saturating_add(gap),
                    y: if above {
                        center.y.saturating_sub(gap / 2)
                    } else {
                        center.y.saturating_add(gap / 2)
                    },
                },
                TextHAlign::Left,
            )
        } else {
            (
                PointNm {
                    x: center.x,
                    y: if above {
                        bounds.top.saturating_sub(gap)
                    } else {
                        bounds.bottom.saturating_add(gap)
                    },
                },
                TextHAlign::Center,
            )
        };
        sink.push(
            points,
            placed.uuid,
            key,
            content,
            appearance.position.map(point_nm).unwrap_or(anchor),
            height,
            align,
            if above {
                TextVAlign::Bottom
            } else {
                TextVAlign::Top
            },
            layer,
        );
    }
}

/// Native document composition replaces all stand-in fields in one pass. Reusable
/// library previews never collect placed fields because they have no stand-in.
#[derive(Default)]
pub(super) struct ResolvedFields {
    replaced: std::collections::BTreeSet<String>,
    sink: SchematicTextSink,
    points: Vec<PointNm>,
}

impl ResolvedFields {
    pub(super) fn add(&mut self, placed: &PlacedSymbol, bounds: BodyBounds) {
        self.replaced
            .extend(["refdes", "value"].map(|key| text_uuid(placed.uuid, key).to_string()));
        push_fields(&mut self.sink, &mut self.points, placed, bounds);
    }

    pub(super) fn install(self, scene: &mut BoardReviewSceneV1) {
        if self.replaced.is_empty() {
            return;
        }
        scene
            .board_texts
            .retain(|t| !self.replaced.contains(&t.text_uuid));
        scene
            .board_text_geometries
            .retain(|g| !self.replaced.contains(&g.text_uuid));
        if !self.points.is_empty() {
            let bounds = schematic_bounds(&self.points);
            scene.bounds.min_x = scene.bounds.min_x.min(bounds.min_x);
            scene.bounds.min_y = scene.bounds.min_y.min(bounds.min_y);
            scene.bounds.max_x = scene.bounds.max_x.max(bounds.max_x);
            scene.bounds.max_y = scene.bounds.max_y.max(bounds.max_y);
        }
        self.sink.append_to(scene);
    }
}

#[cfg(test)]
#[path = "symbol_text_tests.rs"]
mod tests;
