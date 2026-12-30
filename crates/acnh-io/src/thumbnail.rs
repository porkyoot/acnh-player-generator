//! Downscaled RGBA8 thumbnail loader for asset browser item cards.

use std::path::{Path, PathBuf};

use acnh_core::{AssetKind, CheekStyle, VariantItem};
use image::RgbaImage;
use image::imageops::FilterType;

use crate::material_pack::open_rgba_opt;
use crate::pixel_ops::{
    apply_opacity_mask, composite_over_skin, mirror_left_half_if_right_blank,
    mirror_left_half_unconditionally, synthesize_cheek_blush, tint_multiply,
};
use crate::skin_and_normals::{
    apply_eye_iris_color, blend_expression_with_mix_mask, force_opaque_alpha,
};
use crate::types::{IoError, RgbaSurface};

const PREVIEW_SKIN_RGB: [f32; 3] = [0.98, 0.84, 0.73];
const PREVIEW_HAIR_RGB: [f32; 3] = [0.53, 0.33, 0.21];
const PREVIEW_EYE_RGB: [f32; 3] = [0.16, 0.15, 0.14];

/// Loads a square downscaled RGBA8 thumbnail preview for `variant` in the asset browser.
///
/// # Errors
///
/// Returns [`IoError`] if no previewable PNG exists inside `variant.rel_dir`.
pub fn load_variant_thumbnail(
    dump_root: &Path,
    variant: &VariantItem,
    size_px: u32,
) -> Result<RgbaSurface, IoError> {
    let dir = dump_root.join(&variant.rel_dir);
    let png_path = find_primary_albedo_png(&dir).ok_or_else(|| IoError::Disk {
        path: dir.display().to_string(),
        reason: String::from("no *_Alb*.png found"),
    })?;
    let mut img = image::open(&png_path)
        .map(|i| i.to_rgba8())
        .map_err(|e| IoError::Image(format!("{}: {e}", png_path.display())))?;

    normalize_thumbnail_pixels(&dir, &png_path, &variant.kind, &mut img);
    let fitted = fit_square_thumbnail(&img, size_px);
    Ok(RgbaSurface {
        width: fitted.width(),
        height: fitted.height(),
        rgba: fitted.into_raw(),
    })
}

/// Renders a `48x48` square blush preview thumbnail for `cheek` over `skin_rgb`.
#[must_use]
pub fn load_cheek_thumbnail(
    dump_root: &Path,
    player_body_dir: &str,
    cheek: CheekStyle,
    skin_rgb: [f32; 3],
) -> RgbaSurface {
    let body_dir = dump_root.join(player_body_dir);
    let mask = cheek
        .texture_index()
        .and_then(|idx| open_rgba_opt(&body_dir.join(format!("mCheek_Alb.{idx}.png"))));
    let blush = synthesize_cheek_blush(mask.as_ref(), skin_rgb);
    let fitted = fit_square_thumbnail(&blush, 48);
    RgbaSurface {
        width: fitted.width(),
        height: fitted.height(),
        rgba: fitted.into_raw(),
    }
}

fn normalize_thumbnail_pixels(dir: &Path, png_path: &Path, kind: &AssetKind, img: &mut RgbaImage) {
    match kind {
        AssetKind::EyeTexture => {
            let mut mix = open_rgba_opt(&dir.join("mEye_Mix.0.png"));
            if mirror_left_half_if_right_blank(img)
                && let Some(ref mut m) = mix
            {
                mirror_left_half_unconditionally(m);
            }
            apply_eye_iris_color(img, mix.as_ref(), PREVIEW_EYE_RGB);
            blend_expression_with_mix_mask(img, mix.as_ref(), PREVIEW_SKIN_RGB);
        }
        AssetKind::MouthTexture => {
            let mix = open_rgba_opt(&dir.join("mMouth_Mix.0.png"));
            apply_eye_iris_color(img, mix.as_ref(), PREVIEW_EYE_RGB);
            blend_expression_with_mix_mask(img, mix.as_ref(), PREVIEW_SKIN_RGB);
        }
        AssetKind::SocksTexture => {
            composite_over_skin(img, PREVIEW_SKIN_RGB);
        }
        AssetKind::StandaloneMesh
        | AssetKind::PairedTop { .. }
        | AssetKind::PairedBottom { .. }
        | AssetKind::PairedHandheld { .. } => {
            let is_grey_hair = png_path
                .file_name()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.contains("AlbGry"));
            if is_grey_hair {
                tint_multiply(img, PREVIEW_HAIR_RGB);
            }
            if let Some(op_img) = find_primary_op_png(dir).and_then(|p| open_rgba_opt(&p)) {
                apply_opacity_mask(img, &op_img);
            } else {
                force_opaque_alpha(img);
            }
        }
    }
}

fn fit_square_thumbnail(img: &RgbaImage, size_px: u32) -> RgbaImage {
    let w = img.width().max(1);
    let h = img.height().max(1);
    if w == h {
        return image::imageops::resize(img, size_px, size_px, FilterType::Triangle);
    }
    let max_dim = w.max(h);
    let scaled_w = ((w * size_px) / max_dim).clamp(1, size_px);
    let scaled_h = ((h * size_px) / max_dim).clamp(1, size_px);
    let resized = image::imageops::resize(img, scaled_w, scaled_h, FilterType::Triangle);
    let mut canvas = RgbaImage::from_pixel(size_px, size_px, image::Rgba([244, 239, 226, 255]));
    let off_x = (size_px - scaled_w) / 2;
    let off_y = (size_px - scaled_h) / 2;
    image::imageops::overlay(&mut canvas, &resized, i64::from(off_x), i64::from(off_y));
    canvas
}

pub(crate) fn find_primary_albedo_png(dir: &Path) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    let mut best = None;
    for entry in entries.flatten() {
        let p = entry.path();
        let name = entry.file_name();
        if let Some(s) = name.to_str()
            && s.contains("_Alb")
            && Path::new(s)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
        {
            if s.ends_with(".0.png") || !s.contains(".1") {
                return Some(p);
            }
            best = Some(p);
        }
    }
    best
}

pub(crate) fn find_primary_op_png(dir: &Path) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let p = entry.path();
        if let Some(s) = entry.file_name().to_str()
            && s.ends_with("_OP.png")
        {
            return Some(p);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_variant_thumbnail_errors_on_missing_directory_and_fits_aspect_ratio() {
        let var = VariantItem {
            id: String::from("Missing0"),
            variant_key: String::from("0"),
            rel_dir: String::from("Missing/Missing0.Nin_NX_NVN"),
            dae_file: None,
            kind: AssetKind::StandaloneMesh,
        };
        let res = load_variant_thumbnail(Path::new("/nonexistent"), &var, 64);
        assert!(matches!(res, Err(IoError::Disk { .. })));

        let wide = RgbaImage::from_pixel(64, 32, image::Rgba([200, 100, 50, 255]));
        let sq = fit_square_thumbnail(&wide, 32);
        assert_eq!(sq.dimensions(), (32, 32));
        assert_eq!(sq.get_pixel(16, 16).0, [200, 100, 50, 255]);
    }
}
