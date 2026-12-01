//! Resolve only the pixels behind the dropdown and its blur halo. Ordinary
//! presentation targets need no sampling or copy usage, including offscreen views.
use super::*;
use crate::renderer_state::damage::clip::Clip;
use crate::text_gpu::budget::Budget;
use std::sync::{Arc, OnceLock};

#[path = "menu_backdrop_pipeline.rs"]
mod pipeline;

pub(crate) struct Backdrop {
    pub(crate) panels: gpu_data::screen_buffer::ScreenBuffer,
    pub(crate) crop: gpu_surface::SurfaceAttachments,
    pipelines: OnceLock<pipeline::Pipelines>,
    count: u32,
}

impl Backdrop {
    pub(crate) fn new(screen: Arc<Budget>, staging: Arc<Budget>) -> Self {
        Self {
            panels: gpu_data::screen_buffer::ScreenBuffer::with_budget(screen)
                .with_staging_budget(staging),
            crop: gpu_surface::SurfaceAttachments::sampled(),
            pipelines: OnceLock::new(),
            count: 0,
        }
    }

    pub(crate) fn preserve_allowances(&mut self, old: &Self) {
        self.crop = old.crop.replacement();
        self.panels = old.panels.replacement();
    }

    pub(crate) fn active(&self) -> bool {
        self.count != 0
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        prepared: &PreparedScene,
        extent: [u32; 2],
        raster: [u32; 2],
        format: wgpu::TextureFormat,
        samples: u32,
        consumers: resource_consumers::Consumers,
    ) -> anyhow::Result<()> {
        self.count = 0;
        let scale = [
            raster[0] as f32 / extent[0] as f32,
            raster[1] as f32 / extent[1] as f32,
        ];
        let mut origin = raster;
        let mut end = [0u32; 2];
        let mut rows = Vec::with_capacity(prepared.menu_backdrops.len());
        for card in &prepared.menu_backdrops {
            let r = card.rect;
            let rect = [
                r.x * scale[0],
                r.y * scale[1],
                r.width * scale[0],
                r.height * scale[1],
            ];
            if (0..2).any(|i| rect[i] >= raster[i] as f32 || rect[i] + rect[i + 2] <= 0.0) {
                continue;
            }
            let radius = [
                card.blur_radius_px * scale[0],
                card.blur_radius_px * scale[1],
            ];
            for i in 0..2 {
                origin[i] = origin[i].min((rect[i] - radius[i]).floor() as u32);
                end[i] =
                    end[i].max(((rect[i] + rect[i + 2] + radius[i]).ceil() as u32).min(raster[i]));
            }
            rows.push([
                rect,
                [
                    radius[0],
                    radius[1],
                    card.corner_radius_px * scale[0],
                    card.corner_radius_px * scale[1],
                ],
                [0.0; 4],
                [
                    PANEL_CARD_BG[0],
                    PANEL_CARD_BG[1],
                    PANEL_CARD_BG[2],
                    menu_chrome::MENU_BACKDROP_OPACITY,
                ],
            ]);
        }
        if rows.is_empty() {
            self.crop.clear_sampled();
            return Ok(());
        }
        for row in &mut rows {
            row[2] = [
                origin[0] as f32,
                origin[1] as f32,
                raster[0] as f32,
                raster[1] as f32,
            ];
        }
        self.panels
            .sync(device, queue, "datum-menu-panels", &rows)?;
        self.panels.set_consumers(consumers);
        self.crop
            .prepare_sampled(device, end[0] - origin[0], end[1] - origin[1], format, 1)?;
        self.crop.set_consumers(consumers);
        self.pipelines
            .get_or_init(|| pipeline::Pipelines::new(device, format, samples));
        self.count = u32::try_from(rows.len())?;
        Ok(())
    }
}

impl Renderer {
    pub(crate) fn encode_menu_backdrop(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        working: &wgpu::TextureView,
        target: &crate::render_input::FrameTarget,
        prepared: &PreparedScene,
        extent: [u32; 2],
    ) -> anyhow::Result<std::time::Duration> {
        let backdrop = &self.menu_backdrop;
        let pipelines = backdrop.pipelines.get().expect("prepared menu pipelines");
        let crop = backdrop
            .crop
            .current_sampled_view()
            .expect("prepared menu crop");
        let buffer = backdrop.panels.buffer().expect("prepared menu geometry");
        let bind = |pipeline: &wgpu::RenderPipeline, binding, view| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("datum-menu-backdrop-source"),
                layout: &pipeline.get_bind_group_layout(0),
                entries: &[wgpu::BindGroupEntry {
                    binding,
                    resource: wgpu::BindingResource::TextureView(view),
                }],
            })
        };
        let source = bind(&pipelines.resolve, 0, working);
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("datum-menu-backdrop-crop"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: crop,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&pipelines.resolve);
            pass.set_vertex_buffer(0, buffer.slice(..));
            pass.set_bind_group(0, &source, &[]);
            pass.draw(0..3, 0..1);
        }
        let sampled = bind(&pipelines.blur, 1, crop);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("datum-menu-backdrop-and-foreground"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: working,
                resolve_target: Some(target.view()),
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Discard,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&pipelines.blur);
        pass.set_vertex_buffer(0, buffer.slice(..));
        pass.set_bind_group(0, &sampled, &[]);
        pass.draw(0..6, 0..backdrop.count);
        let started = std::time::Instant::now();
        self.draw_menu_foreground(
            &mut pass,
            prepared,
            extent[0],
            extent[1],
            &self.damage_masks.unrestricted.group,
            Clip::resampled(extent, target.raster_extent(extent)),
        )?;
        Ok(started.elapsed())
    }
}
