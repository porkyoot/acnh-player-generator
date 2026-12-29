//! Core parsed COLLADA 1.4.1 and unified rigged scene types.

use std::collections::BTreeMap;

use glam::Mat4;
use thiserror::Error;

/// Errors returned while parsing a COLLADA `.dae` document.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ColladaError {
    /// XML syntax error reported by `roxmltree`.
    #[error("COLLADA XML parse error: {0}")]
    XmlParse(String),
    /// Malformed floating-point scalar inside a `<float_array>` or `<matrix>`.
    #[error("invalid float literal in COLLADA array")]
    InvalidFloat,
    /// Malformed unsigned integer inside `<vcount>`, `<v>`, or `<p>`.
    #[error("invalid integer literal in COLLADA index array")]
    InvalidInt,
    /// Matrix float count is not a multiple of 16.
    #[error("expected 16 floats for 4x4 matrix, got {0}")]
    MatrixLength(usize),
}

/// Texture sampler UV address wrap mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WrapMode {
    /// Tile texture (`WRAP` / glTF `REPEAT`).
    #[default]
    Repeat,
    /// Mirror texture every integer boundary (`MIRROR` / glTF `MIRRORED_REPEAT`).
    MirroredRepeat,
    /// Clamp UVs to `[0, 1]` (`CLAMP` / glTF `CLAMP_TO_EDGE`).
    ClampToEdge,
}

impl WrapMode {
    /// Parses a COLLADA `<wrap_s>` or `<wrap_t>` token.
    #[must_use]
    pub fn from_collada(token: &str) -> Self {
        match token.trim() {
            "MIRROR" => Self::MirroredRepeat,
            "CLAMP" | "BORDER" => Self::ClampToEdge,
            _ => Self::Repeat,
        }
    }
}

/// Image filenames and wrap modes referenced by a COLLADA material.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MaterialChannel {
    /// Albedo/diffuse PNG filename (`*_Alb.png` or `*_AlbGry.png`).
    pub diffuse_image: Option<String>,
    /// Tangent-space normal map PNG filename (`*_Nrm.png`).
    pub normal_image: Option<String>,
    /// Packed PBR mix map PNG filename (`*_Mix.png`).
    pub mix_image: Option<String>,
    /// Horizontal (`S` / `U`) sampler wrap mode.
    pub wrap_s: WrapMode,
    /// Vertical (`T` / `V`) sampler wrap mode.
    pub wrap_t: WrapMode,
}

/// Interleaved rigged 3D vertex ready for `wgpu` rendering and glTF 2.0 export.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vertex {
    /// 3D position `[x, y, z]`.
    pub position: [f32; 3],
    /// Unit normal `[nx, ny, nz]`.
    pub normal: [f32; 3],
    /// glTF/top-left texture coordinates `[u, v]` (`v = 1.0 - t_collada`).
    pub uv: [f32; 2],
    /// Vertex color multiplier `[r, g, b, a]` (defaults to `[1.0; 4]`).
    pub color: [f32; 4],
    /// Up to 4 skeleton joint indices (`JOINTS_0`).
    pub joints: [u16; 4],
    /// Normalized skinning weights summing to `1.0` (`WEIGHTS_0`).
    pub weights: [f32; 4],
}

/// A single bone inside a skeleton hierarchy.
#[derive(Debug, Clone, PartialEq)]
pub struct JointNode {
    /// Canonical joint name (`sid` / `name`, e.g. `Head`, `Spine_1`).
    pub name: String,
    /// Parent index in the skeleton `joints` slice (`None` for root).
    pub parent: Option<usize>,
    /// Parent-relative bind transform.
    pub local_matrix: Mat4,
    /// Character-space bind transform.
    pub world_matrix: Mat4,
    /// Inverse bind matrix (`IBM`) used for skinning.
    pub inv_bind_matrix: Mat4,
}

/// Triangle sub-mesh extracted from a COLLADA `<geometry>`.
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedSubMesh {
    /// Geometry name (e.g. `Body__mSkin`, `Nose00__mNose`).
    pub name: String,
    /// Bound material symbol/ID (e.g. `mSkin`).
    pub material_name: String,
    /// Indexed vertices with skinning attributes.
    pub vertices: Vec<Vertex>,
    /// Triangle index buffer (`len % 3 == 0`).
    pub indices: Vec<u32>,
}

/// Complete parsed representation of a single `.dae` file.
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedDae {
    /// Skeleton joint tree in topological parent-before-child order.
    pub joints: Vec<JointNode>,
    /// Materials keyed by material ID.
    pub materials: BTreeMap<String, MaterialChannel>,
    /// Extracted triangle sub-meshes.
    pub meshes: Vec<ParsedSubMesh>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_mode_from_collada_maps_tokens_accurately() {
        assert_eq!(WrapMode::from_collada("MIRROR"), WrapMode::MirroredRepeat);
        assert_eq!(WrapMode::from_collada("CLAMP"), WrapMode::ClampToEdge);
        assert_eq!(WrapMode::from_collada("BORDER"), WrapMode::ClampToEdge);
        assert_eq!(WrapMode::from_collada("WRAP"), WrapMode::Repeat);
        assert_eq!(WrapMode::from_collada("UNKNOWN"), WrapMode::Repeat);
    }
}
