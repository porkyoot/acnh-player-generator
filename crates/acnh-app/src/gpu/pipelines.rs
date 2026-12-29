//! `wgpu` shader, bind-group layout, and triangle/line render pipeline constructors.

use std::borrow::Cow;
use std::num::NonZeroU64;

use crate::gpu::types::{GpuVertex, SceneUniforms};

pub(crate) const OFFSCREEN_COLOR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
pub(crate) const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

pub(crate) struct GpuPipelines {
    pub uniform_layout: wgpu::BindGroupLayout,
    pub material_layout: wgpu::BindGroupLayout,
    pub opaque_pipeline: wgpu::RenderPipeline,
    pub blend_pipeline: wgpu::RenderPipeline,
}

pub(crate) fn create_pipelines(device: &wgpu::Device) -> GpuPipelines {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("acnh_wardrobe_pbr_shader"),
        source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(include_str!("shader.wgsl"))),
    });
    let uniform_layout = create_uniform_bind_layout(device);
    let material_layout = create_material_bind_layout(device);
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("wardrobe_pipeline_layout"),
        bind_group_layouts: &[Some(&uniform_layout), Some(&material_layout)],
        immediate_size: 0,
    });

    let build = |topology, alpha_blend, depth_write| {
        build_render_pipeline(
            device,
            &pipeline_layout,
            &shader,
            PipelineSpec {
                topology,
                alpha_blend,
                depth_write,
            },
        )
    };
    GpuPipelines {
        uniform_layout,
        material_layout,
        opaque_pipeline: build(wgpu::PrimitiveTopology::TriangleList, false, true),
        blend_pipeline: build(wgpu::PrimitiveTopology::TriangleList, true, false),
    }
}

fn create_uniform_bind_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("scene_uniform_layout"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: NonZeroU64::new(uniform_byte_size()),
            },
            count: None,
        }],
    })
}

const fn uniform_byte_size() -> u64 {
    core::mem::size_of::<SceneUniforms>() as u64
}

fn create_material_bind_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let tex_entry = |binding: u32| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            multisampled: false,
            view_dimension: wgpu::TextureViewDimension::D2,
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
        },
        count: None,
    };
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("material_bind_layout"),
        entries: &[
            tex_entry(0),
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
            tex_entry(2),
        ],
    })
}

#[derive(Clone, Copy)]
struct PipelineSpec {
    topology: wgpu::PrimitiveTopology,
    alpha_blend: bool,
    depth_write: bool,
}

fn build_render_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    shader: &wgpu::ShaderModule,
    spec: PipelineSpec,
) -> wgpu::RenderPipeline {
    let blend = if spec.alpha_blend {
        Some(wgpu::BlendState::ALPHA_BLENDING)
    } else {
        Some(wgpu::BlendState::REPLACE)
    };

    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("wardrobe_mesh_pipeline"),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_main"),
            buffers: &[Some(GpuVertex::layout())],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        primitive: wgpu::PrimitiveState {
            topology: spec.topology,
            cull_mode: None,
            ..wgpu::PrimitiveState::default()
        },
        depth_stencil: Some(build_depth_stencil(spec.depth_write)),
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format: OFFSCREEN_COLOR_FORMAT,
                blend,
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        multiview_mask: None,
        cache: None,
    })
}

fn build_depth_stencil(depth_write: bool) -> wgpu::DepthStencilState {
    wgpu::DepthStencilState {
        format: DEPTH_FORMAT,
        depth_write_enabled: Some(depth_write),
        depth_compare: Some(wgpu::CompareFunction::LessEqual),
        stencil: wgpu::StencilState::default(),
        bias: wgpu::DepthBiasState::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uniform_byte_size_is_16_byte_aligned_for_wgpu() {
        let size = uniform_byte_size();
        assert_eq!(size, 96);
        assert_eq!(size % 16, 0);
    }
}
