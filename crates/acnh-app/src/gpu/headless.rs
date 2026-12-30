//! Headless offscreen `wgpu` + `egui` full-studio UI renderer producing RGBA8 buffers.

use std::path::Path;

use acnh_io::{RgbaSurface, load_composed_outfit};
use egui::{Context, Pos2, RawInput, Rect, TexturesDelta, Vec2};
use egui_wgpu::{Renderer, RendererOptions, ScreenDescriptor};

use crate::gpu::pipelines::OFFSCREEN_COLOR_FORMAT;
use crate::gpu::readback::{
    EguiPaintTarget, ReadbackPadding, clamp_capture_size, copy_texture_to_staging,
    create_capture_texture, create_readback_buffer, paint_egui_target, readback_rgba,
};
use crate::gpu::thumb_renderer::ThumbGpuRenderer;
use crate::gpu::types::AppError;
use crate::gpu::viewport::{GpuFrameContext, ViewportGpu, ViewportRenderArgs};
use crate::state::StudioState;
use crate::state_types::{SceneStats, ToggleFlag};
use crate::theme_adapter::apply_studio_theme;
use crate::ui::draw_studio_panels;
use crate::ui::thumb_cache::{ThumbRenderEnv, ThumbnailCache};

struct HeadlessGpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    egui_renderer: Renderer,
    egui_ctx: Context,
    viewport_gpu: ViewportGpu,
    thumb_gpu: ThumbGpuRenderer,
}

struct PassBundle<'a> {
    shapes: Vec<egui::epaint::ClippedShape>,
    vp_extent: [u32; 2],
    screen_px: [u32; 2],
    target_tex: &'a wgpu::Texture,
}

/// Renders the complete studio `egui` UI and 3D `wgpu` character viewport into an [`RgbaSurface`].
///
/// # Errors
///
/// Returns [`AppError`] if no headless `wgpu` adapter/device is available or readback fails.
pub(crate) fn render_headless_ui_surface(
    state: &mut StudioState,
    size_px: [u32; 2],
) -> Result<RgbaSurface, AppError> {
    let [width, height] = clamp_capture_size(size_px);
    let mut gpu = init_headless_gpu(&state.dump_root)?;
    upload_dirty_scene(state, &mut gpu);

    let mut thumbs = ThumbnailCache::default();
    let (shapes, vp_extent) = warmup_and_capture_ui(&mut gpu, state, &mut thumbs, [width, height]);
    let pad = ReadbackPadding::new(width, height);
    let target_tex = create_capture_texture(&gpu.device, [width, height]);
    let staging = create_readback_buffer(&gpu.device, pad);

    let mut encoder = gpu
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("headless_ui_capture"),
        });
    let cmds = record_headless_passes(
        &mut gpu,
        state,
        &mut encoder,
        PassBundle {
            shapes,
            vp_extent,
            screen_px: [width, height],
            target_tex: &target_tex,
        },
    );
    copy_texture_to_staging(&mut encoder, &target_tex, &staging, pad);
    gpu.queue.submit(cmds.into_iter().chain([encoder.finish()]));
    readback_rgba(&gpu.device, &staging, pad)
}

fn init_headless_gpu(dump_root: &Path) -> Result<HeadlessGpu, AppError> {
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        ..wgpu::RequestAdapterOptions::default()
    }))
    .map_err(|e| AppError::GpuInit(e.to_string()))?;

    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
            .map_err(|e| AppError::GpuInit(e.to_string()))?;

    let mut egui_renderer =
        Renderer::new(&device, OFFSCREEN_COLOR_FORMAT, RendererOptions::default());
    let egui_ctx = Context::default();
    apply_studio_theme(&egui_ctx, Some(dump_root));
    let viewport_gpu = ViewportGpu::new(&device, &queue, &mut egui_renderer, dump_root);
    let thumb_gpu = ThumbGpuRenderer::new(&device, &queue);

    Ok(HeadlessGpu {
        device,
        queue,
        egui_renderer,
        egui_ctx,
        viewport_gpu,
        thumb_gpu,
    })
}

fn upload_dirty_scene(state: &mut StudioState, gpu: &mut HeadlessGpu) {
    if !state.scene_dirty.is_on() {
        return;
    }
    state.scene_dirty = ToggleFlag::Off;
    match load_composed_outfit(&state.dump_root, &state.catalog, &state.outfit) {
        Ok(loaded) => {
            let tris = loaded
                .scene
                .meshes
                .iter()
                .map(|m| m.indices.len() / 3)
                .sum();
            state.stats = SceneStats {
                meshes: loaded.scene.meshes.len(),
                triangles: tris,
                joints: loaded.scene.joints.len(),
            };
            gpu.viewport_gpu
                .upload_character(&gpu.device, &gpu.queue, &loaded);
        }
        Err(err) => {
            state.status_msg = format!("Scene load error: {err}");
        }
    }
}

fn warmup_and_capture_ui(
    gpu: &mut HeadlessGpu,
    state: &mut StudioState,
    thumbs: &mut ThumbnailCache,
    size_px: [u32; 2],
) -> (Vec<egui::epaint::ClippedShape>, [u32; 2]) {
    let screen_rect = logical_screen_rect(size_px);
    let tex_id = gpu.viewport_gpu.texture_id();
    let mut vp_extent = [640_u32, 640_u32];
    let mut shapes = Vec::new();

    for step in 0..5_u8 {
        let thumb_env = ThumbRenderEnv {
            device: &gpu.device,
            queue: &gpu.queue,
            renderer: &gpu.thumb_gpu,
            egui_ctx: &gpu.egui_ctx,
        };
        thumbs.drain_pending(&thumb_env, state, 24);
        let raw_input = RawInput {
            screen_rect: Some(screen_rect),
            time: Some(f64::from(step) * 0.25),
            ..RawInput::default()
        };
        let mut out = gpu.egui_ctx.run_ui(raw_input, |root_ui| {
            vp_extent = draw_studio_panels(root_ui, state, thumbs, tex_id);
        });
        sync_textures_delta(
            &mut gpu.egui_renderer,
            &gpu.device,
            &gpu.queue,
            &mut out.textures_delta,
        );
        upload_dirty_scene(state, gpu);
        shapes = out.shapes;
    }
    (shapes, vp_extent)
}

fn logical_screen_rect(size_px: [u32; 2]) -> Rect {
    let w_pts = f32::from(u16::try_from(size_px[0]).unwrap_or(1460));
    let h_pts = f32::from(u16::try_from(size_px[1]).unwrap_or(900));
    Rect::from_min_size(Pos2::ZERO, Vec2::new(w_pts, h_pts))
}

fn sync_textures_delta(
    renderer: &mut Renderer,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    delta: &mut TexturesDelta,
) {
    for (id, updates) in delta.set.drain() {
        for piece in updates {
            renderer.update_texture(device, queue, id, &piece);
        }
    }
    for id in delta.free.drain() {
        renderer.free_texture(&id);
    }
}

fn record_headless_passes(
    gpu: &mut HeadlessGpu,
    state: &StudioState,
    encoder: &mut wgpu::CommandEncoder,
    bundle: PassBundle<'_>,
) -> Vec<wgpu::CommandBuffer> {
    let mut frame_ctx = GpuFrameContext {
        device: &gpu.device,
        queue: &gpu.queue,
        egui_renderer: &mut gpu.egui_renderer,
    };
    gpu.viewport_gpu.render_frame(
        &mut frame_ctx,
        encoder,
        ViewportRenderArgs {
            width: bundle.vp_extent[0],
            height: bundle.vp_extent[1],
            camera: state.camera,
            show_grid: state.grid.is_on(),
            theme_mode: state.theme_mode,
        },
    );

    let ppp = gpu.egui_ctx.pixels_per_point();
    let paint_jobs = gpu.egui_ctx.tessellate(bundle.shapes, ppp);
    let screen_desc = ScreenDescriptor {
        size_in_pixels: bundle.screen_px,
        pixels_per_point: ppp,
    };
    let cmds = gpu.egui_renderer.update_buffers(
        &gpu.device,
        &gpu.queue,
        encoder,
        &paint_jobs,
        &screen_desc,
    );
    paint_egui_target(
        encoder,
        &EguiPaintTarget {
            renderer: &gpu.egui_renderer,
            target_tex: bundle.target_tex,
            paint_jobs: &paint_jobs,
            screen_desc: &screen_desc,
            theme_mode: state.theme_mode,
        },
    );
    cmds
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logical_screen_rect_maps_capture_resolution_to_origin_bounds() {
        let rect = logical_screen_rect([1460, 900]);
        assert_eq!(rect.min, Pos2::ZERO);
        assert!((rect.width() - 1460.0).abs() < 1e-4);
        assert!((rect.height() - 900.0).abs() < 1e-4);
    }
}
