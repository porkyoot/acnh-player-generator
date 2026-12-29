//! Central 3D viewport `egui` panel handling orbit, pan, scroll zoom, and turntable spin.

use egui::{CentralPanel, Context, Image, PointerButton, Sense, Ui, Vec2};

use crate::state::StudioState;
use crate::ui::viewport_toolbar::draw_viewport_toolbar;

/// Draws the central 3D character viewport panel and returns its target physical `[width, height]`.
pub(crate) fn draw_central_viewport(
    root_ui: &mut Ui,
    state: &mut StudioState,
    viewport_tex_id: egui::TextureId,
) -> [u32; 2] {
    let mut pixel_extent = [640_u32, 640_u32];
    CentralPanel::default().show(root_ui, |ui| {
        draw_viewport_toolbar(ui, state);
        ui.separator();

        let avail = ui.available_size();
        let draw_size = Vec2::new(avail.x.max(64.0), avail.y.max(64.0));
        let ppp = ui.ctx().pixels_per_point();
        pixel_extent = [
            points_to_pixel_dim(draw_size.x, ppp),
            points_to_pixel_dim(draw_size.y, ppp),
        ];

        let img = Image::new((viewport_tex_id, draw_size)).sense(Sense::click_and_drag());
        let resp = ui.add(img);
        apply_viewport_interactions(ui.ctx(), &resp, state);
    });
    pixel_extent
}

fn apply_viewport_interactions(ctx: &Context, resp: &egui::Response, state: &mut StudioState) {
    if resp.dragged_by(PointerButton::Primary) {
        let delta = resp.drag_delta();
        state.camera.orbit(delta.x, delta.y);
    } else if resp.dragged_by(PointerButton::Secondary) || resp.dragged_by(PointerButton::Middle) {
        let delta = resp.drag_delta();
        state.camera.pan(delta.x, delta.y);
    }

    if resp.hovered() {
        let scroll_y = ctx.input(|inp| inp.smooth_scroll_delta.y);
        if scroll_y.abs() > 0.01 {
            state.camera.zoom(scroll_y);
        }
    }

    if state.turntable.is_on() {
        state.camera.yaw_rad += 0.012;
        ctx.request_repaint();
    }
}

fn points_to_pixel_dim(points: f32, pixels_per_point: f32) -> u32 {
    let scaled = (points.max(64.0) * pixels_per_point.clamp(0.5, 4.0)).clamp(64.0, 4096.0);
    let mut approx = 64_u32;
    while approx + 16 <= 4096 && f32::from(u16::try_from(approx + 16).unwrap_or(4096)) <= scaled {
        approx += 16;
    }
    while approx < 4096 && f32::from(u16::try_from(approx + 1).unwrap_or(4096)) <= scaled {
        approx += 1;
    }
    approx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_to_pixel_dim_scales_with_hidpi_and_clamps() {
        assert_eq!(points_to_pixel_dim(10.0, 1.0), 64);
        assert_eq!(points_to_pixel_dim(500.0, 1.5), 750);
        assert_eq!(points_to_pixel_dim(5000.0, 2.0), 4096);
    }
}
