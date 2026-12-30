//! Offscreen `wgpu` 3D character PBR renderer integrated with `egui_wgpu::Renderer`.

use std::path::Path;

use acnh_export::AlphaKind;
use acnh_io::{LoadedCharacter, RgbaSurface};
use bytemuck::cast_slice;

use crate::camera::OrbitCamera;
use crate::gpu::mesh_upload::{GpuMeshDraw, MeshUploadCtx, upload_character_draws};
use crate::gpu::pedestal::{PedestalDrawArgs, PedestalGpu};
use crate::gpu::pipelines::{GpuPipelines, create_pipelines};
use crate::gpu::resources::{
    MaterialTexInput, OffscreenBuffers, allocate_offscreen, create_material_bind_group,
    create_uniform_pair,
};
use crate::gpu::types::SceneUniforms;
use crate::theme_adapter::{ThemeMode, viewport_wgpu_clear};

/// Borrowed `wgpu` and `egui_wgpu` handles required to render a viewport frame.
pub(crate) struct GpuFrameContext<'a> {
    pub device: &'a wgpu::Device,
    pub queue: &'a wgpu::Queue,
    pub egui_renderer: &'a mut egui_wgpu::Renderer,
}

/// Per-frame parameters for rendering the 3D character viewport.
#[derive(Clone, Copy)]
pub(crate) struct ViewportRenderArgs {
    pub width: u32,
    pub height: u32,
    pub camera: OrbitCamera,
    pub show_grid: bool,
    pub theme_mode: ThemeMode,
}

/// Manages `wgpu` pipelines, character mesh/texture buffers, and the offscreen `egui` texture.
pub(crate) struct ViewportGpu {
    pipelines: GpuPipelines,
    opaque_uniform_buf: wgpu::Buffer,
    mask_uniform_buf: wgpu::Buffer,
    opaque_uniform_bg: wgpu::BindGroup,
    mask_uniform_bg: wgpu::BindGroup,
    fallback_mat_bg: wgpu::BindGroup,
    pedestal: PedestalGpu,
    draws: Vec<GpuMeshDraw>,
    target: OffscreenBuffers,
}

impl ViewportGpu {
    /// Initializes pipelines, uniform bind groups, grass pedestal, and a `640x640` offscreen target.
    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        egui_renderer: &mut egui_wgpu::Renderer,
        dump_root: &Path,
    ) -> Self {
        let pipelines = create_pipelines(device);
        let (opaque_uniform_buf, opaque_uniform_bg) =
            create_uniform_pair(device, &pipelines.uniform_layout);
        let (mask_uniform_buf, mask_uniform_bg) =
            create_uniform_pair(device, &pipelines.uniform_layout);

        let white = RgbaSurface::solid_4x4([255, 255, 255, 255]);
        let default_orm = RgbaSurface::solid_4x4([255, 210, 0, 255]);
        let fallback_mat_bg = create_material_bind_group(
            device,
            queue,
            &pipelines.material_layout,
            MaterialTexInput {
                albedo: &white,
                orm: &default_orm,
                wrap_s: wgpu::AddressMode::Repeat,
                wrap_t: wgpu::AddressMode::Repeat,
            },
        );
        let pedestal = PedestalGpu::new(device, queue, &pipelines.material_layout, dump_root);

        let target = allocate_offscreen(device, egui_renderer, [640, 640], None);
        Self {
            pipelines,
            opaque_uniform_buf,
            mask_uniform_buf,
            opaque_uniform_bg,
            mask_uniform_bg,
            fallback_mat_bg,
            pedestal,
            draws: Vec::new(),
            target,
        }
    }

    /// Reloads the grass pedestal textures when the user switches to a different dump folder.
    pub(crate) fn reload_pedestal(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        dump_root: &Path,
    ) {
        self.pedestal = PedestalGpu::new(device, queue, &self.pipelines.material_layout, dump_root);
    }

    /// Returns the `egui::TextureId` displaying the rendered 3D viewport.
    #[must_use]
    pub(crate) const fn texture_id(&self) -> egui::TextureId {
        self.target.egui_tex_id
    }

    /// Uploads a newly composed [`LoadedCharacter`] onto the GPU, sorting transparent draws last.
    pub(crate) fn upload_character(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        loaded: &LoadedCharacter,
    ) {
        let ctx = MeshUploadCtx {
            device,
            queue,
            material_layout: &self.pipelines.material_layout,
            fallback_mat_bg: &self.fallback_mat_bg,
        };
        self.draws = upload_character_draws(&ctx, loaded);
    }

    /// Resizes offscreen textures if needed and records the 3D render pass onto `encoder`.
    pub(crate) fn render_frame(
        &mut self,
        gpu: &mut GpuFrameContext<'_>,
        encoder: &mut wgpu::CommandEncoder,
        args: ViewportRenderArgs,
    ) {
        let w = clamp_viewport_dim(args.width);
        let h = clamp_viewport_dim(args.height);
        if w != self.target.width || h != self.target.height {
            self.target = allocate_offscreen(
                gpu.device,
                gpu.egui_renderer,
                [w, h],
                Some(self.target.egui_tex_id),
            );
        }
        self.write_scene_uniforms(gpu.queue, [w, h], args.camera);
        self.record_3d_pass(encoder, args.show_grid, args.theme_mode);
    }

    fn write_scene_uniforms(&self, queue: &wgpu::Queue, size_px: [u32; 2], camera: OrbitCamera) {
        let w_f32 = f32::from(u16::try_from(size_px[0]).unwrap_or(640));
        let h_f32 = f32::from(u16::try_from(size_px[1]).unwrap_or(640));
        let vp = camera.view_proj(w_f32 / h_f32).to_cols_array_2d();
        let eye = camera.eye_position();
        let cam_pos = [eye.x, eye.y, eye.z, 1.0];

        for (buf, params) in [
            (&self.opaque_uniform_buf, [0.0, 0.0, 0.0, 0.0]),
            (&self.mask_uniform_buf, [0.5, 0.0, 0.0, 0.0]),
        ] {
            let u = [SceneUniforms {
                view_proj: vp,
                camera_pos: cam_pos,
                params,
            }];
            queue.write_buffer(buf, 0, cast_slice(&u));
        }
    }

    fn record_3d_pass(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        show_grid: bool,
        theme_mode: ThemeMode,
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("wardrobe_3d_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.target.color_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(viewport_wgpu_clear(theme_mode)),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.target.depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });

        if show_grid {
            self.pedestal.draw(
                &mut pass,
                PedestalDrawArgs {
                    pipeline: &self.pipelines.opaque_pipeline,
                    opaque_uniform_bg: &self.opaque_uniform_bg,
                    mask_uniform_bg: &self.mask_uniform_bg,
                },
            );
        }
        for draw in &self.draws {
            self.draw_single_mesh(&mut pass, draw);
        }
    }

    fn draw_single_mesh<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>, draw: &'a GpuMeshDraw) {
        match draw.alpha {
            AlphaKind::Opaque => {
                pass.set_pipeline(&self.pipelines.opaque_pipeline);
                pass.set_bind_group(0, &self.opaque_uniform_bg, &[]);
            }
            AlphaKind::Mask => {
                pass.set_pipeline(&self.pipelines.opaque_pipeline);
                pass.set_bind_group(0, &self.mask_uniform_bg, &[]);
            }
            AlphaKind::Blend => {
                pass.set_pipeline(&self.pipelines.blend_pipeline);
                pass.set_bind_group(0, &self.opaque_uniform_bg, &[]);
            }
        }
        pass.set_bind_group(1, &draw.material_bind, &[]);
        pass.set_vertex_buffer(0, draw.vertex_buffer.slice(..));
        pass.set_index_buffer(draw.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..draw.index_count, 0, 0..1);
    }
}

fn clamp_viewport_dim(dim: u32) -> u32 {
    dim.clamp(64, 4096)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_viewport_dim_bounds_offscreen_render_targets() {
        assert_eq!(clamp_viewport_dim(0), 64);
        assert_eq!(clamp_viewport_dim(960), 960);
        assert_eq!(clamp_viewport_dim(99999), 4096);
    }
}
