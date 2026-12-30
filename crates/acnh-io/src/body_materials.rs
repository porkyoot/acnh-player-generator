//! `PlayerBody.dae` sub-material loaders (`mSkin`, `mEye`, `mMouth`, `mCheek`, `mNose`, `mSocks`).

use std::path::{Path, PathBuf};

use acnh_collada::ComposedMesh;
use acnh_core::{FaceConfig, WardrobeSlot};
use acnh_export::AlphaKind;
use image::{Rgba, RgbaImage};

use crate::material_pack::{MaterialMaps, TextureLookup, open_rgba_opt, pack_loaded_material};
use crate::pixel_ops::{
    composite_over_skin, mirror_left_half_if_right_blank, mirror_left_half_unconditionally,
    synthesize_cheek_blush, tint_multiply,
};
use crate::skin_and_normals::{
    apply_eye_iris_color, blend_expression_with_mix_mask, force_opaque_alpha,
    tint_skin_with_mix_mask,
};
use crate::types::{IoError, LoadedMaterial};

#[derive(Clone, Copy)]
enum ExprRegion {
    Eye,
    Mouth,
}

pub(crate) fn load_body_material(
    mat_name: &str,
    mesh: &ComposedMesh,
    lookup: &TextureLookup<'_>,
) -> Result<LoadedMaterial, IoError> {
    let body_dir = lookup.dump_root.join(&lookup.catalog.player_body_dir);
    let face = &lookup.outfit.face;

    match mat_name {
        "mCheek" => load_cheek(&body_dir, face, mesh),
        "mEye" => load_expression(&body_dir, lookup, ExprRegion::Eye, mesh),
        "mMouth" => load_expression(&body_dir, lookup, ExprRegion::Mouth, mesh),
        "mSocks" => load_socks(&body_dir, lookup, mesh),
        "mNose" => load_nose(&body_dir, face, mesh),
        _ => load_skin(&body_dir, face, mesh),
    }
}

fn load_cheek(
    body_dir: &Path,
    face: &FaceConfig,
    mesh: &ComposedMesh,
) -> Result<LoadedMaterial, IoError> {
    let mask = face
        .cheek
        .texture_index()
        .and_then(|idx| open_rgba_opt(&body_dir.join(format!("mCheek_Alb.{idx}.png"))));
    let albedo = synthesize_cheek_blush(mask.as_ref(), face.skin_rgb);
    let nrm = open_rgba_opt(&body_dir.join("mCheek_Nrm.0.png"));
    let mix = open_rgba_opt(&body_dir.join("mCheek_Mix.0.png"));
    pack_loaded_material(
        MaterialMaps {
            albedo: &albedo,
            normal: nrm.as_ref(),
            mix: mix.as_ref(),
            alpha: AlphaKind::Opaque,
        },
        mesh,
    )
}

struct ExprLookup<'a> {
    variant_id: &'a str,
    prefix: &'static str,
    frame: u8,
}

fn load_expression(
    body_dir: &Path,
    lookup: &TextureLookup<'_>,
    region: ExprRegion,
    mesh: &ComposedMesh,
) -> Result<LoadedMaterial, IoError> {
    let face = &lookup.outfit.face;
    let expr = match region {
        ExprRegion::Eye => ExprLookup {
            variant_id: &face.eye_id,
            prefix: "mEye",
            frame: face.eye_frame,
        },
        ExprRegion::Mouth => ExprLookup {
            variant_id: &face.mouth_id,
            prefix: "mMouth",
            frame: face.mouth_frame,
        },
    };
    let dir =
        resolve_variant_dir(lookup, expr.variant_id).unwrap_or_else(|| body_dir.to_path_buf());
    let alb_prefix = format!("{}_Alb", expr.prefix);
    let mut img = open_indexed_or_zero(&dir, &alb_prefix, expr.frame, face.skin_rgb);
    let nrm = open_indexed_opt(&dir, &format!("{}_Nrm", expr.prefix), expr.frame);
    let mut mix = open_indexed_opt(&dir, &format!("{}_Mix", expr.prefix), expr.frame);
    if matches!(region, ExprRegion::Eye) {
        if mirror_left_half_if_right_blank(&mut img)
            && let Some(ref mut mix_img) = mix
        {
            mirror_left_half_unconditionally(mix_img);
        }
        apply_eye_iris_color(&mut img, mix.as_ref(), face.eye_rgb);
    }
    blend_expression_with_mix_mask(&mut img, mix.as_ref(), face.skin_rgb);
    pack_loaded_material(
        MaterialMaps {
            albedo: &img,
            normal: nrm.as_ref(),
            mix: mix.as_ref(),
            alpha: AlphaKind::Opaque,
        },
        mesh,
    )
}

fn load_socks(
    body_dir: &Path,
    lookup: &TextureLookup<'_>,
    mesh: &ComposedMesh,
) -> Result<LoadedMaterial, IoError> {
    let face = &lookup.outfit.face;
    let sdir = active_socks_dir(lookup);
    let mut img = if let Some(ref d) = sdir
        && let Some(mut loaded) = open_rgba_opt(&d.join("mSocks_Alb.png"))
    {
        composite_over_skin(&mut loaded, face.skin_rgb);
        loaded
    } else {
        let mut bare =
            open_rgba_opt(&body_dir.join("mSocks_AlbOry.png")).unwrap_or_else(|| solid_skin(face));
        tint_multiply(&mut bare, face.skin_rgb);
        force_opaque_alpha(&mut bare);
        bare
    };
    force_opaque_alpha(&mut img);
    let nrm = sdir
        .as_ref()
        .and_then(|d| open_rgba_opt(&d.join("mSocks_Nrm.png")));
    let mix = sdir
        .as_ref()
        .and_then(|d| open_rgba_opt(&d.join("mSocks_Mix.png")));
    pack_loaded_material(
        MaterialMaps {
            albedo: &img,
            normal: nrm.as_ref(),
            mix: mix.as_ref(),
            alpha: AlphaKind::Opaque,
        },
        mesh,
    )
}

fn load_nose(
    body_dir: &Path,
    face: &FaceConfig,
    mesh: &ComposedMesh,
) -> Result<LoadedMaterial, IoError> {
    let mut img =
        open_rgba_opt(&body_dir.join("mNose_Alb.png")).unwrap_or_else(|| solid_skin(face));
    tint_multiply(&mut img, face.skin_rgb.map(|c| 0.30 + 0.70 * c));
    force_opaque_alpha(&mut img);
    let nrm = open_rgba_opt(&body_dir.join("mNose_Nrm.png"));
    let mix = open_rgba_opt(&body_dir.join("mNose_Mix.png"));
    pack_loaded_material(
        MaterialMaps {
            albedo: &img,
            normal: nrm.as_ref(),
            mix: mix.as_ref(),
            alpha: AlphaKind::Opaque,
        },
        mesh,
    )
}

fn load_skin(
    body_dir: &Path,
    face: &FaceConfig,
    mesh: &ComposedMesh,
) -> Result<LoadedMaterial, IoError> {
    let mut img =
        open_rgba_opt(&body_dir.join("mSkin_Alb.png")).unwrap_or_else(|| solid_skin(face));
    let nrm = open_rgba_opt(&body_dir.join("mSkin_Nrm.png"));
    let mix = open_rgba_opt(&body_dir.join("mSkin_Mix.png"));
    tint_skin_with_mix_mask(&mut img, mix.as_ref(), face.skin_rgb);
    pack_loaded_material(
        MaterialMaps {
            albedo: &img,
            normal: nrm.as_ref(),
            mix: mix.as_ref(),
            alpha: AlphaKind::Opaque,
        },
        mesh,
    )
}

fn resolve_variant_dir(lookup: &TextureLookup<'_>, variant_id: &str) -> Option<PathBuf> {
    let (_, var) = lookup.catalog.find_variant(variant_id)?;
    Some(lookup.dump_root.join(&var.rel_dir))
}

fn active_socks_dir(lookup: &TextureLookup<'_>) -> Option<PathBuf> {
    if !lookup
        .outfit
        .is_slot_effective(WardrobeSlot::Socks, lookup.catalog)
    {
        return None;
    }
    let slot = lookup.outfit.slots.get(&WardrobeSlot::Socks)?;
    resolve_variant_dir(lookup, &slot.variant_id)
}

fn open_indexed_or_zero(dir: &Path, prefix: &str, frame: u8, skin_rgb: [f32; 3]) -> RgbaImage {
    open_indexed_opt(dir, prefix, frame)
        .unwrap_or_else(|| RgbaImage::from_pixel(4, 4, skin_pixel(skin_rgb)))
}

fn open_indexed_opt(dir: &Path, prefix: &str, frame: u8) -> Option<RgbaImage> {
    open_rgba_opt(&dir.join(format!("{prefix}.{frame}.png")))
        .or_else(|| open_rgba_opt(&dir.join(format!("{prefix}.0.png"))))
}

fn solid_skin(face: &FaceConfig) -> RgbaImage {
    RgbaImage::from_pixel(4, 4, skin_pixel(face.skin_rgb))
}

fn skin_pixel(rgb: [f32; 3]) -> Rgba<u8> {
    let to_b = |v: f32| {
        let s = (v.clamp(0.0, 1.0) * 255.0) + 0.5;
        let mut b = 0_u8;
        while b < 255 && f32::from(b + 1) <= s {
            b += 1;
        }
        b
    };
    Rgba([to_b(rgb[0]), to_b(rgb[1]), to_b(rgb[2]), 255])
}

#[cfg(test)]
mod tests {
    use super::*;
    use acnh_collada::MaterialChannel;
    use acnh_core::{CatalogIndex, OutfitState};
    use std::collections::BTreeMap;

    #[test]
    fn load_body_material_falls_back_gracefully_to_solid_skin_when_files_absent()
    -> Result<(), IoError> {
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
            name: String::from("Body__mSkin"),
            material_key: String::from("body::mSkin"),
            channel: MaterialChannel::default(),
            vertices: vec![],
            indices: vec![],
        };
        let loaded = load_body_material("mSkin", &mesh, &lookup)?;
        assert_eq!(loaded.albedo.width, 4);
        assert_ne!(loaded.prepared.albedo_png.len(), 0);
        Ok(())
    }
}
