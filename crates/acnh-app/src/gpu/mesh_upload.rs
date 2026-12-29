//! Uploads composed character meshes and materials into sorted `wgpu` draw batches.

use std::collections::BTreeMap;

use acnh_collada::{compute_skin_matrices, skin_vertex};
use acnh_export::AlphaKind;
use acnh_io::{LoadedCharacter, RgbaSurface};
use bytemuck::cast_slice;
use wgpu::util::DeviceExt;

use crate::gpu::resources::{MaterialTexInput, create_material_bind_group};
use crate::gpu::types::{GpuVertex, to_wgpu_wrap};

pub(crate) struct GpuMeshDraw {
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub index_count: u32,
    pub material_bind: wgpu::BindGroup,
    pub alpha: AlphaKind,
}

pub(crate) struct MeshUploadCtx<'a> {
    pub device: &'a wgpu::Device,
    pub queue: &'a wgpu::Queue,
    pub material_layout: &'a wgpu::BindGroupLayout,
    pub fallback_mat_bg: &'a wgpu::BindGroup,
}

pub(crate) fn upload_character_draws(
    ctx: &MeshUploadCtx<'_>,
    loaded: &LoadedCharacter,
) -> Vec<GpuMeshDraw> {
    let mat_groups = build_material_groups(ctx, loaded);
    let skin_mats = compute_skin_matrices(&loaded.scene.joints);
    let mut draws = Vec::with_capacity(loaded.scene.meshes.len());
    for mesh in &loaded.scene.meshes {
        if mesh.vertices.is_empty() || mesh.indices.len() < 3 {
            continue;
        }
        draws.push(upload_single_mesh(ctx, mesh, &skin_mats, &mat_groups));
    }
    draws.sort_by_key(|d| alpha_draw_order(d.alpha));
    draws
}

fn upload_single_mesh(
    ctx: &MeshUploadCtx<'_>,
    mesh: &acnh_collada::ComposedMesh,
    skin_mats: &[glam::Mat4],
    mat_groups: &BTreeMap<String, (wgpu::BindGroup, AlphaKind)>,
) -> GpuMeshDraw {
    let gpu_verts: Vec<GpuVertex> = mesh
        .vertices
        .iter()
        .map(|v| {
            let (position, normal) = skin_vertex(v, skin_mats);
            GpuVertex {
                position,
                normal,
                uv: v.uv,
                color: v.color,
            }
        })
        .collect();
    let vbuf = ctx
        .device
        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(&mesh.name),
            contents: cast_slice(&gpu_verts),
            usage: wgpu::BufferUsages::VERTEX,
        });
    let ibuf = ctx
        .device
        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(&mesh.name),
            contents: cast_slice(&mesh.indices),
            usage: wgpu::BufferUsages::INDEX,
        });
    let (bg, alpha) = mat_groups.get(&mesh.material_key).map_or_else(
        || (ctx.fallback_mat_bg.clone(), AlphaKind::Opaque),
        |(b, a)| (b.clone(), *a),
    );
    GpuMeshDraw {
        vertex_buffer: vbuf,
        index_buffer: ibuf,
        index_count: u32::try_from(mesh.indices.len()).unwrap_or(0),
        material_bind: bg,
        alpha,
    }
}

fn build_material_groups(
    ctx: &MeshUploadCtx<'_>,
    loaded: &LoadedCharacter,
) -> BTreeMap<String, (wgpu::BindGroup, AlphaKind)> {
    let default_orm = RgbaSurface::solid_4x4([255, 210, 0, 255]);
    let mut groups = BTreeMap::new();
    for (key, mat) in &loaded.materials {
        let orm = mat.orm.as_ref().unwrap_or(&default_orm);
        let bg = create_material_bind_group(
            ctx.device,
            ctx.queue,
            ctx.material_layout,
            MaterialTexInput {
                albedo: &mat.albedo,
                orm,
                wrap_s: to_wgpu_wrap(mat.prepared.wrap_s),
                wrap_t: to_wgpu_wrap(mat.prepared.wrap_t),
            },
        );
        groups.insert(key.clone(), (bg, mat.prepared.alpha));
    }
    groups
}

const fn alpha_draw_order(alpha: AlphaKind) -> u8 {
    match alpha {
        AlphaKind::Opaque => 0,
        AlphaKind::Mask => 1,
        AlphaKind::Blend => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alpha_draw_order_places_opaque_before_masked_and_blended() {
        assert!(alpha_draw_order(AlphaKind::Opaque) < alpha_draw_order(AlphaKind::Mask));
        assert!(alpha_draw_order(AlphaKind::Mask) < alpha_draw_order(AlphaKind::Blend));
    }
}
