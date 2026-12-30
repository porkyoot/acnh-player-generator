//! Saved outfits library UI section for naming, saving, loading, and deleting presets.

use acnh_i18n::I18nKey;
use egui::{Align, Label, Layout, RichText, TextEdit, Ui};
use egui_material_icons::icons;

use crate::state::StudioState;
use crate::theme_adapter::palette_for;
use crate::ui::icons::{icon_action_button, icon_small_button};

enum PresetAction {
    Load(String),
    Delete(String),
}

/// Renders the Saved Outfits controls (save current selection + load/delete saved presets).
pub(crate) fn draw_saved_outfits_section(ui: &mut Ui, state: &mut StudioState) {
    ui.heading(state.tr(I18nKey::PresetsSection).to_owned());

    let hint = state.tr(I18nKey::PresetsNameHint).to_owned();
    let save_lbl = state.tr(I18nKey::PresetsSave).to_owned();
    ui.horizontal(|ui| {
        let input_w = preset_input_width(ui.available_width());
        let resp = ui.add(
            TextEdit::singleline(&mut state.preset_name_input)
                .hint_text(hint)
                .desired_width(input_w),
        );
        let submit = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if icon_action_button(ui, icons::ICON_SAVE, &save_lbl, state).clicked() || submit {
            state.save_named_preset();
        }
    });

    if state.outfit_library.preset_count() == 0 {
        ui.label(
            RichText::new(state.tr(I18nKey::PresetsEmpty))
                .color(palette_for(state.theme_mode).text_muted)
                .size(11.5),
        );
        return;
    }
    draw_preset_rows(ui, state);
}

fn draw_preset_rows(ui: &mut Ui, state: &mut StudioState) {
    let load_lbl = state.tr(I18nKey::PresetsLoad).to_owned();
    let del_lbl = state.tr(I18nKey::PresetsDelete).to_owned();
    let names = state.outfit_library.preset_names();
    let mut action: Option<PresetAction> = None;

    for name in names {
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icon_small_button(ui, icons::ICON_DELETE, &del_lbl, state).clicked() {
                    action = Some(PresetAction::Delete(name.clone()));
                }
                if icon_small_button(ui, icons::ICON_FOLDER_OPEN, &load_lbl, state).clicked() {
                    action = Some(PresetAction::Load(name.clone()));
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(Label::new(RichText::new(&name).size(12.0)).truncate())
                        .on_hover_text(&name);
                });
            });
        });
    }

    match action {
        Some(PresetAction::Load(name)) => state.load_named_preset(&name),
        Some(PresetAction::Delete(name)) => state.delete_named_preset(&name),
        None => {}
    }
}

fn preset_input_width(available_width: f32) -> f32 {
    (available_width - 78.0).max(96.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_input_width_reserves_button_space_and_clamps_minimum() {
        assert!((preset_input_width(260.0) - 182.0).abs() < 1e-4);
        assert!((preset_input_width(120.0) - 96.0).abs() < 1e-4);
    }
}
