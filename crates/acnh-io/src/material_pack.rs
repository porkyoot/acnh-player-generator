//! Leaf material-packing types and PNG/ORM encoder shared by body and wearable loaders.

use std::collections::BTreeMap;
use std::path::Path;

use acnh_collada::ComposedMesh;
use acnh_core::{CatalogIndex, OutfitState};
use acnh_export::{AlphaKind, PreparedMaterial};
use image::RgbaImage;

use crate::pixel_ops::{encode_surface_and_png, pack_orm_from_mix};
use crate::skin_and_normals::reconstruct_bc5_normal_z;
use crate::types::{IoError, LoadedMaterial};

/// Context for resolving textures across `PlayerBody` and equipped slot overrides.
pub struct TextureLookup<'a> {
    /// Root `ACNH2.0` directory.
    pub dump_root: &'a Path,
    /// Indexed catalog.
    pub catalog: &'a CatalogIndex,
    /// Current character & outfit state.
    pub outfit: &'a OutfitState,
    /// Map of `slot_prefix` (e.g. `"tops"`, `"hair"`) -> relative `.Nin_NX_NVN` texture directory.
    pub slot_tex_dirs: BTreeMap<String, String>,
    /// Optional fallback base `.dae` directory per slot when override dirs omit shared materials.
    pub slot_fallback_dirs: BTreeMap<String, String>,
}

#[derive(Clone, Copy)]
pub(crate) struct MaterialMaps<'a> {
    pub albedo: &'a RgbaImage,
    pub normal: Option<&'a RgbaImage>,
    pub mix: Option<&'a RgbaImage>,
    pub alpha: AlphaKind,
}

pub(crate) fn pack_loaded_material(
    maps: MaterialMaps<'_>,
    mesh: &ComposedMesh,
) -> Result<LoadedMaterial, IoError> {
    let (albedo_surf, albedo_png) = encode_surface_and_png(maps.albedo)?;
    let (normal_surf, normal_png) = match maps.normal {
        Some(n) => {
            let gltf_nrm = reconstruct_bc5_normal_z(n);
            let (s, p) = encode_surface_and_png(&gltf_nrm)?;
            (Some(s), Some(p))
        }
        None => (None, None),
    };
    let (orm_surf, orm_png) = match maps.mix {
        Some(m) => {
            let orm_img = pack_orm_from_mix(m);
            let (s, p) = encode_surface_and_png(&orm_img)?;
            (Some(s), Some(p))
        }
        None => (None, None),
    };
    Ok(LoadedMaterial {
        albedo: albedo_surf,
        normal: normal_surf,
        orm: orm_surf,
        prepared: PreparedMaterial {
            albedo_png,
            normal_png,
            orm_png,
            alpha: maps.alpha,
            wrap_s: mesh.channel.wrap_s,
            wrap_t: mesh.channel.wrap_t,
        },
    })
}

pub(crate) fn open_rgba_opt(path: &Path) -> Option<RgbaImage> {
    if !path.is_file() {
        return None;
    }
    image::open(path).ok().map(|img| img.to_rgba8())
}

#[cfg(test)]
mod tests {
    use super::*;
    use acnh_collada::MaterialChannel;
    use image::Rgba;

    #[test]
    fn pack_loaded_material_encodes_albedo_and_handles_missing_file() -> Result<(), IoError> {
        assert!(open_rgba_opt(Path::new("/nonexistent/file.png")).is_none());
        let img = RgbaImage::from_pixel(2, 2, Rgba([100, 150, 200, 255]));
        let mesh = ComposedMesh {
            name: String::from("test"),
            material_key: String::from("cap::mCap"),
            channel: MaterialChannel::default(),
            vertices: vec![],
            indices: vec![],
        };
        let packed = pack_loaded_material(
            MaterialMaps {
                albedo: &img,
                normal: None,
                mix: None,
                alpha: AlphaKind::Opaque,
            },
            &mesh,
        )?;
        assert_eq!(packed.albedo.width, 2);
        Ok(())
    }
}
