//! Right character customization inspector (skin, hair, face, slots, saved outfits, tweaks).

use acnh_i18n::I18nKey;
use acnh_tokens::{
    EYE_COLORS, HAIR_COLORS, PANEL_RIGHT_WIDTH_PX, SKIN_TONES, SPACING_SM, SPACING_XS, TintPreset,
};
use egui::{Button, Panel, ScrollArea, Stroke, Ui, Vec2};
use egui_material_icons::icons;

use crate::state::StudioState;
use crate::state_types::ToggleFlag;
use crate::theme_adapter::{ThemeMode, palette_for, swatch_color32};
use crate::ui::face_selectors::draw_face_selectors;
use crate::ui::icons::draw_icon_hint;
use crate::ui::presets_panel::draw_saved_outfits_section;
use crate::ui::slots_panel::{draw_equipped_slots, draw_slot_tweak_section};
use crate::ui::thumb_cache::ThumbnailCache;

/// Renders the right character & equipped-slots inspector panel.
pub(crate) fn draw_inspector_panel(
    root_ui: &mut Ui,
    state: &mut StudioState,
    thumbs: &mut ThumbnailCache,
) {
    Panel::right("character_inspector_panel")
        .default_size(PANEL_RIGHT_WIDTH_PX)
        .min_size(270.0)
        .show(root_ui, |ui| {
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = SPACING_SM;
                    ui.heading(state.tr(I18nKey::CharSectionBase).to_owned());
                    draw_tint_swatches(ui, state);
                    draw_face_selectors(ui, state, thumbs);
                    ui.separator();
                    ui.heading(state.tr(I18nKey::CharSectionSlots).to_owned());
                    draw_equipped_slots(ui, state, thumbs);
                    ui.separator();
                    draw_saved_outfits_section(ui, state);
                    ui.separator();
                    draw_slot_tweak_section(ui, state);
                });
        });
}

fn draw_tint_swatches(ui: &mut Ui, state: &mut StudioState) {
    let skin_lbl = state.tr(I18nKey::CharSkinTone).to_owned();
    draw_icon_hint(ui, icons::ICON_PALETTE, &skin_lbl, state);
    let skin_idx = state.outfit.face.skin_tone_idx;
    if let Some((idx, rgb)) = render_swatch_grid(ui, &SKIN_TONES, skin_idx, state.theme_mode) {
        let face = &mut state.outfit.face;
        face.skin_tone_idx = idx;
        face.skin_rgb = rgb;
        state.scene_dirty = ToggleFlag::On;
    }

    ui.add_space(SPACING_XS);
    let hair_lbl = state.tr(I18nKey::CharHairColor).to_owned();
    draw_icon_hint(ui, icons::ICON_CONTENT_CUT, &hair_lbl, state);
    let hair_idx = state.outfit.face.hair_color_idx;
    if let Some((idx, rgb)) = render_swatch_grid(ui, &HAIR_COLORS, hair_idx, state.theme_mode) {
        let face = &mut state.outfit.face;
        face.hair_color_idx = idx;
        face.hair_rgb = rgb;
        state.scene_dirty = ToggleFlag::On;
    }

    ui.add_space(SPACING_XS);
    let eye_lbl = state.tr(I18nKey::CharEyeColor).to_owned();
    draw_icon_hint(ui, icons::ICON_VISIBILITY, &eye_lbl, state);
    let eye_idx = state.outfit.face.eye_color_idx;
    if let Some((idx, rgb)) = render_swatch_grid(ui, &EYE_COLORS, eye_idx, state.theme_mode) {
        let face = &mut state.outfit.face;
        face.eye_color_idx = idx;
        face.eye_rgb = rgb;
        state.scene_dirty = ToggleFlag::On;
    }
}

fn render_swatch_grid(
    ui: &mut Ui,
    presets: &[TintPreset],
    selected_idx: usize,
    mode: ThemeMode,
) -> Option<(usize, [f32; 3])> {
    let mut chosen = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        for (idx, preset) in presets.iter().enumerate() {
            let stroke = swatch_border_stroke(idx == selected_idx, mode);
            let btn = Button::new("")
                .fill(swatch_color32(preset.rgb))
                .stroke(stroke)
                .min_size(Vec2::new(26.0, 20.0));
            if ui.add(btn).on_hover_text(preset.id).clicked() {
                chosen = Some((idx, preset.rgb));
            }
        }
    });
    chosen
}

fn swatch_border_stroke(selected: bool, mode: ThemeMode) -> Stroke {
    let pal = palette_for(mode);
    if selected {
        Stroke::new(2.6, pal.text_primary)
    } else {
        Stroke::new(1.0, pal.border)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swatch_border_stroke_thickens_for_selected_tint() {
        assert!(
            swatch_border_stroke(true, ThemeMode::Light).width
                > swatch_border_stroke(false, ThemeMode::Light).width
        );
        assert_ne!(
            swatch_border_stroke(true, ThemeMode::Light).color,
            swatch_border_stroke(true, ThemeMode::Dark).color
        );
    }
}
