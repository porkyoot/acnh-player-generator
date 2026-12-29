//! Data structures and errors for `ACNH2.0` disk scanning, texture processing, and `.glb` I/O.

use std::collections::BTreeMap;

use acnh_collada::{ColladaError, ComposedCharacter};
use acnh_export::{ExportError, PreparedMaterial};
use thiserror::Error;

/// Errors produced during `ACNH2.0` scanning, PNG texture decoding, or file writing.
#[derive(Debug, Error)]
pub enum IoError {
    /// Expected `PlayerBody.dae` was not found inside the chosen dump directory.
    #[error("invalid ACNH2.0 dump root (missing PlayerBody.dae): {0}")]
    MissingPlayerBody(String),
    /// Filesystem read/write failure.
    #[error("filesystem I/O error on `{path}`: {reason}")]
    Disk {
        /// Affected filesystem path.
        path: String,
        /// Operating system error message.
        reason: String,
    },
    /// COLLADA `.dae` parse failure.
    #[error(transparent)]
    Collada(#[from] ColladaError),
    /// Rigged `.glb` encoding failure.
    #[error(transparent)]
    Export(#[from] ExportError),
    /// PNG decoding or encoding failure.
    #[error("image codec error: {0}")]
    Image(String),
    /// Outfit JSON preset serialization error.
    #[error("preset JSON error: {0}")]
    Json(String),
}

/// Raw 8-bit RGBA pixel buffer ready for GPU upload (`wgpu`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbaSurface {
    /// Texture width in pixels.
    pub width: u32,
    /// Texture height in pixels.
    pub height: u32,
    /// Row-major `RGBA8` bytes (`len == width * height * 4`).
    pub rgba: Vec<u8>,
}

impl RgbaSurface {
    /// Creates a solid `4x4` RGBA surface filled with `color`.
    #[must_use]
    pub fn solid_4x4(color: [u8; 4]) -> Self {
        let mut rgba = Vec::with_capacity(64);
        for _ in 0..16 {
            rgba.extend_from_slice(&color);
        }
        Self {
            width: 4,
            height: 4,
            rgba,
        }
    }
}

/// Fully decoded GPU textures and PNG-encoded glTF payload for one character material.
#[derive(Debug, Clone)]
pub struct LoadedMaterial {
    /// Decoded RGBA8 albedo texture (with skin/hair tint, eye mirror, or `_OP` alpha baked).
    pub albedo: RgbaSurface,
    /// Optional tangent-space normal map RGBA8 surface.
    pub normal: Option<RgbaSurface>,
    /// Optional ORM (`R = Occlusion`, `G = Roughness`, `B = Metallic`) RGBA8 surface.
    pub orm: Option<RgbaSurface>,
    /// PNG-encoded payload ready for [`acnh_export::encode_rigged_glb`].
    pub prepared: PreparedMaterial,
}

/// Complete composed rigged character and GPU/export material table.
#[derive(Debug, Clone)]
pub struct LoadedCharacter {
    /// Unified rigged skeleton and sub-meshes.
    pub scene: ComposedCharacter,
    /// Materials keyed by [`acnh_collada::ComposedMesh::material_key`].
    pub materials: BTreeMap<String, LoadedMaterial>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solid_4x4_surface_fills_exact_rgba_byte_length() {
        let surf = RgbaSurface::solid_4x4([12, 34, 56, 255]);
        assert_eq!(surf.width, 4);
        assert_eq!(surf.height, 4);
        assert_eq!(surf.rgba.len(), 64);
        assert_eq!(&surf.rgba[0..4], &[12, 34, 56, 255]);
    }
}
