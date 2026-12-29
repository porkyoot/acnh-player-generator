//! `winit` event-loop application handler driving the ACNH Wardrobe Explorer UI.

use std::path::PathBuf;

use acnh_i18n::{I18nKey, Translator};
use acnh_io::load_composed_outfit;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::WindowId;

use crate::gpu::shell::{
    GpuWindowShell, PresentBundle, clamp_surface_extent, init_gpu_shell, present_egui_and_viewport,
};
use crate::gpu::types::AppError;
use crate::state::StudioState;
use crate::state_types::{SceneStats, ToggleFlag};
use crate::ui::draw_studio_panels;
use crate::ui::thumb_cache::{ThumbRenderEnv, ThumbnailCache};

struct StudioApp {
    state: StudioState,
    thumbs: ThumbnailCache,
    loaded_dump: PathBuf,
    shell: Option<GpuWindowShell>,
    init_err: Option<AppError>,
}

/// Launches the interactive ACNH Wardrobe Explorer desktop studio window.
///
/// # Errors
///
/// Returns [`AppError`] if Fluent catalogs, Wayland/X11 event loop, or `wgpu` initialization fail.
pub(crate) fn run_studio_gui(dump_dir: PathBuf) -> Result<(), AppError> {
    let translator = Translator::new()?;
    let mut state = StudioState::new(dump_dir.clone(), translator);
    state.enable_session_persistence();
    let event_loop = EventLoop::new().map_err(|e| AppError::EventLoop(e.to_string()))?;
    let mut app = StudioApp {
        state,
        thumbs: ThumbnailCache::default(),
        loaded_dump: dump_dir,
        shell: None,
        init_err: None,
    };
    event_loop
        .run_app(&mut app)
        .map_err(|e| AppError::EventLoop(e.to_string()))?;
    if let Some(err) = app.init_err {
        return Err(err);
    }
    Ok(())
}

impl ApplicationHandler for StudioApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.shell.is_some() {
            return;
        }
        let title = self.state.tr(I18nKey::AppTitle).to_owned();
        match init_gpu_shell(event_loop, &title, &self.state.dump_root) {
            Ok(shell) => self.shell = Some(shell),
            Err(err) => {
                self.init_err = Some(err);
                event_loop.exit();
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(shell) = self.shell.as_mut() else {
            return;
        };
        if shell
            .egui_winit
            .on_window_event(&shell.window, &event)
            .repaint
        {
            shell.window.request_redraw();
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                let [w, h] = clamp_surface_extent(size.width, size.height);
                shell.surface_config.width = w;
                shell.surface_config.height = h;
                shell
                    .surface
                    .configure(&shell.render_state.device, &shell.surface_config);
                shell.window.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                sync_scene_if_dirty(
                    &mut self.state,
                    &mut self.thumbs,
                    &mut self.loaded_dump,
                    shell,
                );
                render_studio_frame(&mut self.state, &mut self.thumbs, shell);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(shell) = &self.shell
            && (needs_continuous_redraw(self.state.scene_dirty, self.state.turntable)
                || self.thumbs.has_pending())
        {
            shell.window.request_redraw();
        }
    }
}

fn sync_scene_if_dirty(
    state: &mut StudioState,
    thumbs: &mut ThumbnailCache,
    loaded_dump: &mut PathBuf,
    shell: &mut GpuWindowShell,
) {
    if *loaded_dump != state.dump_root {
        thumbs.clear();
        shell.viewport_gpu.reload_pedestal(
            &shell.render_state.device,
            &shell.render_state.queue,
            &state.dump_root,
        );
        loaded_dump.clone_from(&state.dump_root);
    }
    if !state.scene_dirty.is_on() {
        return;
    }
    state.scene_dirty = ToggleFlag::Off;
    state.persist_current_selection();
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
            shell.viewport_gpu.upload_character(
                &shell.render_state.device,
                &shell.render_state.queue,
                &loaded,
            );
        }
        Err(err) => {
            state.status_msg = format!("Scene load error: {err}");
        }
    }
}

fn render_studio_frame(
    state: &mut StudioState,
    thumbs: &mut ThumbnailCache,
    shell: &mut GpuWindowShell,
) {
    let thumb_env = ThumbRenderEnv {
        device: &shell.render_state.device,
        queue: &shell.render_state.queue,
        renderer: &shell.thumb_gpu,
        egui_ctx: &shell.egui_ctx,
    };
    thumbs.drain_pending(&thumb_env, state, 3);

    let raw_input = shell.egui_winit.take_egui_input(&shell.window);
    let tex_id = shell.viewport_gpu.texture_id();
    let mut vp_extent = [640_u32, 640_u32];
    let full_output = shell.egui_ctx.run_ui(raw_input, |root_ui| {
        vp_extent = draw_studio_panels(root_ui, state, thumbs, tex_id);
    });
    shell
        .egui_winit
        .handle_platform_output(&shell.window, full_output.platform_output);

    let surface_tex = match shell.surface.get_current_texture() {
        wgpu::CurrentSurfaceTexture::Success(tex) => tex,
        wgpu::CurrentSurfaceTexture::Suboptimal(tex) => {
            shell
                .surface
                .configure(&shell.render_state.device, &shell.surface_config);
            tex
        }
        _ => {
            shell
                .surface
                .configure(&shell.render_state.device, &shell.surface_config);
            return;
        }
    };
    present_egui_and_viewport(
        state,
        shell,
        PresentBundle {
            shapes: full_output.shapes,
            tex_delta: full_output.textures_delta,
            vp_extent,
            surface_tex,
        },
    );
}

const fn needs_continuous_redraw(dirty: ToggleFlag, turntable: ToggleFlag) -> bool {
    dirty.is_on() || turntable.is_on()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_continuous_redraw_tracks_dirty_and_turntable_flags() {
        assert!(!needs_continuous_redraw(ToggleFlag::Off, ToggleFlag::Off));
        assert!(needs_continuous_redraw(ToggleFlag::On, ToggleFlag::Off));
        assert!(needs_continuous_redraw(ToggleFlag::Off, ToggleFlag::On));
    }
}
