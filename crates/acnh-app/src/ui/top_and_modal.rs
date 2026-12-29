//! Top navigation bar, bottom status bar, 3D viewport camera overlay, and `.glb` export modal.

use acnh_i18n::{I18nKey, Locale};
use acnh_tokens::{CORNER_RADIUS_MD, SPACING_MD, SPACING_SM};
use egui::{
    Align, Button, Context, CornerRadius, Frame, Id, Layout, Modal, Panel, RichText, Stroke,
    TextEdit, Ui,
};

use crate::state::StudioState;
use crate::state_types::{ExportModalState, SceneStats};
use crate::theme_adapter::{
    accent_fill, border_subtle_color, card_fill, muted_text_color, text_on_accent_color,
};

/// Renders the top studio header bar (title, dump path reload, reset, EN/FR, Export `.glb`).
pub(crate) fn draw_top_bar(root_ui: &mut Ui, state: &mut StudioState) {
    Panel::top("studio_top_bar")
        .exact_size(42.0)
        .show(root_ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = SPACING_SM;
                ui.label(
                    RichText::new(state.tr(I18nKey::AppTitle))
                        .strong()
                        .size(15.5),
                );
                ui.separator();
                ui.label(RichText::new(state.tr(I18nKey::TopDumpLabel)).color(muted_text_color()));
                let path_edit = TextEdit::singleline(&mut state.dump_input).desired_width(210.0);
                ui.add(path_edit);
                if ui.button(state.tr(I18nKey::TopReload).to_owned()).clicked() {
                    state.reload_catalog();
                }
                if ui
                    .button(state.tr(I18nKey::TopResetOutfit).to_owned())
                    .clicked()
                {
                    state.reset_outfit();
                }
                draw_top_bar_right_controls(ui, state);
            });
        });
}

fn draw_top_bar_right_controls(ui: &mut Ui, state: &mut StudioState) {
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = SPACING_SM;
        let export_txt = RichText::new(state.tr(I18nKey::TopExportGlb))
            .strong()
            .color(text_on_accent_color());
        if ui
            .add(Button::new(export_txt).fill(accent_fill()))
            .clicked()
        {
            state.export_modal = ExportModalState::Open {
                path_text: String::from("exports/player_outfit.glb"),
            };
        }
        ui.separator();
        if ui
            .selectable_label(state.locale == Locale::Fr, "FR")
            .clicked()
        {
            state.locale = Locale::Fr;
        }
        if ui
            .selectable_label(state.locale == Locale::En, "EN")
            .clicked()
        {
            state.locale = Locale::En;
        }
    });
}

/// Renders the bottom status bar displaying catalog size, mesh/joint counters, and messages.
pub(crate) fn draw_bottom_bar(root_ui: &mut Ui, state: &StudioState) {
    Panel::bottom("studio_bottom_bar")
        .exact_size(26.0)
        .show(root_ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.label(&state.status_msg);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let summary = format_scene_metrics(state.stats, state.outfit.slots.len());
                    ui.label(RichText::new(summary).color(muted_text_color()).size(12.0));
                });
            });
        });
}

/// Renders the `.glb` export path dialog when [`ExportModalState::Open`].
pub(crate) fn draw_export_modal(ctx: &Context, state: &mut StudioState) {
    let ExportModalState::Open { mut path_text } = state.export_modal.clone() else {
        return;
    };

    let title = state.tr(I18nKey::ExportModalTitle).to_owned();
    let path_lbl = state.tr(I18nKey::ExportPathLabel).to_owned();
    let confirm_lbl = state.tr(I18nKey::ExportConfirm).to_owned();
    let cancel_lbl = state.tr(I18nKey::ExportCancel).to_owned();

    let mut action = ModalAction::KeepOpen;
    let modal_resp = Modal::new(Id::NULL.with("export_glb_modal"))
        .frame(export_modal_frame())
        .show(ctx, |ui| {
            ui.set_width(380.0);
            ui.spacing_mut().item_spacing.y = SPACING_MD;
            ui.heading(title);
            ui.label(path_lbl);
            ui.add(TextEdit::singleline(&mut path_text).desired_width(f32::INFINITY));
            ui.horizontal(|ui| {
                let confirm_txt = RichText::new(confirm_lbl)
                    .strong()
                    .color(text_on_accent_color());
                if ui
                    .add(Button::new(confirm_txt).fill(accent_fill()))
                    .clicked()
                {
                    action = ModalAction::Confirm;
                }
                if ui.button(cancel_lbl).clicked() {
                    action = ModalAction::Cancel;
                }
            });
        });
    if modal_resp.should_close() {
        action = ModalAction::Cancel;
    }
    apply_modal_outcome(state, path_text, action);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ModalAction {
    KeepOpen,
    Confirm,
    Cancel,
}

fn export_modal_frame() -> Frame {
    Frame::NONE
        .fill(card_fill(false))
        .stroke(Stroke::new(1.5, border_subtle_color()))
        .corner_radius(CornerRadius::same(CORNER_RADIUS_MD))
        .inner_margin(18.0)
}

fn apply_modal_outcome(state: &mut StudioState, path_text: String, action: ModalAction) {
    match action {
        ModalAction::Cancel => state.export_modal = ExportModalState::Closed,
        ModalAction::Confirm => {
            state.export_modal = ExportModalState::Open {
                path_text: path_text.clone(),
            };
            state.run_glb_export(&path_text);
        }
        ModalAction::KeepOpen => state.export_modal = ExportModalState::Open { path_text },
    }
}

fn format_scene_metrics(stats: SceneStats, equipped_slots: usize) -> String {
    format!(
        "Slots: {equipped_slots} | Meshes: {} | Tris: {} | Joints: {}",
        stats.meshes, stats.triangles, stats.joints
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_scene_metrics_reports_all_counters() {
        let text = format_scene_metrics(
            SceneStats {
                meshes: 14,
                triangles: 6820,
                joints: 52,
            },
            4,
        );
        assert!(text.contains("Slots: 4"));
        assert!(text.contains("Meshes: 14"));
        assert!(text.contains("Tris: 6820"));
        assert!(text.contains("Joints: 52"));
    }
}
