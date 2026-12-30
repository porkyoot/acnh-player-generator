//! `wgpu` surface, `egui_wgpu::RenderState`, and dual-pass frame presenter (`3D` + `egui`).

use std::path::Path;
use std::sync::Arc;

use egui::{Context, ViewportId};
use egui_wgpu::{RenderState, RendererOptions, ScreenDescriptor, WgpuConfiguration};
use winit::dpi::LogicalSize;
use winit::event_loop::ActiveEventLoop;
use winit::window::Window;

use crate::gpu::readback::{EguiPaintTarget, paint_egui_target};
use crate::gpu::thumb_renderer::ThumbGpuRenderer;
use crate::gpu::types::AppError;
use crate::gpu::viewport::{GpuFrameContext, ViewportGpu, ViewportRenderArgs};
use crate::state::StudioState;
use crate::theme_adapter::apply_studio_theme;

pub(crate) struct GpuWindowShell {
    pub window: Arc<Window>,
    pub surface: wgpu::Surface<'static>,
    pub surface_config: wgpu::SurfaceConfiguration,
    pub render_state: RenderState,
    pub egui_ctx: Context,
    pub egui_winit: egui_winit::State,
    pub viewport_gpu: ViewportGpu,
    pub thumb_gpu: ThumbGpuRenderer,
}

pub(crate) struct PresentBundle {
    pub shapes: Vec<egui::epaint::ClippedShape>,
    pub tex_delta: egui::TexturesDelta,
    pub vp_extent: [u32; 2],
    pub surface_tex: wgpu::SurfaceTexture,
}

pub(crate) fn init_gpu_shell(
    event_loop: &ActiveEventLoop,
    title: &str,
    dump_dir: &Path,
) -> Result<GpuWindowShell, AppError> {
    let window = create_studio_window(event_loop, title)?;
    let instance = wgpu::Instance::default();
    let surface = instance
        .create_surface(Arc::clone(&window))
        .map_err(|e| AppError::GpuInit(e.to_string()))?;
    let render_state = pollster::block_on(RenderState::create(
        &WgpuConfiguration::default(),
        &instance,
        Some(&surface),
        RendererOptions::default(),
    ))
    .map_err(|e| AppError::GpuInit(e.to_string()))?;

    let surface_config = build_surface_config(&window, &surface, &render_state)?;
    surface.configure(&render_state.device, &surface_config);

    let egui_ctx = Context::default();
    apply_studio_theme(&egui_ctx, Some(dump_dir));
    let egui_winit = egui_winit::State::new(
        egui_ctx.clone(),
        ViewportId::ROOT,
        event_loop,
        None,
        None,
        None,
    );
    let viewport_gpu = {
        let mut renderer = render_state.renderer.write();
        ViewportGpu::new(
            &render_state.device,
            &render_state.queue,
            &mut renderer,
            dump_dir,
        )
    };
    let thumb_gpu = ThumbGpuRenderer::new(&render_state.device, &render_state.queue);
    Ok(GpuWindowShell {
        window,
        surface,
        surface_config,
        render_state,
        egui_ctx,
        egui_winit,
        viewport_gpu,
        thumb_gpu,
    })
}

fn create_studio_window(
    event_loop: &ActiveEventLoop,
    title: &str,
) -> Result<Arc<Window>, AppError> {
    let attrs = Window::default_attributes()
        .with_title(title)
        .with_inner_size(LogicalSize::new(1460.0, 900.0));
    event_loop
        .create_window(attrs)
        .map(Arc::new)
        .map_err(|e| AppError::GpuInit(e.to_string()))
}

fn build_surface_config(
    window: &Window,
    surface: &wgpu::Surface<'static>,
    render_state: &RenderState,
) -> Result<wgpu::SurfaceConfiguration, AppError> {
    let phys = window.inner_size();
    let [width, height] = clamp_surface_extent(phys.width, phys.height);
    let mut cfg = surface
        .get_default_config(&render_state.adapter, width, height)
        .ok_or_else(|| AppError::GpuInit(String::from("surface unsupported by adapter")))?;
    cfg.usage = wgpu::TextureUsages::RENDER_ATTACHMENT;
    cfg.format = render_state.target_format;
    cfg.present_mode = wgpu::PresentMode::AutoVsync;
    cfg.desired_maximum_frame_latency = 2;
    cfg.view_formats = vec![render_state.target_format];
    Ok(cfg)
}

pub(crate) fn present_egui_and_viewport(
    state: &StudioState,
    shell: &mut GpuWindowShell,
    mut bundle: PresentBundle,
) {
    let mut encoder =
        shell
            .render_state
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("studio_frame"),
            });
    let user_cmds = encode_viewport_and_egui(state, shell, &mut bundle, &mut encoder);
    shell
        .render_state
        .queue
        .submit(user_cmds.into_iter().chain([encoder.finish()]));
    {
        let mut renderer = shell.render_state.renderer.write();
        for id in &bundle.tex_delta.free {
            renderer.free_texture(id);
        }
    }
    shell.window.pre_present_notify();
    shell.render_state.queue.present(bundle.surface_tex);
}

fn encode_viewport_and_egui(
    state: &StudioState,
    shell: &mut GpuWindowShell,
    bundle: &mut PresentBundle,
    encoder: &mut wgpu::CommandEncoder,
) -> Vec<wgpu::CommandBuffer> {
    let ppp = shell.egui_ctx.pixels_per_point();
    let paint_jobs = shell
        .egui_ctx
        .tessellate(std::mem::take(&mut bundle.shapes), ppp);
    let screen_desc = ScreenDescriptor {
        size_in_pixels: [shell.surface_config.width, shell.surface_config.height],
        pixels_per_point: ppp,
    };

    let mut renderer = shell.render_state.renderer.write();
    let mut gpu_ctx = GpuFrameContext {
        device: &shell.render_state.device,
        queue: &shell.render_state.queue,
        egui_renderer: &mut renderer,
    };
    shell.viewport_gpu.render_frame(
        &mut gpu_ctx,
        encoder,
        viewport_render_args(state, bundle.vp_extent),
    );
    apply_egui_texture_deltas(&mut renderer, &shell.render_state, &mut bundle.tex_delta);
    let cmds = renderer.update_buffers(
        &shell.render_state.device,
        &shell.render_state.queue,
        encoder,
        &paint_jobs,
        &screen_desc,
    );
    paint_egui_target(
        encoder,
        &EguiPaintTarget {
            renderer: &renderer,
            target_tex: &bundle.surface_tex.texture,
            paint_jobs: &paint_jobs,
            screen_desc: &screen_desc,
            theme_mode: state.theme_mode,
        },
    );
    cmds
}

fn viewport_render_args(state: &StudioState, extent: [u32; 2]) -> ViewportRenderArgs {
    ViewportRenderArgs {
        width: extent[0],
        height: extent[1],
        camera: state.camera,
        show_grid: state.grid.is_on(),
        theme_mode: state.theme_mode,
    }
}

fn apply_egui_texture_deltas(
    renderer: &mut egui_wgpu::Renderer,
    render_state: &RenderState,
    tex_delta: &mut egui::TexturesDelta,
) {
    for (id, deltas) in tex_delta.set.drain() {
        for delta in deltas {
            renderer.update_texture(&render_state.device, &render_state.queue, id, &delta);
        }
    }
}

pub(crate) fn clamp_surface_extent(width: u32, height: u32) -> [u32; 2] {
    [width.clamp(1, 8192), height.clamp(1, 8192)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_surface_extent_prevents_zero_sized_swapchain() {
        assert_eq!(clamp_surface_extent(0, 0), [1, 1]);
        assert_eq!(clamp_surface_extent(1460, 900), [1460, 900]);
        assert_eq!(clamp_surface_extent(99999, 500), [8192, 500]);
    }
}
