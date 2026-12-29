//! Central 3D viewport toolbar for camera framing, poses, and ACNH reaction expressions.

use acnh_core::{CharacterPose, FaceExpression};
use acnh_i18n::I18nKey;
use egui::Ui;
use egui_material_icons::icons;

use crate::camera::CameraPreset;
use crate::state::StudioState;
use crate::state_types::{ToggleFlag, expression_i18n_key, pose_i18n_key};
use crate::ui::icons::{
    IconChip, camera_preset_icon, draw_icon_hint, expression_icon, icon_action_button,
    icon_toggle_chip, pose_icon,
};

/// Renders camera preset controls, skeletal pose chips, and facial expression reaction chips.
pub(crate) fn draw_viewport_toolbar(ui: &mut Ui, state: &mut StudioState) {
    draw_camera_row(ui, state);
    draw_pose_row(ui, state);
    draw_expression_row(ui, state);
}

fn draw_camera_row(ui: &mut Ui, state: &mut StudioState) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        for (preset, key) in [
            (CameraPreset::Front, I18nKey::CamFront),
            (CameraPreset::Side, I18nKey::CamSide),
            (CameraPreset::Back, I18nKey::CamBack),
            (CameraPreset::Face, I18nKey::CamFace),
            (CameraPreset::Reset, I18nKey::CamReset),
        ] {
            let tip = state.tr(key).to_owned();
            if icon_action_button(ui, camera_preset_icon(preset), &tip, state).clicked() {
                state.camera.apply_preset(preset);
            }
        }
        ui.separator();
        let grid_tip = state.tr(I18nKey::ViewGrid).to_owned();
        if icon_toggle_chip(
            ui,
            IconChip {
                icon: icons::ICON_GRID_ON,
                active: state.grid.is_on(),
                tooltip: &grid_tip,
            },
            state,
        )
        .clicked()
        {
            state.grid.flip();
        }
        let spin_tip = state.tr(I18nKey::ViewTurntable).to_owned();
        if icon_toggle_chip(
            ui,
            IconChip {
                icon: icons::ICON_360,
                active: state.turntable.is_on(),
                tooltip: &spin_tip,
            },
            state,
        )
        .clicked()
        {
            state.turntable.flip();
        }
    });
}

#[derive(Clone, Copy)]
struct ChipRowSpec<T: Copy + 'static> {
    header_icon: egui_material_icons::MaterialIcon,
    header_key: I18nKey,
    items: &'static [T],
    active: Option<T>,
}

fn draw_icon_chip_row<T: Copy + PartialEq>(
    ui: &mut Ui,
    state: &mut StudioState,
    spec: ChipRowSpec<T>,
    meta: impl Fn(T) -> (egui_material_icons::MaterialIcon, I18nKey),
) -> Option<T> {
    let mut selected = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let header_tip = state.tr(spec.header_key).to_owned();
        draw_icon_hint(ui, spec.header_icon, &header_tip, state);
        for &item in spec.items {
            let (icon, label_key) = meta(item);
            let active = spec.active == Some(item);
            let tip = state.tr(label_key).to_owned();
            if icon_toggle_chip(
                ui,
                IconChip {
                    icon,
                    active,
                    tooltip: &tip,
                },
                state,
            )
            .clicked()
                && !active
            {
                selected = Some(item);
            }
        }
    });
    selected
}

fn draw_pose_row(ui: &mut Ui, state: &mut StudioState) {
    let spec = ChipRowSpec {
        header_icon: icons::ICON_DIRECTIONS_RUN,
        header_key: I18nKey::PoseLabel,
        items: CharacterPose::ALL,
        active: Some(state.outfit.pose),
    };
    if let Some(pose) = draw_icon_chip_row(ui, state, spec, |p| (pose_icon(p), pose_i18n_key(p))) {
        state.outfit.pose = pose;
        state.scene_dirty = ToggleFlag::On;
    }
}

fn draw_expression_row(ui: &mut Ui, state: &mut StudioState) {
    let spec = ChipRowSpec {
        header_icon: icons::ICON_MOOD,
        header_key: I18nKey::ExprLabel,
        items: FaceExpression::ALL,
        active: active_expression(&state.outfit.face),
    };
    if let Some(expr) = draw_icon_chip_row(ui, state, spec, |e| {
        (expression_icon(e), expression_i18n_key(e))
    }) {
        expr.apply_to(&mut state.outfit.face);
        state.scene_dirty = ToggleFlag::On;
    }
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
