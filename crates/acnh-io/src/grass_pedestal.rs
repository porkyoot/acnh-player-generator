//! Loader synthesizing authentic ACNH grass and cliff textures for the viewport pedestal.

use std::path::Path;

use image::imageops::FilterType;
use image::{Rgba, RgbaImage};

use crate::material_pack::open_rgba_opt;
use crate::types::RgbaSurface;

const FLD_UNIT_REL: &str = "Fld/Unit/FldUnit.Nin_NX_NVN";
const FALLBACK_GRASS_RGB: [u8; 3] = [104, 174, 72];
const FALLBACK_CLIFF_RGB: [u8; 3] = [184, 128, 86];

/// Tileable grass top and earthy cliff rim textures for the character pedestal.
pub struct PedestalTextures {
    /// Lush seasonal ACNH triangle-pattern grass albedo (`256x256`).
    pub grass_albedo: RgbaSurface,
    /// Warm terracotta ACNH cliff wall albedo (`256x256`).
    pub cliff_albedo: RgbaSurface,
    /// Sampled lush spring grass RGB used to tint the cliff overhang fringe.
    pub grass_rgb: [u8; 3],
}

/// Loads `mGrass_Grd.png`, `mGrass_Mix.png`, and `mCliff_Alb.png` from `dump_root`.
///
/// Falls back to cozy ACNH-inspired solid colors when the field textures are absent.
#[must_use]
pub fn load_pedestal_textures(dump_root: &Path) -> PedestalTextures {
    let fld_dir = dump_root.join(FLD_UNIT_REL);
    let base_rgb = open_rgba_opt(&fld_dir.join("mGrass_Grd.png"))
        .map_or(FALLBACK_GRASS_RGB, |grd| sample_spring_grass_rgb(&grd));
    let grass_img = open_rgba_opt(&fld_dir.join("mGrass_Mix.png")).map_or_else(
        || RgbaImage::from_pixel(64, 64, Rgba([base_rgb[0], base_rgb[1], base_rgb[2], 255])),
        |mix| synthesize_grass_turf(&mix, base_rgb),
    );
    let cliff_img = open_rgba_opt(&fld_dir.join("mCliff_Alb.png")).map_or_else(
        || {
            RgbaImage::from_pixel(
                64,
                64,
                Rgba([
                    FALLBACK_CLIFF_RGB[0],
                    FALLBACK_CLIFF_RGB[1],
                    FALLBACK_CLIFF_RGB[2],
                    255,
                ]),
            )
        },
        |cliff| image::imageops::resize(&cliff, 256, 256, FilterType::Triangle),
    );
    PedestalTextures {
        grass_albedo: rgba_image_to_surface(grass_img),
        cliff_albedo: rgba_image_to_surface(cliff_img),
        grass_rgb: base_rgb,
    }
}

/// Samples a vibrant spring/summer green from the ACNH seasonal grass gradient ramp.
#[must_use]
fn sample_spring_grass_rgb(grd: &RgbaImage) -> [u8; 3] {
    let col = (grd.width() * 35 / 100).min(grd.width().saturating_sub(1));
    let row = (grd.height() * 42 / 100).min(grd.height().saturating_sub(1));
    let px = grd.get_pixel(col, row).0;
    [px[0], px[1], px[2]]
}

/// Modulates `base_rgb` using the iconic ACNH triangle grass pattern in `mGrass_Mix.png`.
#[must_use]
fn synthesize_grass_turf(mix: &RgbaImage, base_rgb: [u8; 3]) -> RgbaImage {
    let resized = image::imageops::resize(mix, 256, 256, FilterType::Triangle);
    let mut out = RgbaImage::new(256, 256);
    for (dst, px) in out.pixels_mut().zip(resized.pixels()) {
        let tri_r = f32::from(px[0]) / 255.0;
        let tri_g = f32::from(px[1]) / 255.0;
        // Blend distinct lighter/warmer triangle flecks so the classic ACNH turf reads crisply.
        let shade = 0.76 + tri_r * 0.28;
        let warm = 0.94 + (1.0 - tri_g) * 0.14;
        let red = scale_channel(base_rgb[0], shade * warm * 1.06);
        let green = scale_channel(base_rgb[1], shade * 1.12);
        let blue = scale_channel(base_rgb[2], shade * 0.86);
        *dst = Rgba([red, green, blue, 255]);
    }
    out
}

fn scale_channel(ch: u8, factor: f32) -> u8 {
    let val = (f32::from(ch) * factor).clamp(0.0, 255.0) + 0.5;
    let mut out = 0_u8;
    while out < 255 && f32::from(out + 1) <= val {
        out += 1;
    }
    out
}

fn rgba_image_to_surface(img: RgbaImage) -> RgbaSurface {
    RgbaSurface {
        width: img.width(),
        height: img.height(),
        rgba: img.into_raw(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthesize_grass_turf_modulates_triangle_pattern_and_falls_back_cleanly() {
        let fallback = load_pedestal_textures(Path::new("/nonexistent/acnh"));
        assert_eq!(fallback.grass_albedo.width, 64);
        assert_eq!(fallback.cliff_albedo.width, 64);

        let mut mix = RgbaImage::from_pixel(4, 4, Rgba([255, 255, 255, 255]));
        mix.put_pixel(0, 0, Rgba([64, 180, 200, 255]));
        let turf = synthesize_grass_turf(&mix, [100, 170, 70]);
        assert_eq!(turf.dimensions(), (256, 256));
        assert!(turf.get_pixel(0, 0).0[1] < turf.get_pixel(250, 250).0[1]);
    }
}
