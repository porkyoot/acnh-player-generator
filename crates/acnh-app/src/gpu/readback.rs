//! Offscreen `wgpu` texture readback and 256-byte row-alignment unpadding helpers.

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use acnh_io::RgbaSurface;
use egui_wgpu::{Renderer, ScreenDescriptor};

use crate::gpu::pipelines::OFFSCREEN_COLOR_FORMAT;
use crate::gpu::types::AppError;
use crate::theme_adapter::{ThemeMode, viewport_wgpu_clear};

/// Bundled target inputs for recording the offscreen `egui` UI render pass.
pub(crate) struct EguiPaintTarget<'a> {
    pub renderer: &'a Renderer,
    pub target_tex: &'a wgpu::Texture,
    pub paint_jobs: &'a [egui::ClippedPrimitive],
    pub screen_desc: &'a ScreenDescriptor,
    pub theme_mode: ThemeMode,
}

pub(crate) fn paint_egui_target(encoder: &mut wgpu::CommandEncoder, target: &EguiPaintTarget<'_>) {
    let view = target
        .target_tex
        .create_view(&wgpu::TextureViewDescriptor::default());
    let mut pass = encoder
        .begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("headless_egui_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(viewport_wgpu_clear(target.theme_mode)),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        })
        .forget_lifetime();
    target
        .renderer
        .render(&mut pass, target.paint_jobs, target.screen_desc);
}

/// Row-alignment descriptor satisfying [`wgpu::COPY_BYTES_PER_ROW_ALIGNMENT`] (`256` bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ReadbackPadding {
    pub width: u32,
    pub height: u32,
    pub unpadded_row: u32,
    pub padded_row: u32,
}

impl ReadbackPadding {
    /// Computes 256-byte aligned row stride for `width x height` RGBA8 pixels.
    #[must_use]
    pub(crate) const fn new(width: u32, height: u32) -> Self {
        let unpadded_row = width * 4;
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let rem = unpadded_row % align;
        let padded_row = if rem == 0 {
            unpadded_row
        } else {
            unpadded_row + (align - rem)
        };
        Self {
            width,
            height,
            unpadded_row,
            padded_row,
        }
    }

    /// Total staging buffer byte capacity required for `copy_texture_to_buffer`.
    #[must_use]
    pub(crate) const fn buffer_size(self) -> u64 {
        (self.padded_row as u64) * (self.height as u64)
    }
}

pub(crate) fn create_capture_texture(device: &wgpu::Device, size_px: [u32; 2]) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("headless_ui_color"),
        size: wgpu::Extent3d {
            width: size_px[0],
            height: size_px[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: OFFSCREEN_COLOR_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[OFFSCREEN_COLOR_FORMAT],
    })
}

pub(crate) fn create_readback_buffer(device: &wgpu::Device, pad: ReadbackPadding) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("headless_ui_readback"),
        size: pad.buffer_size(),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    })
}

pub(crate) fn copy_texture_to_staging(
    encoder: &mut wgpu::CommandEncoder,
    tex: &wgpu::Texture,
    staging: &wgpu::Buffer,
    pad: ReadbackPadding,
) {
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: staging,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(pad.padded_row),
                rows_per_image: Some(pad.height),
            },
        },
        wgpu::Extent3d {
            width: pad.width,
            height: pad.height,
            depth_or_array_layers: 1,
        },
    );
}

pub(crate) fn readback_rgba(
    device: &wgpu::Device,
    staging: &wgpu::Buffer,
    pad: ReadbackPadding,
) -> Result<RgbaSurface, AppError> {
    let slice = staging.slice(..);
    let status = Arc::new(AtomicU8::new(0));
    let status_cb = Arc::clone(&status);
    slice.map_async(wgpu::MapMode::Read, move |res| {
        let code = if res.is_ok() { 1 } else { 2 };
        status_cb.store(code, Ordering::Release);
    });
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .map_err(|e| AppError::GpuInit(e.to_string()))?;
    if status.load(Ordering::Acquire) != 1 {
        return Err(AppError::GpuInit(String::from(
            "failed to map headless readback buffer",
        )));
    }

    let mapped = slice
        .get_mapped_range()
        .map_err(|e| AppError::GpuInit(e.to_string()))?;
    let rgba = unpad_rgba_rows(&mapped, pad);
    drop(mapped);
    staging.unmap();

    Ok(RgbaSurface {
        width: pad.width,
        height: pad.height,
        rgba,
    })
}

fn unpad_rgba_rows(mapped: &[u8], pad: ReadbackPadding) -> Vec<u8> {
    let unpadded = usize::try_from(pad.unpadded_row).unwrap_or(0);
    let padded = usize::try_from(pad.padded_row).unwrap_or(1).max(1);
    let height = usize::try_from(pad.height).unwrap_or(0);
    let mut out = Vec::with_capacity(unpadded * height);
    for row in mapped.chunks(padded).take(height) {
        let end = unpadded.min(row.len());
        out.extend_from_slice(&row[..end]);
    }
    out
}

pub(crate) fn clamp_capture_size(size_px: [u32; 2]) -> [u32; 2] {
    [size_px[0].clamp(320, 4096), size_px[1].clamp(240, 4096)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readback_padding_and_unpadding_align_to_wgpu_256_byte_rows() {
        let pad = ReadbackPadding::new(100, 2);
        assert_eq!(pad.unpadded_row, 400);
        assert_eq!(pad.padded_row, 512);
        assert_eq!(pad.buffer_size(), 1024);

        let mut fake = vec![9_u8; 1024];
        fake[0] = 42;
        fake[512] = 77;
        let unpadded = unpad_rgba_rows(&fake, pad);
        assert_eq!(unpadded.len(), 800);
        assert_eq!(unpadded[0], 42);
        assert_eq!(unpadded[400], 77);
        assert_eq!(clamp_capture_size([10, 10]), [320, 240]);
    }
}
