//! ACNH `Mix.R` skin-mask blenders, BC5 `Z`-normal reconstructor, and sheen-alpha normalizer.

use image::{Rgba, RgbaImage};

use crate::pixel_ops::{composite_over_skin, float_to_u8, match_dimensions, tint_multiply};

/// Forces every pixel's alpha channel to `255` (clears ACNH fabric sheen stored in `_Alb.png` alpha).
pub fn force_opaque_alpha(img: &mut RgbaImage) {
    for px in img.pixels_mut() {
        px.0[3] = 255;
    }
}

/// Tints `mSkin_Alb` by `skin_rgb` where `mSkin_Mix.R` indicates skin (`1.0`), preserving grey underwear (`0.0`).
pub fn tint_skin_with_mix_mask(
    albedo: &mut RgbaImage,
    mix_opt: Option<&RgbaImage>,
    skin_rgb: [f32; 3],
) {
    let Some(mix_raw) = mix_opt else {
        tint_multiply(albedo, skin_rgb);
        force_opaque_alpha(albedo);
        return;
    };
    let mix = match_dimensions(mix_raw, albedo.width(), albedo.height());
    for y in 0..albedo.height() {
        for x in 0..albedo.width() {
            let mask = f32::from(mix.get_pixel(x, y).0[0]) / 255.0;
            let inv = 1.0 - mask;
            let px = albedo.get_pixel_mut(x, y);
            let ar = f32::from(px.0[0]) / 255.0;
            let ag = f32::from(px.0[1]) / 255.0;
            let ab = f32::from(px.0[2]) / 255.0;
            let r = ar * inv + (ar * skin_rgb[0]) * mask;
            let g = ag * inv + (ag * skin_rgb[1]) * mask;
            let b = ab * inv + (ab * skin_rgb[2]) * mask;
            *px = Rgba([float_to_u8(r), float_to_u8(g), float_to_u8(b), 255]);
        }
    }
}

const EYE_HIGHLIGHT_RGB: [f32; 3] = [0.98, 0.98, 0.96];
const MIX_HIGHLIGHT_FLOOR: f32 = 0.12;
const MIX_HIGHLIGHT_SPAN: f32 = 0.76;

/// Applies `eye_rgb` to the iris/pupil mask in `mEye_Alb`'s alpha channel and lifts
/// `mEye_Mix.B` catchlight regions (`PlayerEye06`/`07`/`20`/`21`) to bright almost-white.
///
/// In ACNH `mEye_Alb.*.png`, alpha `0` leaves sclera/lashes untouched, high alpha (`~255`)
/// tints the iris ring, and mid alpha (`~75`) shades the darker pupil center. Eye catchlights
/// are stored as mid-grey (`~140/255`) in `mEye_Alb.rgb` alongside a high mask (`~225..255`)
/// in `mEye_Mix.B` (whereas baseline eyeball `Mix.B` stays `<= 28`), which ACNH's eye shader
/// illuminates to bright almost-white.
pub fn apply_eye_iris_color(
    albedo: &mut RgbaImage,
    mix_opt: Option<&RgbaImage>,
    eye_rgb: [f32; 3],
) {
    let mix = mix_opt.map(|m| match_dimensions(m, albedo.width(), albedo.height()));
    for y in 0..albedo.height() {
        for x in 0..albedo.width() {
            let mix_b = mix.as_ref().map_or(0, |m| m.get_pixel(x, y).0[2]);
            let px = albedo.get_pixel_mut(x, y);
            *px = shade_eye_pixel(*px, mix_b, eye_rgb);
        }
    }
}

fn shade_eye_pixel(px: Rgba<u8>, mix_b: u8, eye_rgb: [f32; 3]) -> Rgba<u8> {
    let highlight = eye_highlight_weight(mix_b);
    let a = f32::from(px.0[3]) / 255.0;
    if a <= 0.02 && highlight <= 0.0 {
        return px;
    }
    let mut rgb = [
        f32::from(px.0[0]) / 255.0,
        f32::from(px.0[1]) / 255.0,
        f32::from(px.0[2]) / 255.0,
    ];
    if a > 0.02 {
        let luma = rgb[0].mul_add(0.299, rgb[1].mul_add(0.587, rgb[2] * 0.114));
        let spec_keep = if highlight > 0.0 {
            0.0
        } else {
            ((luma - 0.30) / 0.30).clamp(0.0, 1.0)
        };
        let shade = 0.08 + a * 0.92;
        let blend = (a * 1.35).clamp(0.0, 1.0) * (1.0 - spec_keep);
        let inv = 1.0 - blend;
        rgb = [
            rgb[0] * inv + (eye_rgb[0] * shade) * blend,
            rgb[1] * inv + (eye_rgb[1] * shade) * blend,
            rgb[2] * inv + (eye_rgb[2] * shade) * blend,
        ];
    }
    if highlight > 0.0 {
        let inv_h = 1.0 - highlight;
        rgb = [
            rgb[0] * inv_h + EYE_HIGHLIGHT_RGB[0] * highlight,
            rgb[1] * inv_h + EYE_HIGHLIGHT_RGB[1] * highlight,
            rgb[2] * inv_h + EYE_HIGHLIGHT_RGB[2] * highlight,
        ];
    }
    Rgba([
        float_to_u8(rgb[0]),
        float_to_u8(rgb[1]),
        float_to_u8(rgb[2]),
        255,
    ])
}

fn eye_highlight_weight(mix_b: u8) -> f32 {
    let b_norm = f32::from(mix_b) / 255.0;
    ((b_norm - MIX_HIGHLIGHT_FLOOR) / MIX_HIGHLIGHT_SPAN).clamp(0.0, 1.0)
}

/// Blends `mEye_Alb` / `mMouth_Alb` onto `skin_rgb` using `Mix.R` (`1.0` = skin background, `0.0` = feature).
pub fn blend_expression_with_mix_mask(
    albedo: &mut RgbaImage,
    mix_opt: Option<&RgbaImage>,
    skin_rgb: [f32; 3],
) {
    let Some(mix_raw) = mix_opt else {
        composite_over_skin(albedo, skin_rgb);
        return;
    };
    let mix = match_dimensions(mix_raw, albedo.width(), albedo.height());
    for y in 0..albedo.height() {
        for x in 0..albedo.width() {
            let mask = f32::from(mix.get_pixel(x, y).0[0]) / 255.0;
            let inv = 1.0 - mask;
            let px = albedo.get_pixel_mut(x, y);
            let ar = f32::from(px.0[0]) / 255.0;
            let ag = f32::from(px.0[1]) / 255.0;
            let ab = f32::from(px.0[2]) / 255.0;
            let r = ar * inv + skin_rgb[0] * mask;
            let g = ag * inv + skin_rgb[1] * mask;
            let b = ab * inv + skin_rgb[2] * mask;
            *px = Rgba([float_to_u8(r), float_to_u8(g), float_to_u8(b), 255]);
        }
    }
}

/// Reconstructs the missing tangent-space `+Z` (`B`) channel on Switch 2-channel `BC5` `*_Nrm.png` maps.
#[must_use]
pub fn reconstruct_bc5_normal_z(nrm: &RgbaImage) -> RgbaImage {
    let mut out = RgbaImage::new(nrm.width(), nrm.height());
    for y in 0..nrm.height() {
        for x in 0..nrm.width() {
            let [r, g, b, _] = nrm.get_pixel(x, y).0;
            let out_b = if b < 12 {
                let nx = (f32::from(r) / 255.0).mul_add(2.0, -1.0);
                let ny = (f32::from(g) / 255.0).mul_add(2.0, -1.0);
                let nz = (1.0 - nx * nx - ny * ny).max(0.0).sqrt();
                float_to_u8(nz.mul_add(0.5, 0.5))
            } else {
                b
            };
            out.put_pixel(x, y, Rgba([r, g, out_b, 255]));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skin_mask_expression_mask_and_bc5_normals_reconstruct_accurately() {
        let mut skin = RgbaImage::from_pixel(2, 1, Rgba([255, 255, 255, 80]));
        skin.put_pixel(1, 0, Rgba([140, 140, 140, 80]));
        let mut mix = RgbaImage::from_pixel(2, 1, Rgba([255, 255, 0, 255]));
        mix.put_pixel(1, 0, Rgba([0, 255, 0, 255]));
        tint_skin_with_mix_mask(&mut skin, Some(&mix), [0.5, 0.25, 0.1]);
        assert_eq!(skin.get_pixel(0, 0).0, [128, 64, 26, 255]);
        assert_eq!(skin.get_pixel(1, 0).0, [140, 140, 140, 255]);

        let mut mouth = RgbaImage::from_pixel(2, 1, Rgba([0, 0, 0, 255]));
        mouth.put_pixel(1, 0, Rgba([90, 50, 30, 255]));
        blend_expression_with_mix_mask(&mut mouth, Some(&mix), [1.0, 0.8, 0.6]);
        assert_eq!(mouth.get_pixel(0, 0).0, [255, 204, 153, 255]);
        assert_eq!(mouth.get_pixel(1, 0).0, [90, 50, 30, 255]);

        let bc5 = RgbaImage::from_pixel(2, 2, Rgba([128, 128, 0, 255]));
        let gltf_nrm = reconstruct_bc5_normal_z(&bc5);
        assert!(gltf_nrm.get_pixel(0, 0).0[2] >= 250);

        let mut iris = RgbaImage::from_pixel(4, 1, Rgba([10, 10, 10, 255]));
        iris.put_pixel(1, 0, Rgba([220, 220, 220, 0]));
        iris.put_pixel(2, 0, Rgba([140, 140, 140, 48]));
        iris.put_pixel(3, 0, Rgba([160, 160, 160, 255]));
        let mut eye_mix = RgbaImage::from_pixel(4, 1, Rgba([0, 255, 20, 255]));
        eye_mix.put_pixel(2, 0, Rgba([0, 255, 236, 255]));
        apply_eye_iris_color(&mut iris, Some(&eye_mix), [0.2, 0.5, 0.9]);
        assert!(iris.get_pixel(0, 0).0[2] > iris.get_pixel(0, 0).0[0] * 3);
        assert_eq!(iris.get_pixel(1, 0).0, [220, 220, 220, 0]);
        assert_eq!(iris.get_pixel(2, 0).0, [250, 250, 245, 255]);
        assert_eq!(iris.get_pixel(3, 0).0, [160, 160, 160, 255]);
    }
}
