//! Disk PNG writer for rendered RGBA8 surfaces.

use std::fs;
use std::path::Path;

use image::RgbaImage;

use crate::types::{IoError, RgbaSurface};

/// Writes an [`RgbaSurface`] to disk as an 8-bit RGBA PNG image, creating parent directories.
///
/// # Errors
///
/// Returns [`IoError`] if dimensions do not match `surface.rgba.len()` or disk writing fails.
pub fn write_rgba_png(output_path: &Path, surface: &RgbaSurface) -> Result<(), IoError> {
    let img = RgbaImage::from_raw(surface.width, surface.height, surface.rgba.clone()).ok_or_else(
        || {
            IoError::Image(format!(
                "invalid RGBA buffer length {} for {}x{}",
                surface.rgba.len(),
                surface.width,
                surface.height
            ))
        },
    )?;
    if let Some(parent) = output_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| IoError::Disk {
            path: parent.display().to_string(),
            reason: e.to_string(),
        })?;
    }
    img.save(output_path).map_err(|e| IoError::Disk {
        path: output_path.display().to_string(),
        reason: e.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_rgba_png_persists_valid_surface_and_rejects_bad_lengths() -> Result<(), IoError> {
        let bad = RgbaSurface {
            width: 4,
            height: 4,
            rgba: vec![0, 1, 2],
        };
        let bad_path = std::env::temp_dir().join("acnh_bad_surface_test.png");
        assert!(matches!(
            write_rgba_png(&bad_path, &bad),
            Err(IoError::Image(_))
        ));

        let good = RgbaSurface::solid_4x4([82, 168, 114, 255]);
        let out_path = std::env::temp_dir()
            .join("acnh_png_writer_test")
            .join("preview.png");
        write_rgba_png(&out_path, &good)?;
        let decoded = image::open(&out_path)
            .map_err(|e| IoError::Image(e.to_string()))?
            .to_rgba8();
        fs::remove_file(&out_path).map_err(|e| IoError::Disk {
            path: out_path.display().to_string(),
            reason: e.to_string(),
        })?;
        assert_eq!(decoded.dimensions(), (4, 4));
        assert_eq!(decoded.get_pixel(0, 0).0, [82, 168, 114, 255]);
        Ok(())
    }
}
