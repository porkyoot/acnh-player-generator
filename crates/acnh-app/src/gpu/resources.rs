//! Offscreen texture, uniform buffer, and material bind-group helpers for [`crate::gpu::viewport`].

use acnh_io::RgbaSurface;
use bytemuck::Zeroable;
use wgpu::util::DeviceExt;

use crate::gpu::pipelines::{DEPTH_FORMAT, OFFSCREEN_COLOR_FORMAT};
use crate::gpu::types::SceneUniforms;

pub(crate) struct OffscreenBuffers {
    pub width: u32,
    pub height: u32,
    pub color_view: wgpu::TextureView,
    pub depth_view: wgpu::TextureView,
    pub egui_tex_id: egui::TextureId,
}

#[derive(Clone, Copy)]
pub(crate) struct MaterialTexInput<'a> {
    pub albedo: &'a RgbaSurface,
    pub orm: &'a RgbaSurface,
    pub wrap_s: wgpu::AddressMode,
    pub wrap_t: wgpu::AddressMode,
}

pub(crate) fn create_uniform_pair(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
) -> (wgpu::Buffer, wgpu::BindGroup) {
    let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("scene_uniform_buf"),
        contents: bytemuck::bytes_of(&SceneUniforms::zeroed()),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("scene_uniform_bg"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: buffer.as_entire_binding(),
        }],
    });
    (buffer, bind_group)
}

pub(crate) fn create_material_bind_group(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    layout: &wgpu::BindGroupLayout,
    input: MaterialTexInput<'_>,
) -> wgpu::BindGroup {
    let albedo_view = upload_rgba_texture(device, queue, input.albedo, "mat_albedo");
    let orm_view = upload_rgba_texture(device, queue, input.orm, "mat_orm");
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("mat_sampler"),
        address_mode_u: input.wrap_s,
        address_mode_v: input.wrap_t,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..wgpu::SamplerDescriptor::default()
    });
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("mat_bind_group"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&albedo_view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(&orm_view),
            },
        ],
    })
}

fn upload_rgba_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    surf: &RgbaSurface,
    label: &str,
) -> wgpu::TextureView {
    let size = wgpu::Extent3d {
        width: surf.width.max(1),
        height: surf.height.max(1),
        depth_or_array_layers: 1,
    };
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &surf.rgba,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(4 * surf.width.max(1)),
            rows_per_image: Some(surf.height.max(1)),
        },
        size,
    );
    tex.create_view(&wgpu::TextureViewDescriptor::default())
}

pub(crate) fn allocate_offscreen(
    device: &wgpu::Device,
    egui_renderer: &mut egui_wgpu::Renderer,
    size_px: [u32; 2],
    existing_id: Option<egui::TextureId>,
) -> OffscreenBuffers {
    let [width, height] = size_px;
    let extent = wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let color_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("viewport_offscreen_color"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: OFFSCREEN_COLOR_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[OFFSCREEN_COLOR_FORMAT],
    });
    let color_view = color_tex.create_view(&wgpu::TextureViewDescriptor::default());
    let depth_view = create_depth_view(device, extent);

    let egui_tex_id = if let Some(id) = existing_id {
        egui_renderer.update_egui_texture_from_wgpu_texture(
            device,
            &color_view,
            wgpu::FilterMode::Linear,
            id,
        );
        id
    } else {
        egui_renderer.register_native_texture(device, &color_view, wgpu::FilterMode::Linear)
    };

    OffscreenBuffers {
        width,
        height,
        color_view,
        depth_view,
        egui_tex_id,
    }
}

fn create_depth_view(device: &wgpu::Device, extent: wgpu::Extent3d) -> wgpu::TextureView {
    let depth_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("viewport_offscreen_depth"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: DEPTH_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    depth_tex.create_view(&wgpu::TextureViewDescriptor::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn material_tex_input_preserves_surface_dimensions() {
        let s = RgbaSurface::solid_4x4([255, 0, 0, 255]);
        let inp = MaterialTexInput {
            albedo: &s,
            orm: &s,
            wrap_s: wgpu::AddressMode::Repeat,
            wrap_t: wgpu::AddressMode::ClampToEdge,
        };
        assert_eq!(inp.albedo.width, 4);
        assert_eq!(inp.wrap_t, wgpu::AddressMode::ClampToEdge);
    }
}
