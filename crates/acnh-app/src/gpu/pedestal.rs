//! GPU buffers and texture bindings for the squarish 3D ACNH cliff pedestal and spring weeds.

use std::path::Path;

use acnh_export::AlphaKind;
use acnh_io::RgbaSurface;
use acnh_io::grass_pedestal::{PedestalTextures, load_pedestal_textures};
use acnh_io::pedestal_props::{
    PedestalPropMesh, load_cliff_grass_fringe, load_pedestal_cliff_props, load_pedestal_weed_props,
};
use bytemuck::cast_slice;
use wgpu::util::DeviceExt;

use crate::gpu::pedestal_mesh::{
    RawPedestalMesh, build_cliff_rim_mesh, build_grass_fringe_mesh, build_grass_top_mesh,
};
use crate::gpu::resources::{MaterialTexInput, create_material_bind_group};
use crate::gpu::types::GpuVertex;

struct PropDraw {
    vbuf: wgpu::Buffer,
    ibuf: wgpu::Buffer,
    index_count: u32,
    mat_bg: wgpu::BindGroup,
}

#[derive(Clone, Copy)]
struct PedestalUploadCtx<'a> {
    device: &'a wgpu::Device,
    queue: &'a wgpu::Queue,
    layout: &'a wgpu::BindGroupLayout,
    orm: &'a RgbaSurface,
}

/// Draw call arguments binding opaque and alpha-masked scene uniform groups.
#[derive(Clone, Copy)]
pub(crate) struct PedestalDrawArgs<'a> {
    pub pipeline: &'a wgpu::RenderPipeline,
    pub opaque_uniform_bg: &'a wgpu::BindGroup,
    pub mask_uniform_bg: &'a wgpu::BindGroup,
}

struct PedestalParts {
    opaque: Vec<PropDraw>,
    masked: Vec<PropDraw>,
}

/// Holds GPU buffers and real game textures for the squarish 3D cliff pedestal and spring weeds.
pub(crate) struct PedestalGpu {
    parts: PedestalParts,
}

impl PedestalGpu {
    /// Builds the 3D cliff block (`Cliff0A_0.dae`) and 3D spring weeds from `dump_root`.
    ///
    /// Falls back cleanly to the procedural circular pedestal when `Cliff0A_0.dae` is absent.
    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        material_layout: &wgpu::BindGroupLayout,
        dump_root: &Path,
    ) -> Self {
        let textures: PedestalTextures = load_pedestal_textures(dump_root);
        let matte_orm = RgbaSurface::solid_4x4([255, 224, 0, 255]);
        let ctx = PedestalUploadCtx {
            device,
            queue,
            layout: material_layout,
            orm: &matte_orm,
        };

        let mut parts = PedestalParts {
            opaque: Vec::new(),
            masked: Vec::new(),
        };
        let cliff_props: Vec<PedestalPropMesh> = load_pedestal_cliff_props(dump_root, &textures);
        if cliff_props.is_empty() {
            append_fallback_disc(&ctx, dump_root, &textures, &mut parts);
        } else {
            append_prop_meshes(&ctx, cliff_props, &mut parts);
        }
        append_prop_meshes(&ctx, load_pedestal_weed_props(dump_root), &mut parts);
        Self { parts }
    }

    /// Draws the opaque cliff/grass pedestal plus alpha-masked overhang fringe and 3D weeds.
    pub(crate) fn draw<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>, args: PedestalDrawArgs<'a>) {
        pass.set_pipeline(args.pipeline);
        pass.set_bind_group(0, args.opaque_uniform_bg, &[]);
        for part in &self.parts.opaque {
            draw_prop(pass, part);
        }
        if !self.parts.masked.is_empty() {
            pass.set_bind_group(0, args.mask_uniform_bg, &[]);
            for part in &self.parts.masked {
                draw_prop(pass, part);
            }
        }
    }
}

fn append_fallback_disc(
    ctx: &PedestalUploadCtx<'_>,
    dump_root: &Path,
    textures: &PedestalTextures,
    parts: &mut PedestalParts,
) {
    let top = build_grass_top_mesh();
    let side = build_cliff_rim_mesh();
    parts.opaque.push(upload_prop(
        ctx,
        "pedestal_grass_top",
        &top,
        &textures.grass_albedo,
    ));
    parts.opaque.push(upload_prop(
        ctx,
        "pedestal_cliff_side",
        &side,
        &textures.cliff_albedo,
    ));
    if let Some(fringe_alb) = load_cliff_grass_fringe(dump_root, textures.grass_rgb) {
        let fringe = build_grass_fringe_mesh();
        parts.masked.push(upload_prop(
            ctx,
            "pedestal_cliff_fringe",
            &fringe,
            &fringe_alb,
        ));
    }
}

fn append_prop_meshes(
    ctx: &PedestalUploadCtx<'_>,
    props: Vec<PedestalPropMesh>,
    parts: &mut PedestalParts,
) {
    for prop in props {
        let raw = RawPedestalMesh {
            vertices: prop
                .vertices
                .iter()
                .map(|v| GpuVertex {
                    position: v.position,
                    normal: v.normal,
                    uv: v.uv,
                    color: v.color,
                })
                .collect(),
            indices: prop.indices,
        };
        let draw = upload_prop(ctx, &prop.label, &raw, &prop.albedo);
        match prop.alpha {
            AlphaKind::Opaque => parts.opaque.push(draw),
            AlphaKind::Mask | AlphaKind::Blend => parts.masked.push(draw),
        }
    }
}

fn upload_prop(
    ctx: &PedestalUploadCtx<'_>,
    label: &str,
    mesh: &RawPedestalMesh,
    albedo: &RgbaSurface,
) -> PropDraw {
    let mat_bg = create_material_bind_group(
        ctx.device,
        ctx.queue,
        ctx.layout,
        MaterialTexInput {
            albedo,
            orm: ctx.orm,
            wrap_s: wgpu::AddressMode::Repeat,
            wrap_t: wgpu::AddressMode::Repeat,
        },
    );
    PropDraw {
        vbuf: ctx
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents: cast_slice(&mesh.vertices),
                usage: wgpu::BufferUsages::VERTEX,
            }),
        ibuf: ctx
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents: cast_slice(&mesh.indices),
                usage: wgpu::BufferUsages::INDEX,
            }),
        index_count: u32::try_from(mesh.indices.len()).unwrap_or(0),
        mat_bg,
    }
}

fn draw_prop<'a>(pass: &mut wgpu::RenderPass<'a>, part: &'a PropDraw) {
    pass.set_bind_group(1, &part.mat_bg, &[]);
    pass.set_vertex_buffer(0, part.vbuf.slice(..));
    pass.set_index_buffer(part.ibuf.slice(..), wgpu::IndexFormat::Uint32);
    pass.draw_indexed(0..part.index_count, 0, 0..1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_grass_fringe_returns_paired_triangles_for_cliff_edge() {
        let fringe = build_grass_fringe_mesh();
        assert_eq!(fringe.indices.len() % 3, 0);
        assert_ne!(fringe.vertices.len(), 0);
    }
}
