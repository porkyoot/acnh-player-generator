//! Dominant colorway RGB sampler for wearable variant textures and rendered thumbnails.

use std::path::Path;

use acnh_core::{AssetKind, VariantItem};
use image::RgbaImage;

use crate::material_pack::open_rgba_opt;
use crate::pixel_ops::apply_opacity_mask;
use crate::thumbnail::{find_primary_albedo_png, find_primary_op_png};

const BUCKET_DIM: usize = 6;
const BUCKET_COUNT: usize = BUCKET_DIM * BUCKET_DIM * BUCKET_DIM;

#[derive(Clone, Copy, Default)]
struct ColorBucket {
    weight: f32,
    r_sum: f32,
    g_sum: f32,
    b_sum: f32,
}

/// Samples a representative dominant sRGB `[r, g, b]` swatch for a wearable `variant`.
#[must_use]
pub fn sample_variant_swatch_rgb(dump_root: &Path, variant: &VariantItem) -> Option<[u8; 3]> {
    if matches!(
        variant.kind,
        AssetKind::EyeTexture | AssetKind::MouthTexture
    ) {
        return None;
    }
    let dir = dump_root.join(&variant.rel_dir);
    let png_path = find_primary_albedo_png(&dir)?;
    let mut img = image::open(&png_path).ok()?.to_rgba8();
    let has_mask = if matches!(variant.kind, AssetKind::SocksTexture) {
        true
    } else if let Some(op_img) = find_primary_op_png(&dir).and_then(|p| open_rgba_opt(&p)) {
        apply_opacity_mask(&mut img, &op_img);
        true
    } else {
        false
    };
    Some(extract_dominant_rgb(&img, has_mask))
}

/// Computes a saturation-weighted dominant sRGB `[r, g, b]` color from `img`.
#[must_use]
fn extract_dominant_rgb(img: &RgbaImage, respect_alpha: bool) -> [u8; 3] {
    let mut buckets = [ColorBucket::default(); BUCKET_COUNT];
    let step = (img.width().max(img.height()) / 48).max(1);

    let mut row = 0;
    while row < img.height() {
        let mut col = 0;
        while col < img.width() {
            let [red, green, blue, alpha] = img.get_pixel(col, row).0;
            if !respect_alpha || alpha >= 128 {
                accumulate_pixel(&mut buckets, [red, green, blue]);
            }
            col += step;
        }
        row += step;
    }
    winning_bucket_rgb(&buckets)
}

fn accumulate_pixel(buckets: &mut [ColorBucket; BUCKET_COUNT], rgb: [u8; 3]) {
    let max_c = rgb[0].max(rgb[1]).max(rgb[2]);
    let min_c = rgb[0].min(rgb[1]).min(rgb[2]);
    let sat = f32::from(max_c - min_c) / 255.0;
    let w = 1.0 + sat * 2.4;

    let bi = quantize_channel(rgb[0]) * BUCKET_DIM * BUCKET_DIM
        + quantize_channel(rgb[1]) * BUCKET_DIM
        + quantize_channel(rgb[2]);
    let bucket = &mut buckets[bi];
    bucket.weight += w;
    bucket.r_sum += f32::from(rgb[0]) * w;
    bucket.g_sum += f32::from(rgb[1]) * w;
    bucket.b_sum += f32::from(rgb[2]) * w;
}

fn quantize_channel(c: u8) -> usize {
    let q = (usize::from(c) * BUCKET_DIM) / 256;
    q.min(BUCKET_DIM - 1)
}

fn winning_bucket_rgb(buckets: &[ColorBucket; BUCKET_COUNT]) -> [u8; 3] {
    let mut best = ColorBucket::default();
    for &b in buckets {
        if b.weight > best.weight {
            best = b;
        }
    }
    if best.weight <= 0.0 {
        return [180, 175, 165];
    }
    [
        round_u8(best.r_sum / best.weight),
        round_u8(best.g_sum / best.weight),
        round_u8(best.b_sum / best.weight),
    ]
}

fn round_u8(v: f32) -> u8 {
    let clamped = v.clamp(0.0, 255.0) + 0.5;
    let mut out = 0_u8;
    while out < 255 && f32::from(out + 1) <= clamped {
        out += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn extract_dominant_rgb_prefers_vibrant_wearable_color_over_transparent_margin() {
        let mut img = RgbaImage::from_pixel(16, 16, Rgba([200, 200, 200, 0]));
        for y in 4..12 {
            for x in 4..12 {
                img.put_pixel(x, y, Rgba([220, 48, 56, 255]));
            }
        }
        let rgb = extract_dominant_rgb(&img, true);
        assert!(rgb[0] > 200);
        assert!(rgb[1] < 65);
        assert!(rgb[2] < 70);

        let eye = VariantItem {
            id: String::from("PlayerEye00"),
            variant_key: String::from("00"),
            rel_dir: String::from("Player/Eye/PlayerEye00.Nin_NX_NVN"),
            dae_file: None,
            kind: AssetKind::EyeTexture,
        };
        assert!(sample_variant_swatch_rgb(Path::new("/nonexistent"), &eye).is_none());
    }
}
