//! Complete source-qualified footprint translation preview. This is consumer
//! scene state only; the native Project bytes remain unchanged until commit.
use crate::*;
use eda_engine::board::nominal_geometry::Rational;

pub mod native;

pub struct FootprintMovePreview {
    pub base: BoardReviewSceneV1,
    pub component: ComponentBounds,
    pub cursor_anchor: PointNm,
    airwire_ends: Vec<(usize, bool, bool)>,
}
impl FootprintMovePreview {
    pub fn begin(
        scene: &BoardReviewSceneV1,
        target: &str,
        cursor: PointNm,
        snap: AuthoringSnapState,
    ) -> Result<Self> {
        let component = scene
            .components
            .iter()
            .find(|c| c.object_id == target || c.component_uuid == target)
            .or_else(|| {
                scene
                    .pads
                    .iter()
                    .find(|p| p.object_id == target)
                    .and_then(|p| {
                        scene
                            .components
                            .iter()
                            .find(|c| c.component_uuid == p.component_uuid)
                    })
            })
            .context("Move requires an existing Footprint")?
            .clone();
        if component.locked {
            bail!("Cannot move a locked Footprint");
        }
        let moved_pads: std::collections::HashSet<uuid::Uuid> = scene
            .pads
            .iter()
            .filter(|pad| pad.component_uuid == component.component_uuid)
            .filter_map(|pad| pad.pad_uuid.parse().ok())
            .collect();
        // Older scene snapshots identify endpoints only by their footprint reference.
        let unique_reference = !component.reference.is_empty()
            && !scene.components.iter().any(|other| {
                other.component_uuid != component.component_uuid
                    && other.reference == component.reference
            });
        let airwire_ends = scene
            .unrouted_primitives
            .iter()
            .enumerate()
            .filter_map(|(index, wire)| {
                let (from, to) = match wire.endpoint_pad_uuids {
                    Some([from, to]) => (moved_pads.contains(&from), moved_pads.contains(&to)),
                    None => (
                        unique_reference && wire.from_component == component.reference,
                        unique_reference && wire.to_component == component.reference,
                    ),
                };
                (from || to).then_some((index, from, to))
            })
            .collect();
        Ok(Self {
            airwire_ends,
            base: scene.clone(),
            component,
            cursor_anchor: checked_snap_authoring_point(cursor, snap)?,
        })
    }
    pub fn destination(&self, cursor: PointNm, snap: AuthoringSnapState) -> Result<PointNm> {
        let destination = checked_snap_authoring_point(cursor, snap)?;
        let translate = |original: i64, current: i64, reference: i64| -> Result<i64> {
            original
                .checked_add(
                    current
                        .checked_sub(reference)
                        .context("Move exceeds integer coordinates")?,
                )
                .context("Move exceeds integer coordinates")
        };
        Ok(PointNm {
            x: translate(
                self.component.position.x,
                destination.x,
                self.cursor_anchor.x,
            )?,
            y: translate(
                self.component.position.y,
                destination.y,
                self.cursor_anchor.y,
            )?,
        })
    }
    pub fn scene_at(&self, destination: PointNm) -> Result<BoardReviewSceneV1> {
        let dx = destination
            .x
            .checked_sub(self.component.position.x)
            .context("Move exceeds integer coordinates")?;
        let dy = destination
            .y
            .checked_sub(self.component.position.y)
            .context("Move exceeds integer coordinates")?;
        let shift = |p: PointNm| -> Result<PointNm> {
            Ok(PointNm {
                x: p.x
                    .checked_add(dx)
                    .context("Move geometry exceeds integer coordinates")?,
                y: p.y
                    .checked_add(dy)
                    .context("Move geometry exceeds integer coordinates")?,
            })
        };
        let shift_exact = |point: &mut [Quadratic3; 2]| -> Result<()> {
            for (coordinate, delta) in point.iter_mut().zip([dx, dy]) {
                *coordinate = coordinate
                    .add(Quadratic3::rational(Rational::integer(delta.into())))
                    .map_err(|e| anyhow::anyhow!("{e:?}"))?;
            }
            Ok(())
        };
        let rect = |r: RectNm| -> Result<RectNm> {
            let a = shift(PointNm {
                x: r.min_x,
                y: r.min_y,
            })?;
            let b = shift(PointNm {
                x: r.max_x,
                y: r.max_y,
            })?;
            Ok(RectNm {
                min_x: a.x,
                min_y: a.y,
                max_x: b.x,
                max_y: b.y,
            })
        };
        let path = |p: &mut Vec<PointNm>| -> Result<()> {
            for q in p {
                *q = shift(*q)?;
            }
            Ok(())
        };
        let mut scene = self.base.clone();
        for component in scene
            .components
            .iter_mut()
            .filter(|c| c.component_uuid == self.component.component_uuid)
        {
            component.position = shift(component.position)?;
            component.bounds = rect(component.bounds)?;
        }
        for pad in scene
            .pads
            .iter_mut()
            .filter(|p| p.component_uuid == self.component.component_uuid)
        {
            match &mut pad.center {
                PadCenter::Integer(point) => *point = shift(*point)?,
                PadCenter::Exact { exact, .. } => shift_exact(exact)?,
            }
            if let Some(process) = &mut pad.native_process {
                shift_exact(&mut process.center_nm)?;
            }
            path(&mut pad.copper_polygon)?;
            pad.routing_anchor = pad.routing_anchor.map(shift).transpose()?;
            pad.bounds = rect(pad.bounds)?;
        }
        for graphic in scene
            .component_graphics
            .iter_mut()
            .filter(|g| g.component_uuid == self.component.component_uuid)
        {
            path(&mut graphic.path)?;
            for hole in &mut graphic.holes {
                path(hole)?;
            }
        }
        for text in scene
            .component_texts
            .iter_mut()
            .filter(|t| t.component_uuid == self.component.component_uuid)
        {
            text.position = shift(text.position)?;
            for polygon in &mut text.cached_polygons {
                path(polygon)?;
            }
        }
        for &(index, from, to) in &self.airwire_ends {
            let points = &mut scene.unrouted_primitives[index].path;
            if let [first, .., last] = points.as_mut_slice() {
                if from {
                    *first = shift(*first)?;
                }
                if to {
                    *last = shift(*last)?;
                }
            }
        }
        // Existing copper is the unchanged source preimage during preview.
        // Tracks and vias remain fixed; commit refresh recomputes derived state.
        Ok(scene)
    }
}

#[cfg(test)]
mod airwire_tests;
