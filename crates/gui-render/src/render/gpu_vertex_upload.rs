//! Per-frame GPU vertex-buffer synchronization.
//!
//! Keeping the buffer inventory together makes it harder to add an immediate
//! overlay without also defining its upload lifetime. This is a real child
//! module, rather than another textual inclusion into the renderer root.

use super::*;
#[path = "cold_world_upload.rs"]
mod cold_world;
#[path = "screen_quad_gpu.rs"]
pub(super) mod screen_quads;
pub(super) use cold_world::ColdWorldUploads;

// Shared inventories for plan collection, cancellation, consumption and retirement.
macro_rules! screen_streams {
    ($this:ident, $stream:ident, $action:expr $(, $mutability:ident)?) => {{
        let $stream = & $($mutability)? $this.panel_gpu;
        $action;
        let $stream = & $($mutability)? $this.viewport_underlay_gpu;
        $action;
        let $stream = & $($mutability)? $this.viewport_overlay_gpu;
        $action;
        let $stream = & $($mutability)? $this.board_interaction_gpu;
        $action;
        let $stream = & $($mutability)? $this.console_gpu.vertices;
        $action;
        let $stream = & $($mutability)? $this.menu_backdrop.panels;
        $action;
        let $stream = & $($mutability)? $this.menu_overlay_gpu;
        $action;
        let $stream = & $($mutability)? $this.schematic_overlay_gpu;
        $action;
        let $stream = & $($mutability)? $this.selection_mask.table_gpu;
        $action;
        let $stream = & $($mutability)? $this.selection_stroke_clips.gpu;
        $action;
        let $stream = & $($mutability)? $this.selection_stroke_gpu;
        $action;
        let $stream = & $($mutability)? $this.surface_grid_gpu;
        $action;
    }};
}
pub(super) use screen_streams;

macro_rules! world_streams {
    ($this:ident, $stream:ident, $action:expr $(, $mutability:ident)?) => {{
        let $stream = & $($mutability)? $this.world_glyph_points_gpu;
        $action;
        let $stream = & $($mutability)? $this.world_glyph_materials_gpu;
        $action;
        let $stream = & $($mutability)? $this.schematic_glyph_points_gpu;
        $action;
        let $stream = & $($mutability)? $this.schematic_glyph_materials_gpu;
        $action;
        let $stream = & $($mutability)? $this.world_vertices_gpu;
        $action;
        let $stream = & $($mutability)? $this.world_strokes_gpu;
        $action;
        let $stream = & $($mutability)? $this.schematic_world_vertices_gpu;
        $action;
        let $stream = & $($mutability)? $this.schematic_world_strokes_gpu;
        $action;
    }};
}
impl Renderer {
    pub(super) fn upload_menu_quads(
        &mut self,
        device: &wgpu::Device,
        vertices: &[Vertex],
    ) -> anyhow::Result<()> {
        let bytes = screen_quads::encode(vertices, &self.atlas.staging_budget)?;
        let prepared = self.menu_overlay_gpu.prepare_owned(
            device,
            "datum-menu-overlay-quad-buffer",
            bytes,
            44,
        )?;
        self.menu_overlay_gpu.commit_owned(prepared);
        Ok(())
    }

    /// CPU grid keys, vertices and batches, including Datum allocation headers.
    pub fn surface_grid_cache_bytes(&self) -> u64 {
        self.surface_grids.allocated_bytes()
    }

    /// Glyph instance preparation, comparison and batch storage under staging admission.
    pub fn glyph_upload_storage_bytes(&self) -> u64 {
        self.text_renderer.cpu_storage_bytes() + self.menu_overlay_text_renderer.cpu_storage_bytes()
    }

    /// Submitted and prepared screen comparison capacities, including Datum headers.
    /// These reusable CPU snapshots share host/process staging admission.
    pub fn screen_upload_snapshot_bytes(&self) -> u64 {
        let mut bytes = self.terminal_graphics.vertex_snapshot_bytes();
        screen_streams!(self, stream, bytes += stream.snapshot_bytes());
        bytes
    }

    /// Retained dirty-range capacities and Datum headers, charged to staging.
    /// Includes empty reusable slots; snapshot payload accounting is separate.
    pub fn screen_upload_metadata_bytes(&self) -> u64 {
        let mut bytes = self.terminal_graphics.pending_vertex_metadata_bytes();
        screen_streams!(self, stream, bytes += stream.pending_metadata_bytes());
        bytes
    }

    pub(super) fn cancel_vertex_uploads(&mut self) {
        screen_streams!(self, stream, stream.cancel_uploads(), mut);
        world_streams!(self, stream, stream.cancel_uploads(), mut);
        for entry in self.qualified_schematic_gpu.entries.iter_mut() {
            entry.cancel();
        }
        self.terminal_graphics.cancel_uploads();
    }

    pub(super) fn finish_screen_uploads(&mut self) {
        screen_streams!(self, stream, stream.finish_uploads(), mut);
        self.terminal_graphics.finish_vertex_uploads();
    }

    pub(super) fn vertex_submission_refs(
        &mut self,
    ) -> Vec<crate::text_gpu::lifetime::SubmissionRef> {
        let mut refs = Vec::new();
        screen_streams!(self, stream, refs.extend(stream.submission_ref()));
        world_streams!(self, stream, refs.extend(stream.submission_ref()));
        for entry in self.qualified_schematic_gpu.entries.iter() {
            refs.extend(entry.refs());
        }
        refs.extend(self.terminal_graphics.submission_refs());
        refs
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn upload_frame_vertices(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        panel: &[Vertex],
        viewport_underlay: &[Vertex],
        viewport_overlay: &[Vertex],
        board_interaction: &[Vertex],
        console_overlay: &[Vertex],
        menu_overlay: &[Vertex],
        world: Option<&gpu_data::shared_geometry::SharedGeometry<Vertex>>,
        schematic_world: Option<&RetainedScene>,
        schematic_overlay: &[Vertex],
    ) -> anyhow::Result<()> {
        self.panel_gpu
            .sync(device, queue, "datum-gui-render-panel-vertex-buffer", panel)?;
        self.viewport_underlay_gpu.sync(
            device,
            queue,
            "datum-gui-render-viewport-underlay-vertex-buffer",
            viewport_underlay,
        )?;
        let bytes = screen_quads::encode(viewport_overlay, &self.atlas.staging_budget)?;
        let prepared = self.viewport_overlay_gpu.prepare_owned(
            device,
            "datum-gui-render-viewport-overlay-quad-buffer",
            bytes,
            44,
        )?;
        self.viewport_overlay_gpu.commit_owned(prepared);
        self.board_interaction_gpu.sync(
            device,
            queue,
            "datum-gui-render-board-interaction-vertex-buffer",
            board_interaction,
        )?;
        self.console_gpu.upload(device, queue, console_overlay)?;
        self.upload_menu_quads(device, menu_overlay)?;
        if let Some(world) = world {
            self.world_vertices_gpu
                .sync(device, queue, "datum-world-vertices", world)?;
        } else {
            self.world_vertices_gpu.clear();
            self.world_strokes_gpu.clear();
            self.world_glyph_points_gpu.clear();
            self.world_glyph_materials_gpu.clear();
        }
        if let Some(scene) = schematic_world {
            self.schematic_world_vertices_gpu.sync(
                device,
                queue,
                "datum-schematic-world-vertices",
                &scene.world_vertices,
            )?;
        } else {
            self.schematic_world_vertices_gpu.clear();
            self.schematic_world_strokes_gpu.clear();
            self.schematic_glyph_points_gpu.clear();
            self.schematic_glyph_materials_gpu.clear();
        }
        self.schematic_overlay_gpu.sync(
            device,
            queue,
            "datum-gui-render-schematic-overlay-vertex-buffer",
            schematic_overlay,
        )?;
        Ok(())
    }
}
