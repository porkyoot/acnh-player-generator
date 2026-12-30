//! Persistent on-disk PNG cache for dynamically rendered 3D wardrobe item thumbnails.

use std::collections::BTreeMap;
use std::env;
use std::fmt::Write;
use std::fs;
use std::path::PathBuf;

use acnh_core::VariantItem;

use crate::png_writer::write_rgba_png;
use crate::types::{IoError, RgbaSurface};

const CACHE_SUBDIR: &str = "acnh-wardrobe/thumbs-v1";

/// Computes a filesystem-safe cache key for `variant`, including `hair_color_idx` for tinted hair.
#[must_use]
pub fn cache_key_for_variant(variant: &VariantItem, hair_color_idx: usize) -> String {
    let clean: String = variant
        .id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if variant.rel_dir.contains("Player/Hair") || variant.rel_dir.contains("Cap/Wig") {
        format!("{clean}_h{hair_color_idx}")
    } else if matches!(variant.kind, acnh_core::AssetKind::SocksTexture) {
        format!("{clean}_s3d")
    } else if matches!(variant.kind, acnh_core::AssetKind::EyeTexture) {
        format!("{clean}_e2")
    } else {
        clean
    }
}

/// Reads a previously rendered thumbnail PNG from the user cache directory when present.
#[must_use]
pub fn read_cached_thumb(cache_key: &str) -> Option<RgbaSurface> {
    let path = cached_thumb_path(cache_key);
    if !path.is_file() {
        return None;
    }
    let img = image::open(&path).ok()?.to_rgba8();
    Some(RgbaSurface {
        width: img.width(),
        height: img.height(),
        rgba: img.into_raw(),
    })
}

/// Persists a rendered thumbnail PNG into the user cache directory.
///
/// # Errors
///
/// Returns [`IoError`] if creating the cache directory or writing the PNG fails.
pub fn write_cached_thumb(cache_key: &str, surface: &RgbaSurface) -> Result<(), IoError> {
    let path = cached_thumb_path(cache_key);
    write_rgba_png(&path, surface)
}

/// Loads the persisted `variant_id -> [r, g, b]` colorway swatch map from disk cache if present.
#[must_use]
pub fn read_swatch_cache() -> BTreeMap<String, [u8; 3]> {
    let path = swatch_cache_path();
    let Ok(text) = fs::read_to_string(&path) else {
        return BTreeMap::new();
    };
    let mut map = BTreeMap::new();
    for line in text.lines() {
        if let Some((key, rgb)) = parse_swatch_line(line) {
            map.insert(key, rgb);
        }
    }
    map
}

fn parse_swatch_line(line: &str) -> Option<(String, [u8; 3])> {
    let mut parts = line.split_whitespace();
    let key = parts.next()?;
    let red = parts.next()?.parse::<u8>().ok()?;
    let green = parts.next()?.parse::<u8>().ok()?;
    let blue = parts.next()?.parse::<u8>().ok()?;
    Some((key.to_owned(), [red, green, blue]))
}

/// Writes the `variant_id -> [r, g, b]` colorway swatch map into the user cache directory.
///
/// # Errors
///
/// Returns [`IoError`] if creating the cache directory or writing the file fails.
pub fn write_swatch_cache(swatches: &BTreeMap<String, [u8; 3]>) -> Result<(), IoError> {
    let path = swatch_cache_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| IoError::Disk {
            path: parent.display().to_string(),
            reason: e.to_string(),
        })?;
    }
    let mut out = String::new();
    for (key, [red, green, blue]) in swatches {
        writeln!(out, "{key} {red} {green} {blue}").map_err(|e| IoError::Json(e.to_string()))?;
    }
    fs::write(&path, out).map_err(|e| IoError::Disk {
        path: path.display().to_string(),
        reason: e.to_string(),
    })
}

fn swatch_cache_path() -> PathBuf {
    thumb_cache_dir().join("swatches-v1.txt")
}

fn cached_thumb_path(cache_key: &str) -> PathBuf {
    thumb_cache_dir().join(format!("{cache_key}.png"))
}

fn thumb_cache_dir() -> PathBuf {
    if let Ok(xdg) = env::var("XDG_CACHE_HOME")
        && !xdg.trim().is_empty()
    {
        return PathBuf::from(xdg).join(CACHE_SUBDIR);
    }
    if let Ok(home) = env::var("HOME")
        && !home.trim().is_empty()
    {
        return PathBuf::from(home).join(".cache").join(CACHE_SUBDIR);
    }
    env::temp_dir().join(CACHE_SUBDIR)
}

#[cfg(test)]
mod tests {
    use super::*;
    use acnh_core::AssetKind;

    #[test]
    fn cache_key_scopes_hair_by_tint_and_round_trips_disk_png() -> Result<(), IoError> {
        let hat = VariantItem {
            id: String::from("CapHatAcorn0"),
            variant_key: String::from("0"),
            rel_dir: String::from("Cap/Hat/Acorn/CapHatAcorn0.Nin_NX_NVN"),
            dae_file: Some(String::from("CapHatAcorn0.dae")),
            kind: AssetKind::StandaloneMesh,
        };
        let hair = VariantItem {
            id: String::from("PlayerHair00"),
            variant_key: String::from("00"),
            rel_dir: String::from("Player/Hair/PlayerHair00.Nin_NX_NVN"),
            dae_file: Some(String::from("PlayerHair00.dae")),
            kind: AssetKind::StandaloneMesh,
        };
        let eye = VariantItem {
            id: String::from("PlayerEye20"),
            variant_key: String::from("20"),
            rel_dir: String::from("Player/Eye/PlayerEye20.Nin_NX_NVN"),
            dae_file: None,
            kind: AssetKind::EyeTexture,
        };
        assert_eq!(cache_key_for_variant(&hat, 3), "CapHatAcorn0");
        assert_eq!(cache_key_for_variant(&hair, 3), "PlayerHair00_h3");
        assert_eq!(cache_key_for_variant(&eye, 3), "PlayerEye20_e2");

        let test_key = "__acnh_unit_test_thumb_roundtrip";
        let surf = RgbaSurface::solid_4x4([120, 180, 90, 255]);
        write_cached_thumb(test_key, &surf)?;
        let loaded = read_cached_thumb(test_key);
        let path = cached_thumb_path(test_key);
        std::fs::remove_file(&path).map_err(|e| IoError::Disk {
            path: path.display().to_string(),
            reason: e.to_string(),
        })?;
        assert_eq!(loaded, Some(surf));
        Ok(())
    }
}
