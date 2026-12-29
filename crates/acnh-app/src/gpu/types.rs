//! GPU vertex, uniform buffer layouts, and procedural ground grid generator.

use acnh_collada::WrapMode;
use bytemuck::{Pod, Zeroable};

use acnh_i18n::I18nError;
use thiserror::Error;

/// Top-level studio startup, headless rendering, and windowing errors.
#[derive(Debug, Error)]
pub(crate) enum AppError {
    /// Failed to load Fluent translation catalogs.
    #[error("i18n initialization error: {0}")]
    I18n(#[from] I18nError),
    /// Disk or PNG I/O error during headless capture.
    #[error(transparent)]
    Io(#[from] acnh_io::IoError),
    /// Failed to create or run the display server event loop.
    #[error("event loop error: {0}")]
    EventLoop(String),
    /// Failed to create the desktop window or `wgpu` surface.
    #[error("GPU window initialization error: {0}")]
    GpuInit(String),
}

/// Interleaved 3D vertex uploaded to `wgpu` vertex buffers.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub struct GpuVertex {
    /// World-space position `[x, y, z]`.
    pub position: [f32; 3],
    /// Unit surface normal `[nx, ny, nz]`.
    pub normal: [f32; 3],
    /// Top-left UV `[u, v]`.
    pub uv: [f32; 2],
    /// Vertex color `[r, g, b, a]`.
    pub color: [f32; 4],
}

impl GpuVertex {
    /// `wgpu` vertex attribute layout matching `shader.wgsl`.
    #[must_use]
    pub const fn layout() -> wgpu::VertexBufferLayout<'static> {
        const ATTRS: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![
            0 => Float32x3,
            1 => Float32x3,
            2 => Float32x2,
            3 => Float32x4,
        ];
        wgpu::VertexBufferLayout {
            array_stride: core::mem::size_of::<Self>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &ATTRS,
        }
    }
}

/// Per-draw scene uniform block matching `Uniforms` in `shader.wgsl`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct SceneUniforms {
    /// Column-major `Projection * View` matrix.
    pub view_proj: [[f32; 4]; 4],
    /// World-space camera eye `[x, y, z, 1.0]`.
    pub camera_pos: [f32; 4],
    /// `[alpha_cutoff, is_unlit_grid, 0.0, 0.0]`.
    pub params: [f32; 4],
}

/// Maps COLLADA [`WrapMode`] to [`wgpu::AddressMode`].
#[must_use]
pub const fn to_wgpu_wrap(mode: WrapMode) -> wgpu::AddressMode {
    match mode {
        WrapMode::Repeat => wgpu::AddressMode::Repeat,
        WrapMode::MirroredRepeat => wgpu::AddressMode::MirrorRepeat,
        WrapMode::ClampToEdge => wgpu::AddressMode::ClampToEdge,
    }
}

/// Generates a square XZ ground grid (`Y = 0`) of `LineList` vertex pairs.
#[cfg(test)]
#[must_use]
fn build_ground_grid(half_extent: i32, step: f32, color: [f32; 4]) -> Vec<GpuVertex> {
    let mut verts = Vec::new();
    let max = f32::from(i16::try_from(half_extent).unwrap_or(10)) * step;
    for i in -half_extent..=half_extent {
        let coord = f32::from(i16::try_from(i).unwrap_or(0)) * step;
        let push_line = |a: [f32; 3], b: [f32; 3], out: &mut Vec<GpuVertex>| {
            out.push(GpuVertex {
                position: a,
                normal: [0.0, 1.0, 0.0],
                uv: [0.0; 2],
                color,
            });
            out.push(GpuVertex {
                position: b,
                normal: [0.0, 1.0, 0.0],
                uv: [0.0; 2],
                color,
            });
        };
        push_line([coord, 0.0, -max], [coord, 0.0, max], &mut verts);
        push_line([-max, 0.0, coord], [max, 0.0, coord], &mut verts);
    }
    verts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_vertex_and_ground_grid_builder_produce_aligned_geometry() {
        let grid = build_ground_grid(2, 2.0, [0.5, 0.5, 0.5, 1.0]);
        // 5 lines along X + 5 lines along Z = 10 lines = 20 vertices
        assert_eq!(grid.len(), 20);
        assert_eq!(to_wgpu_wrap(WrapMode::Repeat), wgpu::AddressMode::Repeat);
        assert_eq!(
            to_wgpu_wrap(WrapMode::MirroredRepeat),
            wgpu::AddressMode::MirrorRepeat
        );
        assert_eq!(
            to_wgpu_wrap(WrapMode::ClampToEdge),
            wgpu::AddressMode::ClampToEdge
        );
    }
}
