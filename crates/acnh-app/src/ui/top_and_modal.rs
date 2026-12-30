//! Top navigation bar, bottom status bar, 3D viewport camera overlay, and `.glb` export modal.

use acnh_i18n::{I18nKey, Locale};
use acnh_tokens::{CORNER_RADIUS_MD, SPACING_MD, SPACING_SM};
use egui::{
    Align, Button, Context, CornerRadius, Frame, Id, Layout, Modal, Panel, RichText, Stroke,
    TextEdit, Ui, Vec2,
};
use egui_material_icons::icons;

use crate::state::StudioState;
use crate::state_types::{ExportModalState, SceneStats};
use crate::theme_adapter::{ThemeMode, palette_for};
use crate::ui::icons::{
    IconChip, attach_a11y_toast, draw_icon_hint, icon_action_button, icon_glyph, icon_toggle_chip,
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
                let dump_tip = state.tr(I18nKey::TopDumpLabel).to_owned();
                draw_icon_hint(ui, icons::ICON_FOLDER_OPEN, &dump_tip, state);
                let path_edit = TextEdit::singleline(&mut state.dump_input).desired_width(210.0);
                ui.add(path_edit);
                let reload_tip = state.tr(I18nKey::TopReload).to_owned();
                if icon_action_button(ui, icons::ICON_REFRESH, &reload_tip, state).clicked() {
                    state.reload_catalog();
                }
                let reset_tip = state.tr(I18nKey::TopResetOutfit).to_owned();
                if icon_action_button(ui, icons::ICON_RESTART_ALT, &reset_tip, state).clicked() {
                    state.reset_outfit();
                }
                draw_top_bar_right_controls(ui, state);
            });
        });
}

fn draw_top_bar_right_controls(ui: &mut Ui, state: &mut StudioState) {
    let pal = palette_for(state.theme_mode);
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = SPACING_SM;
        let export_tip = state.tr(I18nKey::TopExportGlb).to_owned();
        let export_resp = ui.add(
            Button::new(icon_glyph(icons::ICON_DOWNLOAD, true, 18.0).color(pal.on_accent))
                .fill(pal.accent)
                .corner_radius(CornerRadius::same(6))
                .min_size(Vec2::new(34.0, 28.0)),
        );
        attach_a11y_toast(&export_resp, state, icons::ICON_DOWNLOAD, &export_tip);
        if export_resp.clicked() {
            state.export_modal = ExportModalState::Open {
                path_text: String::from("exports/player_outfit.glb"),
            };
        }
        ui.separator();
        draw_theme_and_lang_buttons(ui, state);
    });
}

fn draw_theme_and_lang_buttons(ui: &mut Ui, state: &mut StudioState) {
    let is_dark = state.theme_mode == ThemeMode::Dark;
    let (icon, tip_key) = if is_dark {
        (icons::ICON_LIGHT_MODE, I18nKey::TopThemeLight)
    } else {
        (icons::ICON_DARK_MODE, I18nKey::TopThemeDark)
    };
    let theme_tip = state.tr(tip_key).to_owned();
    let theme_chip = IconChip {
        icon,
        active: is_dark,
        tooltip: &theme_tip,
    };
    if icon_toggle_chip(ui, theme_chip, state).clicked() {
        state.theme_mode = state.theme_mode.toggle();
        ui.ctx().set_theme(state.theme_mode.egui_theme());
    }
    let arrow = if state.locale == Locale::En {
        "EN → FR"
    } else {
        "FR → EN"
    };
    let lang_tip = format!("{} ({arrow})", state.tr(I18nKey::TopLangToggle));
    let lang_chip = IconChip {
        icon: icons::ICON_TRANSLATE,
        active: state.locale == Locale::Fr,
        tooltip: &lang_tip,
    };
    if icon_toggle_chip(ui, lang_chip, state).clicked() {
        state.locale = match state.locale {
            Locale::En => Locale::Fr,
            Locale::Fr => Locale::En,
        };
    }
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
                    let pal = palette_for(state.theme_mode);
                    ui.label(RichText::new(summary).color(pal.text_muted).size(12.0));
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
    let pal = palette_for(state.theme_mode);
    let modal_resp = Modal::new(Id::NULL.with("export_glb_modal"))
        .frame(export_modal_frame(state.theme_mode))
        .show(ctx, |ui| {
            ui.set_width(380.0);
            ui.spacing_mut().item_spacing.y = SPACING_MD;
            ui.heading(title);
            ui.label(path_lbl);
            ui.add(TextEdit::singleline(&mut path_text).desired_width(f32::INFINITY));
            ui.horizontal(|ui| {
                let confirm_txt = RichText::new(confirm_lbl).strong().color(pal.on_accent);
                if ui.add(Button::new(confirm_txt).fill(pal.accent)).clicked() {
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

fn export_modal_frame(mode: ThemeMode) -> Frame {
    let pal = palette_for(mode);
    Frame::NONE
        .fill(pal.card)
        .stroke(Stroke::new(1.5, pal.border))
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
