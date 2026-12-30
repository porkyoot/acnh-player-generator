//! Reusable offscreen `wgpu` 3D studio thumbnail renderer for wardrobe browser item cards.

use acnh_export::AlphaKind;
use acnh_io::{LoadedCharacter, RgbaSurface};
use bytemuck::cast_slice;
use glam::Vec3;

use crate::camera::OrbitCamera;
use crate::gpu::mesh_upload::{GpuMeshDraw, MeshUploadCtx, upload_character_draws};
use crate::gpu::pipelines::{DEPTH_FORMAT, GpuPipelines, create_pipelines};
use crate::gpu::readback::{
    ReadbackPadding, copy_texture_to_staging, create_capture_texture, create_readback_buffer,
    readback_rgba,
};
use crate::gpu::resources::{MaterialTexInput, create_material_bind_group, create_uniform_pair};
use crate::gpu::types::{AppError, SceneUniforms};
use crate::theme_adapter::{ThemeMode, thumb_wgpu_clear};

const THUMB_RENDER_PX: u32 = 128;

/// Inputs for rendering a single 3D item preview thumbnail.
pub(crate) struct ThumbItemArgs<'a> {
    pub device: &'a wgpu::Device,
    pub queue: &'a wgpu::Queue,
    pub loaded: &'a LoadedCharacter,
    pub yaw_rad: f32,
    pub theme_mode: ThemeMode,
}

/// Reusable `128x128` offscreen `wgpu` pipeline for rendering 3D item preview thumbnails.
pub(crate) struct ThumbGpuRenderer {
    pipelines: GpuPipelines,
    opaque_uniform_buf: wgpu::Buffer,
    mask_uniform_buf: wgpu::Buffer,
    opaque_uniform_bg: wgpu::BindGroup,
    mask_uniform_bg: wgpu::BindGroup,
    fallback_mat_bg: wgpu::BindGroup,
    color_tex: wgpu::Texture,
    color_view: wgpu::TextureView,
    depth_view: wgpu::TextureView,
    staging: wgpu::Buffer,
    padding: ReadbackPadding,
}

impl ThumbGpuRenderer {
    /// Allocates reusable `128x128` color/depth textures, pipelines, and readback buffer.
    pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let pipelines = create_pipelines(device);
        let (opaque_uniform_buf, opaque_uniform_bg) =
            create_uniform_pair(device, &pipelines.uniform_layout);
        let (mask_uniform_buf, mask_uniform_bg) =
            create_uniform_pair(device, &pipelines.uniform_layout);

        let white = RgbaSurface::solid_4x4([255, 255, 255, 255]);
        let orm = RgbaSurface::solid_4x4([255, 210, 0, 255]);
        let fallback_mat_bg = create_material_bind_group(
            device,
            queue,
            &pipelines.material_layout,
            MaterialTexInput {
                albedo: &white,
                orm: &orm,
                wrap_s: wgpu::AddressMode::Repeat,
                wrap_t: wgpu::AddressMode::Repeat,
            },
        );

        let padding = ReadbackPadding::new(THUMB_RENDER_PX, THUMB_RENDER_PX);
        let color_tex = create_capture_texture(device, [THUMB_RENDER_PX, THUMB_RENDER_PX]);
        let color_view = color_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let depth_view = create_thumb_depth_view(device);
        let staging = create_readback_buffer(device, padding);

        Self {
            pipelines,
            opaque_uniform_buf,
            mask_uniform_buf,
            opaque_uniform_bg,
            mask_uniform_bg,
            fallback_mat_bg,
            color_tex,
            color_view,
            depth_view,
            staging,
            padding,
        }
    }

    /// Renders `loaded` auto-framed in a `128x128` 3/4 studio shot and reads back RGBA8 pixels.
    ///
    /// # Errors
    ///
    /// Returns [`AppError`] if GPU readback fails.
    pub(crate) fn render_item(&self, args: &ThumbItemArgs<'_>) -> Result<RgbaSurface, AppError> {
        let camera = frame_preview_camera(args.loaded, args.yaw_rad);
        self.write_uniforms(args.queue, camera);

        let draws = upload_character_draws(
            &MeshUploadCtx {
                device: args.device,
                queue: args.queue,
                material_layout: &self.pipelines.material_layout,
                fallback_mat_bg: &self.fallback_mat_bg,
            },
            args.loaded,
        );

        let mut encoder = args
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("thumb_3d_render"),
            });
        self.record_pass(&mut encoder, &draws, args.theme_mode);
        copy_texture_to_staging(&mut encoder, &self.color_tex, &self.staging, self.padding);
        args.queue.submit([encoder.finish()]);
        readback_rgba(args.device, &self.staging, self.padding)
    }

    fn write_uniforms(&self, queue: &wgpu::Queue, camera: OrbitCamera) {
        let vp = camera.view_proj(1.0).to_cols_array_2d();
        let eye = camera.eye_position();
        let cam_pos = [eye.x, eye.y, eye.z, 1.0];
        for (buf, cutoff) in [
            (&self.opaque_uniform_buf, 0.0_f32),
            (&self.mask_uniform_buf, 0.5_f32),
        ] {
            let u = [SceneUniforms {
                view_proj: vp,
                camera_pos: cam_pos,
                params: [cutoff, 0.0, 0.0, 0.0],
            }];
            queue.write_buffer(buf, 0, cast_slice(&u));
        }
    }

    fn record_pass(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        draws: &[GpuMeshDraw],
        theme_mode: ThemeMode,
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("thumb_3d_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.color_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(thumb_wgpu_clear(theme_mode)),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.depth_view,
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

        for draw in draws {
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
}

fn create_thumb_depth_view(device: &wgpu::Device) -> wgpu::TextureView {
    let depth_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("thumb_3d_depth"),
        size: wgpu::Extent3d {
            width: THUMB_RENDER_PX,
            height: THUMB_RENDER_PX,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: DEPTH_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    depth_tex.create_view(&wgpu::TextureViewDescriptor::default())
}

/// Computes an auto-framed studio [`OrbitCamera`] fitting every vertex of `loaded`.
#[must_use]
fn frame_preview_camera(loaded: &LoadedCharacter, yaw_rad: f32) -> OrbitCamera {
    let mut bmin = Vec3::splat(f32::INFINITY);
    let mut bmax = Vec3::splat(f32::NEG_INFINITY);
    for mesh in &loaded.scene.meshes {
        for v in &mesh.vertices {
            let p = Vec3::from_array(v.position);
            bmin = bmin.min(p);
            bmax = bmax.max(p);
        }
    }
    if !bmin.is_finite() || !bmax.is_finite() {
        return OrbitCamera::default();
    }
    let center = (bmin + bmax) * 0.5;
    let half = (bmax - bmin) * 0.5;
    let radius = half.length().max(0.4);
    let half_fov = 19.0_f32.to_radians();
    let distance = ((radius / half_fov.sin()) * 0.88).clamp(2.0, 90.0);
    OrbitCamera {
        target: center,
        yaw_rad,
        pitch_rad: 0.24,
        distance,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acnh_collada::{ComposedCharacter, ComposedMesh, MaterialChannel, Vertex};
    use std::collections::BTreeMap;

    #[test]
    fn frame_preview_camera_centers_target_and_scales_distance_with_mesh_bounds() {
        let mk_v = |p: [f32; 3]| Vertex {
            position: p,
            normal: [0.0, 1.0, 0.0],
            uv: [0.0; 2],
            color: [1.0; 4],
            joints: [0; 4],
            weights: [1.0, 0.0, 0.0, 0.0],
        };
        let loaded = LoadedCharacter {
            scene: ComposedCharacter {
                joints: vec![],
                meshes: vec![ComposedMesh {
                    name: String::from("Hat"),
                    material_key: String::from("preview::mCap"),
                    channel: MaterialChannel::default(),
                    vertices: vec![mk_v([-3.0, 0.0, -3.0]), mk_v([3.0, 6.0, 3.0])],
                    indices: vec![0, 1, 0],
                }],
            },
            materials: BTreeMap::new(),
        };
        let cam = frame_preview_camera(&loaded, 0.45);
        assert!((cam.target.y - 3.0).abs() < 1e-4);
        assert!(cam.distance > 8.0 && cam.distance < 30.0);
        assert!((cam.yaw_rad - 0.45).abs() < 1e-5);
    }
}
