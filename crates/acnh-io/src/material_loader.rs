//! Wearable material texture resolver.

use std::path::{Path, PathBuf};

use acnh_collada::ComposedMesh;
use acnh_core::FaceConfig;
use acnh_export::AlphaKind;
use image::{Rgba, RgbaImage};

use crate::body_materials::load_body_material;
use crate::material_pack::{MaterialMaps, open_rgba_opt, pack_loaded_material};
use crate::pixel_ops::{apply_opacity_mask, composite_over_skin, tint_multiply};
use crate::skin_and_normals::force_opaque_alpha;
use crate::types::{IoError, LoadedMaterial};

pub use crate::material_pack::TextureLookup;

/// Loads and processes all PNG textures for `mesh` into a GPU- and glTF-ready [`LoadedMaterial`].
///
/// # Errors
///
/// Returns [`IoError`] if PNG encoding fails.
pub fn load_mesh_material(
    mesh: &ComposedMesh,
    lookup: &TextureLookup<'_>,
) -> Result<LoadedMaterial, IoError> {
    let mut parts = mesh.material_key.splitn(2, "::");
    let slot_prefix = parts.next().unwrap_or("body");
    let mat_name = parts.next().unwrap_or("default");

    if slot_prefix == "body" {
        return load_body_material(mat_name, mesh, lookup);
    }

    let rel_dir = lookup
        .slot_tex_dirs
        .get(slot_prefix)
        .map_or(lookup.catalog.player_body_dir.as_str(), String::as_str);
    let primary = lookup.dump_root.join(rel_dir);
    let fallback = lookup
        .slot_fallback_dirs
        .get(slot_prefix)
        .map(|rel| lookup.dump_root.join(rel));
    let dirs = TexSearchDirs {
        primary: &primary,
        fallback: fallback.as_deref(),
    };
    load_wearable_material(mat_name, mesh, dirs, &lookup.outfit.face)
}

#[derive(Clone, Copy)]
struct TexSearchDirs<'a> {
    primary: &'a Path,
    fallback: Option<&'a Path>,
}

fn load_wearable_material(
    mat_name: &str,
    mesh: &ComposedMesh,
    dirs: TexSearchDirs<'_>,
    face: &FaceConfig,
) -> Result<LoadedMaterial, IoError> {
    let alb_pref = mesh.channel.diffuse_image.as_deref().unwrap_or("");
    let alb_path = resolve_in_dirs(dirs, alb_pref, mat_name, &["_Alb.png", "_AlbGry.png"]);
    let mut albedo = alb_path
        .as_ref()
        .and_then(|p| open_rgba_opt(p))
        .unwrap_or_else(|| RgbaImage::from_pixel(4, 4, Rgba([220, 220, 220, 255])));

    if is_hair_grey_texture(alb_path.as_deref(), mat_name) {
        tint_multiply(&mut albedo, face.hair_rgb);
    }
    if mat_name == "mHairSkin" {
        composite_over_skin(&mut albedo, face.skin_rgb);
    }

    let alpha = apply_optional_op_mask(dirs, mat_name, &mut albedo);
    let nrm = resolve_in_dirs(
        dirs,
        mesh.channel.normal_image.as_deref().unwrap_or(""),
        mat_name,
        &["_Nrm.png"],
    )
    .and_then(|p| open_rgba_opt(&p));
    let mix = resolve_in_dirs(
        dirs,
        mesh.channel.mix_image.as_deref().unwrap_or(""),
        mat_name,
        &["_Mix.png"],
    )
    .and_then(|p| open_rgba_opt(&p));

    pack_loaded_material(
        MaterialMaps {
            albedo: &albedo,
            normal: nrm.as_ref(),
            mix: mix.as_ref(),
            alpha,
        },
        mesh,
    )
}

fn is_hair_grey_texture(path: Option<&Path>, mat_name: &str) -> bool {
    mat_name == "mHair"
        || path
            .and_then(Path::file_name)
            .and_then(|s| s.to_str())
            .is_some_and(|s| s.contains("AlbGry"))
}

fn apply_optional_op_mask(
    dirs: TexSearchDirs<'_>,
    mat_name: &str,
    albedo: &mut RgbaImage,
) -> AlphaKind {
    let op_path = resolve_in_dirs(dirs, "", mat_name, &["_OP.png"]);
    if let Some(op_img) = op_path.and_then(|p| open_rgba_opt(&p)) {
        apply_opacity_mask(albedo, &op_img);
        if mat_name.contains("Alpha") {
            AlphaKind::Blend
        } else {
            AlphaKind::Mask
        }
    } else {
        force_opaque_alpha(albedo);
        AlphaKind::Opaque
    }
}

fn resolve_in_dirs(
    dirs: TexSearchDirs<'_>,
    preferred: &str,
    mat_name: &str,
    suffixes: &[&str],
) -> Option<PathBuf> {
    resolve_channel_file(dirs.primary, preferred, mat_name, suffixes).or_else(|| {
        dirs.fallback
            .and_then(|fb| resolve_channel_file(fb, preferred, mat_name, suffixes))
    })
}

fn resolve_channel_file(
    tex_dir: &Path,
    preferred: &str,
    mat_name: &str,
    suffixes: &[&str],
) -> Option<PathBuf> {
    if !preferred.is_empty() {
        let p = tex_dir.join(preferred);
        if p.is_file() {
            return Some(p);
        }
    }
    let short_mat = mat_name
        .rfind("_m")
        .map(|idx| &mat_name[idx + 1..])
        .filter(|s| s.len() > 1);
    for candidate_mat in [Some(mat_name), short_mat].into_iter().flatten() {
        for suf in suffixes {
            let cand = tex_dir.join(format!("{candidate_mat}{suf}"));
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use acnh_collada::MaterialChannel;
    use acnh_core::{CatalogIndex, OutfitState};
    use std::collections::BTreeMap;

    #[test]
    fn load_mesh_material_handles_wearable_fallback_and_hair_flag() -> Result<(), IoError> {
        assert!(is_hair_grey_texture(
            Some(Path::new("mHair_AlbGry.png")),
            "mOther"
        ));
        assert!(!is_hair_grey_texture(
            Some(Path::new("mCap_Alb.png")),
            "mCap"
        ));

        let catalog = CatalogIndex::default();
        let outfit = OutfitState::default();
        let lookup = TextureLookup {
            dump_root: Path::new("/nonexistent"),
            catalog: &catalog,
            outfit: &outfit,
            slot_tex_dirs: BTreeMap::new(),
            slot_fallback_dirs: BTreeMap::new(),
        };
        let mesh = ComposedMesh {
            name: String::from("cap_Hat"),
            material_key: String::from("cap::mCap"),
            channel: MaterialChannel::default(),
            vertices: vec![],
            indices: vec![],
        };
        let mat = load_mesh_material(&mesh, &lookup)?;
        assert_eq!(mat.albedo.width, 4);
        Ok(())
    }
}
