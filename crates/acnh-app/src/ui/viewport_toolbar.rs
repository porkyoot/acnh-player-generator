//! Central 3D viewport toolbar for camera framing, poses, and ACNH reaction expressions.

use acnh_core::{CharacterPose, FaceExpression};
use acnh_i18n::I18nKey;
use egui::{RichText, Ui};

use crate::camera::CameraPreset;
use crate::state::StudioState;
use crate::state_types::{ToggleFlag, expression_i18n_key, pose_i18n_key};
use crate::theme_adapter::muted_text_color;

/// Renders camera preset controls, skeletal pose chips, and facial expression reaction chips.
pub(crate) fn draw_viewport_toolbar(ui: &mut Ui, state: &mut StudioState) {
    draw_camera_row(ui, state);
    draw_pose_row(ui, state);
    draw_expression_row(ui, state);
}

fn draw_camera_row(ui: &mut Ui, state: &mut StudioState) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for (preset, key) in [
            (CameraPreset::Front, I18nKey::CamFront),
            (CameraPreset::Side, I18nKey::CamSide),
            (CameraPreset::Back, I18nKey::CamBack),
            (CameraPreset::Face, I18nKey::CamFace),
            (CameraPreset::Reset, I18nKey::CamReset),
        ] {
            if ui.button(state.tr(key).to_owned()).clicked() {
                state.camera.apply_preset(preset);
            }
        }
        ui.separator();
        let grid_lbl = state.tr(I18nKey::ViewGrid).to_owned();
        if ui.selectable_label(state.grid.is_on(), grid_lbl).clicked() {
            state.grid.flip();
        }
        let spin_lbl = state.tr(I18nKey::ViewTurntable).to_owned();
        if ui
            .selectable_label(state.turntable.is_on(), spin_lbl)
            .clicked()
        {
            state.turntable.flip();
        }
    });
}

fn draw_pose_row(ui: &mut Ui, state: &mut StudioState) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        ui.label(RichText::new(state.tr(I18nKey::PoseLabel)).color(muted_text_color()));
        for &pose in CharacterPose::ALL {
            let active = state.outfit.pose == pose;
            let lbl = state.tr(pose_i18n_key(pose)).to_owned();
            if ui.selectable_label(active, lbl).clicked() && !active {
                state.outfit.pose = pose;
                state.scene_dirty = ToggleFlag::On;
            }
        }
    });
}

fn draw_expression_row(ui: &mut Ui, state: &mut StudioState) {
    let current = active_expression(&state.outfit.face);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        ui.label(RichText::new(state.tr(I18nKey::ExprLabel)).color(muted_text_color()));
        for &expr in FaceExpression::ALL {
            let active = current == Some(expr);
            let lbl = state.tr(expression_i18n_key(expr)).to_owned();
            if ui.selectable_label(active, lbl).clicked() && !active {
                expr.apply_to(&mut state.outfit.face);
                state.scene_dirty = ToggleFlag::On;
            }
        }
    });
}

fn active_expression(face: &acnh_core::FaceConfig) -> Option<FaceExpression> {
    FaceExpression::matching(face.eye_frame, face.mouth_frame)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_expression_detects_matching_preset_and_custom_frames() {
        let mut face = acnh_core::FaceConfig::default();
        assert_eq!(active_expression(&face), Some(FaceExpression::Neutral));
        FaceExpression::Joy.apply_to(&mut face);
        assert_eq!(active_expression(&face), Some(FaceExpression::Joy));
        face.eye_frame = 15;
        face.mouth_frame = 4;
        assert_eq!(active_expression(&face), None);
    }
}
