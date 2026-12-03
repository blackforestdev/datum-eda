//! Complete source-qualified footprint placement preview. This is consumer
//! scene state only; the native Project bytes remain unchanged until commit.
use crate::*;
mod pose;
use pose::FootprintPose;

pub mod native;

pub struct FootprintMovePreview {
    pub base: BoardReviewSceneV1,
    pub component: ComponentBounds,
    pub cursor_anchor: PointNm,
    quarter_turns: u8,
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
            quarter_turns: 0,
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
    pub fn rotate_clockwise(&mut self) -> Result<()> {
        anyhow::ensure!(
            !self
                .base
                .pads
                .iter()
                .any(|pad| pad.component_uuid == self.component.component_uuid
                    && matches!(pad.center, PadCenter::Exact { .. })),
            "Footprint rotation would require an unsupported exact pad frame"
        );
        self.quarter_turns = (self.quarter_turns + 1) % 4;
        Ok(())
    }

    pub fn clockwise_quarter_turns(&self) -> u8 {
        self.quarter_turns
    }

    pub fn rotation_degrees(&self) -> i32 {
        let original = self.component.rotation_degrees as i32;
        (original.rem_euclid(360) + i32::from(self.quarter_turns) * 90) % 360
    }

    pub fn scene_at(&self, destination: PointNm) -> Result<BoardReviewSceneV1> {
        let pose = FootprintPose::new(self.component.position, destination, self.quarter_turns);
        let mut scene = self.base.clone();
        for component in scene
            .components
            .iter_mut()
            .filter(|c| c.component_uuid == self.component.component_uuid)
        {
            component.position = destination;
            if self.quarter_turns != 0 {
                component.rotation_degrees = self.rotation_degrees() as f32;
            }
            component.bounds = pose.bounds(component.bounds)?;
        }
        for pad in scene
            .pads
            .iter_mut()
            .filter(|p| p.component_uuid == self.component.component_uuid)
        {
            match &mut pad.center {
                PadCenter::Integer(point) => *point = pose.point(*point)?,
                PadCenter::Exact { exact, .. } => *exact = pose.exact(*exact)?,
            }
            if let Some(process) = &mut pad.native_process {
                process.center_nm = pose.exact(process.center_nm)?;
                if self.quarter_turns != 0 {
                    process.rotation = (process.rotation.rem_euclid(360) + pose.degrees()) % 360;
                }
            }
            pose.path(&mut pad.copper_polygon)?;
            pad.routing_anchor = pad.routing_anchor.map(|p| pose.point(p)).transpose()?;
            // For integer analytic pads the renderer reads the *local* dimensions
            // from bounds, then applies rotation_degrees. Polygon pads own a world AABB.
            pad.bounds =
                if pad.copper_polygon.is_empty() && matches!(pad.center, PadCenter::Integer(_)) {
                    pose.pad_dimension_bounds(pad.bounds)?
                } else {
                    pose.bounds(pad.bounds)?
                };
            if self.quarter_turns != 0 && pad.copper_polygon.is_empty() {
                pad.rotation_degrees =
                    (pad.rotation_degrees + pose.degrees() as f32).rem_euclid(360.0);
            }
        }
        for graphic in scene
            .component_graphics
            .iter_mut()
            .filter(|g| g.component_uuid == self.component.component_uuid)
        {
            pose.path(&mut graphic.path)?;
            for hole in &mut graphic.holes {
                pose.path(hole)?;
            }
        }
        for graphic in &mut scene.board_graphics {
            if graphic.object_kind == "footprint"
                && graphic.source_object_uuid == self.component.component_uuid
            {
                pose.path(&mut graphic.path)?;
                for hole in &mut graphic.holes {
                    pose.path(hole)?;
                }
            }
        }
        for text in scene
            .component_texts
            .iter_mut()
            .filter(|t| t.component_uuid == self.component.component_uuid)
        {
            text.position = pose.point(text.position)?;
            if self.quarter_turns != 0 {
                // Text strokes are in a Cartesian Y-up frame.
                text.rotation_degrees =
                    (text.rotation_degrees - pose.degrees() as f32).rem_euclid(360.0);
            }
            for polygon in &mut text.cached_polygons {
                pose.path(polygon)?;
            }
        }
        for &(index, from, to) in &self.airwire_ends {
            let points = &mut scene.unrouted_primitives[index].path;
            if let [first, .., last] = points.as_mut_slice() {
                if from {
                    *first = pose.point(*first)?;
                }
                if to {
                    *last = pose.point(*last)?;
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

#[cfg(test)]
mod rotation_tests;
