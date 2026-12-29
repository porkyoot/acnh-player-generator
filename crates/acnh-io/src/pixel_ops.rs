//! Pure `RgbaImage` pixel processors for ACNH skin, eye mirror, cheek blush, `_OP`, and `_Mix`.

use std::borrow::Cow;
use std::io::Cursor;

use image::imageops::{FilterType, resize};
use image::{ImageFormat, Rgba, RgbaImage};

use crate::types::{IoError, RgbaSurface};

pub(crate) fn match_dimensions(img: &RgbaImage, width: u32, height: u32) -> Cow<'_, RgbaImage> {
    if img.width() == width && img.height() == height {
        Cow::Borrowed(img)
    } else {
        Cow::Owned(resize(img, width, height, FilterType::Triangle))
    }
}

/// Copies the left half (`0..w/2`) of `img` mirrored onto the right half (`w/2..w`).
pub fn mirror_left_half_unconditionally(img: &mut RgbaImage) {
    let w = img.width();
    let half = w / 2;
    for y in 0..img.height() {
        for x in 0..half {
            let px = *img.get_pixel(x, y);
            img.put_pixel(w - 1 - x, y, px);
        }
    }
}

/// Mirrors the left half (`0..w/2`) onto the right half (`w/2..w`) when the right half has 0 alpha,
/// returning `true` when mirroring was applied.
pub fn mirror_left_half_if_right_blank(img: &mut RgbaImage) -> bool {
    let w = img.width();
    if w < 2 {
        return false;
    }
    let half = w / 2;
    if !region_has_alpha(img, 0..half) || region_has_alpha(img, half..w) {
        return false;
    }
    mirror_left_half_unconditionally(img);
    true
}

fn region_has_alpha(img: &RgbaImage, x_range: std::ops::Range<u32>) -> bool {
    for y in 0..img.height() {
        for x in x_range.clone() {
            if img.get_pixel(x, y).0[3] > 0 {
                return true;
            }
        }
    }
    false
}

/// Composites `img` over `skin_rgb` using `img`'s alpha channel and sets output alpha to `255`
/// (used for `mSkin`, `mEye`, `mMouth`, and `mSocks` stitched body regions).
pub fn composite_over_skin(img: &mut RgbaImage, skin_rgb: [f32; 3]) {
    for px in img.pixels_mut() {
        let a = f32::from(px.0[3]) / 255.0;
        let inv = 1.0 - a;
        let r = skin_rgb[0] * inv + (f32::from(px.0[0]) / 255.0) * a;
        let g = skin_rgb[1] * inv + (f32::from(px.0[1]) / 255.0) * a;
        let b = skin_rgb[2] * inv + (f32::from(px.0[2]) / 255.0) * a;
        *px = Rgba([float_to_u8(r), float_to_u8(g), float_to_u8(b), 255]);
    }
}

/// Synthesizes ACNH rosy cheek blush over `skin_rgb` from a dark-on-white `mCheek_Alb` mask.
#[must_use]
pub fn synthesize_cheek_blush(mask: Option<&RgbaImage>, skin_rgb: [f32; 3]) -> RgbaImage {
    let base = Rgba([
        float_to_u8(skin_rgb[0]),
        float_to_u8(skin_rgb[1]),
        float_to_u8(skin_rgb[2]),
        255,
    ]);
    let Some(src) = mask else {
        return RgbaImage::from_pixel(4, 4, base);
    };
    let coral = [0.95_f32, 0.38, 0.42];
    let mut out = RgbaImage::new(src.width(), src.height());
    for y in 0..src.height() {
        for x in 0..src.width() {
            let px = src.get_pixel(x, y);
            let luma =
                (f32::from(px.0[0]) + f32::from(px.0[1]) + f32::from(px.0[2])) / (3.0 * 255.0);
            let weight = ((1.0 - luma) * 0.48).clamp(0.0, 0.65);
            let inv = 1.0 - weight;
            let r = skin_rgb[0] * inv + coral[0] * weight;
            let g = skin_rgb[1] * inv + coral[1] * weight;
            let b = skin_rgb[2] * inv + coral[2] * weight;
            out.put_pixel(
                x,
                y,
                Rgba([float_to_u8(r), float_to_u8(g), float_to_u8(b), 255]),
            );
        }
    }
    out
}

/// Multiplies RGB channels of `img` by `tint_rgb` (used for `_AlbGry.png` hair and `mNose`).
pub fn tint_multiply(img: &mut RgbaImage, tint_rgb: [f32; 3]) {
    for px in img.pixels_mut() {
        px.0[0] = float_to_u8((f32::from(px.0[0]) / 255.0) * tint_rgb[0]);
        px.0[1] = float_to_u8((f32::from(px.0[1]) / 255.0) * tint_rgb[1]);
        px.0[2] = float_to_u8((f32::from(px.0[2]) / 255.0) * tint_rgb[2]);
    }
}

/// Resamples `opacity_mask` (`*_OP.png`) to `albedo`'s UV dimensions and writes `albedo` alpha.
pub fn apply_opacity_mask(albedo: &mut RgbaImage, opacity_mask: &RgbaImage) {
    let scaled = match_dimensions(opacity_mask, albedo.width(), albedo.height());
    for y in 0..albedo.height() {
        for x in 0..albedo.width() {
            let op = scaled.get_pixel(x, y).0;
            albedo.get_pixel_mut(x, y).0[3] = op[0].min(op[3]);
        }
    }
}

/// Converts ACNH `*_Mix.png` (`G = AO`, `B = Smoothness`) into glTF ORM (`R = AO`, `G = Roughness`, `B = 0`).
#[must_use]
pub fn pack_orm_from_mix(mix: &RgbaImage) -> RgbaImage {
    let mut orm = RgbaImage::new(mix.width(), mix.height());
    for y in 0..mix.height() {
        for x in 0..mix.width() {
            let px = mix.get_pixel(x, y);
            let ao = px.0[1];
            let smoothness = u16::from(px.0[2]);
            let rough_u16 = 242_u16.saturating_sub((smoothness * 170) / 255);
            let roughness = u8::try_from(rough_u16.clamp(45, 242)).unwrap_or(210);
            orm.put_pixel(x, y, Rgba([ao, roughness, 0, 255]));
        }
    }
    orm
}

/// Converts an [`RgbaImage`] into an [`RgbaSurface`] + PNG byte vector.
///
/// # Errors
///
/// Returns [`IoError::Image`] if PNG encoding fails.
pub fn encode_surface_and_png(img: &RgbaImage) -> Result<(RgbaSurface, Vec<u8>), IoError> {
    let mut png_bytes = Vec::new();
    img.write_to(&mut Cursor::new(&mut png_bytes), ImageFormat::Png)
        .map_err(|e| IoError::Image(e.to_string()))?;
    let surface = RgbaSurface {
        width: img.width(),
        height: img.height(),
        rgba: img.as_raw().clone(),
    };
    Ok((surface, png_bytes))
}

pub(crate) fn float_to_u8(val: f32) -> u8 {
    let scaled = (val.clamp(0.0, 1.0) * 255.0) + 0.5;
    let mut out = 0_u8;
    while out < 255 && f32::from(out + 1) <= scaled {
        out += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mirror_skin_composite_cheek_and_orm_operations_produce_expected_pixels()
    -> Result<(), IoError> {
        let mut eye = RgbaImage::from_pixel(4, 2, Rgba([0, 0, 0, 0]));
        eye.put_pixel(0, 0, Rgba([40, 50, 60, 255]));
        mirror_left_half_if_right_blank(&mut eye);
        assert_eq!(eye.get_pixel(3, 0).0, [40, 50, 60, 255]);

        composite_over_skin(&mut eye, [1.0, 0.5, 0.25]);
        assert_eq!(eye.get_pixel(1, 0).0[3], 255);
        assert_eq!(eye.get_pixel(1, 0).0[0], 255);

        let mask = RgbaImage::from_pixel(2, 2, Rgba([0, 0, 0, 255]));
        let cheek = synthesize_cheek_blush(Some(&mask), [1.0, 1.0, 1.0]);
        assert!(cheek.get_pixel(0, 0).0[1] < 220);

        let mix = RgbaImage::from_pixel(2, 2, Rgba([255, 200, 255, 255]));
        let orm = pack_orm_from_mix(&mix);
        assert_eq!(orm.get_pixel(0, 0).0[0], 200);
        assert!(orm.get_pixel(0, 0).0[1] < 100);
        assert_eq!(orm.get_pixel(0, 0).0[2], 0);

        let (surf, png) = encode_surface_and_png(&orm)?;
        assert_eq!(surf.width, 2);
        assert_ne!(png.len(), 0);
        Ok(())
    }
}
