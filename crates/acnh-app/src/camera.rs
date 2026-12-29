//! Interactive 3D orbit/pan/zoom camera centered on the ACNH player model.

use std::f32::consts::{FRAC_PI_2, PI};

use glam::camera::rh::{proj::directx::perspective, view::look_at_mat4};
use glam::{Mat4, Vec3};

/// Quick-snap camera framing presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraPreset {
    /// Full-body front framing (`+Z` looking toward origin).
    Front,
    /// Full-body right-profile framing (`+X`).
    Side,
    /// Full-body rear framing (`-Z`, ideal for backpacks).
    Back,
    /// Close-up framing on head, hair, glasses, and face expressions.
    Face,
    /// Default slight 3/4 studio hero angle.
    Reset,
}

/// Spherical orbit camera around `target`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrbitCamera {
    /// World-space look-at pivot (`PlayerBody` spans `Y = 0.0..15.5`).
    pub target: Vec3,
    /// Horizontal orbit angle in radians (`0.0` = front `+Z`).
    pub yaw_rad: f32,
    /// Vertical elevation angle in radians.
    pub pitch_rad: f32,
    /// Distance from `target`.
    pub distance: f32,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self {
            target: Vec3::new(0.0, 7.2, 0.0),
            yaw_rad: 0.28,
            pitch_rad: 0.16,
            distance: 33.5,
        }
    }
}

impl OrbitCamera {
    /// Rotates camera horizontally and vertically from mouse drag deltas (in points).
    pub fn orbit(&mut self, delta_x: f32, delta_y: f32) {
        self.yaw_rad -= delta_x * 0.011;
        let limit = FRAC_PI_2 - 0.08;
        self.pitch_rad = (self.pitch_rad + delta_y * 0.011).clamp(-limit, limit);
    }

    /// Pans the look-at `target` parallel to the camera's screen plane.
    pub fn pan(&mut self, delta_x: f32, delta_y: f32) {
        let eye = self.eye_position();
        let forward = (self.target - eye).normalize_or_zero();
        let right = forward.cross(Vec3::Y).normalize_or_zero();
        let up = right.cross(forward).normalize_or_zero();
        let scale = self.distance * 0.0022;
        self.target += (-right * delta_x + up * delta_y) * scale;
    }

    /// Zooms camera distance smoothly from mouse scroll delta.
    pub fn zoom(&mut self, scroll_y: f32) {
        let factor = (1.0 - scroll_y * 0.0018).clamp(0.75, 1.35);
        self.distance = (self.distance * factor).clamp(5.0, 75.0);
    }

    /// Snaps the camera to a named studio preset.
    pub fn apply_preset(&mut self, preset: CameraPreset) {
        match preset {
            CameraPreset::Front => {
                self.target = Vec3::new(0.0, 7.2, 0.0);
                self.yaw_rad = 0.0;
                self.pitch_rad = 0.14;
                self.distance = 33.5;
            }
            CameraPreset::Side => {
                self.target = Vec3::new(0.0, 7.2, 0.0);
                self.yaw_rad = FRAC_PI_2;
                self.pitch_rad = 0.14;
                self.distance = 33.5;
            }
            CameraPreset::Back => {
                self.target = Vec3::new(0.0, 7.2, 0.0);
                self.yaw_rad = PI;
                self.pitch_rad = 0.14;
                self.distance = 33.5;
            }
            CameraPreset::Face => {
                self.target = Vec3::new(0.0, 11.6, 0.4);
                self.yaw_rad = 0.14;
                self.pitch_rad = 0.06;
                self.distance = 13.0;
            }
            CameraPreset::Reset => *self = Self::default(),
        }
    }

    /// Computes the world-space camera eye position.
    #[must_use]
    pub fn eye_position(self) -> Vec3 {
        let cos_p = self.pitch_rad.cos();
        let offset = Vec3::new(
            self.distance * cos_p * self.yaw_rad.sin(),
            self.distance * self.pitch_rad.sin(),
            self.distance * cos_p * self.yaw_rad.cos(),
        );
        self.target + offset
    }

    /// Builds the combined right-handed `wgpu` perspective `Projection * View` matrix.
    #[must_use]
    pub fn view_proj(self, aspect_ratio: f32) -> Mat4 {
        let safe_aspect = aspect_ratio.max(0.1);
        let view = look_at_mat4(self.eye_position(), self.target, Vec3::Y);
        let proj = perspective(38.0_f32.to_radians(), safe_aspect, 0.2, 250.0);
        proj * view
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orbit_pan_zoom_and_presets_stay_bounded_and_finite() {
        let mut cam = OrbitCamera::default();
        let start_eye = cam.eye_position();
        cam.orbit(50.0, 5000.0);
        assert!(cam.pitch_rad < FRAC_PI_2);
        assert_ne!(cam.eye_position(), start_eye);

        cam.zoom(1000.0);
        assert!(cam.distance >= 5.0);
        cam.pan(10.0, -5.0);
        assert!(cam.view_proj(1.6).is_finite());

        cam.apply_preset(CameraPreset::Face);
        assert!((cam.distance - 13.0).abs() < 1e-4);
        cam.apply_preset(CameraPreset::Back);
        assert!((cam.yaw_rad - PI).abs() < 1e-4);
        cam.apply_preset(CameraPreset::Reset);
        assert_eq!(cam, OrbitCamera::default());
    }
}
