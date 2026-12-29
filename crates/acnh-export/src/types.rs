//! Material input descriptors, export summary metrics, and glTF 2.0 encoding errors.

use acnh_collada::WrapMode;
use thiserror::Error;

/// Errors produced when encoding a rigged character into `.glb` binary format.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ExportError {
    /// Character has zero renderable triangles.
    #[error("cannot export character with zero triangles")]
    EmptyScene,
    /// JSON chunk serialization failed.
    #[error("failed to serialize glTF JSON chunk: {0}")]
    JsonSerialize(String),
    /// Buffer or file length exceeded 32-bit GLB chunk limit.
    #[error("GLB binary payload exceeded u32 capacity")]
    SizeOverflow,
}

/// glTF 2.0 material alpha rendering mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AlphaKind {
    /// Fully opaque surface (`OPAQUE`).
    #[default]
    Opaque,
    /// Binary alpha cutout at `0.5` threshold (`MASK`).
    Mask,
    /// Translucent alpha blending (`BLEND`, e.g. glasses lenses).
    Blend,
}

impl AlphaKind {
    /// glTF 2.0 `alphaMode` string constant.
    #[must_use]
    pub const fn gltf_mode(self) -> &'static str {
        match self {
            Self::Opaque => "OPAQUE",
            Self::Mask => "MASK",
            Self::Blend => "BLEND",
        }
    }

    /// Optional `alphaCutoff` scalar for `MASK` materials.
    #[must_use]
    pub const fn cutoff(self) -> Option<f32> {
        match self {
            Self::Mask => Some(0.5),
            Self::Opaque | Self::Blend => None,
        }
    }
}

/// Pre-encoded PNG textures and sampler settings for one material slot.
#[derive(Debug, Clone, Default)]
pub struct PreparedMaterial {
    /// Base color (`sRGB` + baked tint/opacity) PNG bytes.
    pub albedo_png: Vec<u8>,
    /// Optional tangent-space normal map PNG bytes.
    pub normal_png: Option<Vec<u8>>,
    /// Optional glTF ORM PNG bytes (`R = Occlusion`, `G = Roughness`, `B = Metallic`).
    pub orm_png: Option<Vec<u8>>,
    /// Transparency mode.
    pub alpha: AlphaKind,
    /// Horizontal UV wrap mode.
    pub wrap_s: WrapMode,
    /// Vertical UV wrap mode.
    pub wrap_t: WrapMode,
}

/// Encoded `.glb` binary payload and geometry statistics.
#[derive(Debug, Clone)]
pub struct ExportSummary {
    /// Complete self-contained `.glb` file bytes.
    pub glb_bytes: Vec<u8>,
    /// Total exported triangle count.
    pub triangle_count: usize,
    /// Total exported vertex count.
    pub vertex_count: usize,
    /// Total exported skeleton joint count.
    pub joint_count: usize,
}

/// Maps [`WrapMode`] to its glTF 2.0 WebGL sampler enum integer.
#[must_use]
pub const fn gltf_wrap_code(mode: WrapMode) -> u32 {
    match mode {
        WrapMode::Repeat => 10497,
        WrapMode::MirroredRepeat => 33648,
        WrapMode::ClampToEdge => 33071,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alpha_kind_and_wrap_codes_follow_gltf_2_spec() {
        assert_eq!(AlphaKind::Opaque.gltf_mode(), "OPAQUE");
        assert_eq!(AlphaKind::Opaque.cutoff(), None);
        assert_eq!(AlphaKind::Mask.gltf_mode(), "MASK");
        assert_eq!(AlphaKind::Mask.cutoff(), Some(0.5));
        assert_eq!(AlphaKind::Blend.gltf_mode(), "BLEND");
        assert_eq!(gltf_wrap_code(WrapMode::Repeat), 10497);
        assert_eq!(gltf_wrap_code(WrapMode::MirroredRepeat), 33648);
        assert_eq!(gltf_wrap_code(WrapMode::ClampToEdge), 33071);
    }
}
