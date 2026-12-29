//! Pure geometry builders for the circular ACNH grass pedestal, cliff rim, and overhang fringe.

use std::f32::consts::TAU;

use crate::gpu::types::GpuVertex;

const SEGMENTS: usize = 48;
const TOP_RADIUS: f32 = 4.8;
const LIP_RADIUS: f32 = 4.96;
const LIP_Y: f32 = -0.18;
const FRINGE_RADIUS: f32 = 5.01;
const FRINGE_BOTTOM_Y: f32 = -0.44;
const BASE_RADIUS: f32 = 4.35;
const BASE_Y: f32 = -1.10;
const GRASS_UV_SCALE: f32 = 4.4;

/// Generated triangle vertex/index pair for a pedestal sub-mesh.
pub(crate) struct RawPedestalMesh {
    pub vertices: Vec<GpuVertex>,
    pub indices: Vec<u32>,
}

/// Builds the circular grass top cap with a softly beveled outer lip flush at `Y = 0`.
#[must_use]
pub(crate) fn build_grass_top_mesh() -> RawPedestalMesh {
    let mut vertices = Vec::with_capacity(1 + (SEGMENTS + 1) * 2);
    let mut indices = Vec::with_capacity(SEGMENTS * 9);
    vertices.push(GpuVertex {
        position: [0.0, 0.0, 0.0],
        normal: [0.0, 1.0, 0.0],
        uv: [0.0, 0.0],
        color: [1.0; 4],
    });
    for i in 0..=SEGMENTS {
        let (sin_a, cos_a) = ring_angle(i).sin_cos();
        vertices.push(GpuVertex {
            position: [cos_a * TOP_RADIUS, 0.0, sin_a * TOP_RADIUS],
            normal: [0.0, 1.0, 0.0],
            uv: [
                cos_a * TOP_RADIUS / GRASS_UV_SCALE,
                sin_a * TOP_RADIUS / GRASS_UV_SCALE,
            ],
            color: [1.0; 4],
        });
        vertices.push(GpuVertex {
            position: [cos_a * LIP_RADIUS, LIP_Y, sin_a * LIP_RADIUS],
            normal: [cos_a * 0.65, 0.76, sin_a * 0.65],
            uv: [
                cos_a * LIP_RADIUS / GRASS_UV_SCALE,
                sin_a * LIP_RADIUS / GRASS_UV_SCALE,
            ],
            color: [1.0; 4],
        });
    }
    for i in 0..SEGMENTS {
        let a = u32::try_from(1 + i * 2).unwrap_or(0);
        let b = a + 2;
        indices.extend_from_slice(&[0, b, a, a, b, a + 1, b, b + 1, a + 1]);
    }
    RawPedestalMesh { vertices, indices }
}

/// Builds the tapered cylindrical cliff wall and closed underside cap.
#[must_use]
pub(crate) fn build_cliff_rim_mesh() -> RawPedestalMesh {
    let mut vertices = Vec::with_capacity((SEGMENTS + 1) * 2 + 1);
    let mut indices = Vec::with_capacity(SEGMENTS * 9);
    for i in 0..=SEGMENTS {
        let (sin_a, cos_a) = ring_angle(i).sin_cos();
        let u = segment_fraction(i) * 5.0;
        vertices.push(GpuVertex {
            position: [cos_a * LIP_RADIUS, LIP_Y, sin_a * LIP_RADIUS],
            normal: [cos_a, -0.22, sin_a],
            uv: [u, 0.0],
            color: [1.0; 4],
        });
        vertices.push(GpuVertex {
            position: [cos_a * BASE_RADIUS, BASE_Y, sin_a * BASE_RADIUS],
            normal: [cos_a, -0.22, sin_a],
            uv: [u, 0.36],
            color: [1.0; 4],
        });
    }
    let bottom_center = u32::try_from(vertices.len()).unwrap_or(0);
    vertices.push(GpuVertex {
        position: [0.0, BASE_Y, 0.0],
        normal: [0.0, -1.0, 0.0],
        uv: [0.5, 0.5],
        color: [1.0; 4],
    });
    for i in 0..SEGMENTS {
        let a = u32::try_from(i * 2).unwrap_or(0);
        let b = a + 2;
        indices.extend_from_slice(&[a, b, a + 1, b, b + 1, a + 1, bottom_center, a + 1, b + 1]);
    }
    RawPedestalMesh { vertices, indices }
}

/// Builds the alpha-masked serrated grass overhang collar wrapping the cliff rim.
#[must_use]
pub(crate) fn build_grass_fringe_mesh() -> RawPedestalMesh {
    let mut vertices = Vec::with_capacity((SEGMENTS + 1) * 2);
    let mut indices = Vec::with_capacity(SEGMENTS * 6);
    for i in 0..=SEGMENTS {
        let (sin_a, cos_a) = ring_angle(i).sin_cos();
        let u = segment_fraction(i) * 3.0;
        vertices.push(GpuVertex {
            position: [cos_a * FRINGE_RADIUS, LIP_Y + 0.02, sin_a * FRINGE_RADIUS],
            normal: [cos_a, 0.15, sin_a],
            uv: [u, 0.0],
            color: [1.0; 4],
        });
        vertices.push(GpuVertex {
            position: [
                cos_a * (FRINGE_RADIUS - 0.10),
                FRINGE_BOTTOM_Y,
                sin_a * (FRINGE_RADIUS - 0.10),
            ],
            normal: [cos_a, -0.1, sin_a],
            uv: [u, 1.0],
            color: [1.0; 4],
        });
    }
    for i in 0..SEGMENTS {
        let a = u32::try_from(i * 2).unwrap_or(0);
        let b = a + 2;
        indices.extend_from_slice(&[a, b, a + 1, b, b + 1, a + 1]);
    }
    RawPedestalMesh { vertices, indices }
}

fn segment_fraction(step: usize) -> f32 {
    f32::from(u16::try_from(step).unwrap_or(0)) / f32::from(u16::try_from(SEGMENTS).unwrap_or(48))
}

fn ring_angle(step: usize) -> f32 {
    segment_fraction(step) * TAU
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pedestal_meshes_keep_top_surface_flush_at_zero_with_valid_indices() {
        let top = build_grass_top_mesh();
        let side = build_cliff_rim_mesh();
        let fringe = build_grass_fringe_mesh();
        assert!((top.vertices[0].position[1] - 0.0).abs() < 1e-5);
        assert!(
            top.indices
                .iter()
                .all(|&idx| (idx as usize) < top.vertices.len())
        );
        assert!(
            side.indices
                .iter()
                .all(|&idx| (idx as usize) < side.vertices.len())
        );
        assert!(
            fringe
                .indices
                .iter()
                .all(|&idx| (idx as usize) < fringe.vertices.len())
        );
    }
}
