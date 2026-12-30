//! Equipped wardrobe slots list and per-slot transform fine-tune sliders.

use acnh_core::{SlotVisibility, TransformTweak, WardrobeSlot};
use acnh_i18n::I18nKey;
use egui::{Align, CornerRadius, Image, Label, Layout, RichText, Slider, Ui, Vec2};
use egui_material_icons::icons;

use crate::state::StudioState;
use crate::state_types::{ToggleFlag, category_i18n_key};
use crate::theme_adapter::palette_for;
use crate::ui::icons::{
    IconChip, category_icon, icon_action_button, icon_small_button, icon_toggle_chip,
};
use crate::ui::thumb_cache::ThumbnailCache;

/// Renders all 9 [`WardrobeSlot`] rows with thumbnail previews, visibility, and remove controls.
pub(crate) fn draw_equipped_slots(
    ui: &mut Ui,
    state: &mut StudioState,
    thumbs: &mut ThumbnailCache,
) {
    for &slot in WardrobeSlot::ALL {
        draw_single_slot_row(ui, state, thumbs, slot);
    }
}

fn draw_single_slot_row(
    ui: &mut Ui,
    state: &mut StudioState,
    thumbs: &mut ThumbnailCache,
    slot: WardrobeSlot,
) {
    let slot_name = state.tr(category_i18n_key(slot.to_category())).to_owned();
    let empty_lbl = state.tr(I18nKey::SlotEmpty).to_owned();
    let equipped_info = state
        .outfit
        .slots
        .get(&slot)
        .map(|s| (s.variant_id.clone(), s.visibility));
    let thumb_id = equipped_info
        .as_ref()
        .and_then(|(id, _)| resolve_slot_thumb(state, thumbs, id));

    ui.horizontal(|ui| {
        let active = state.selected_slot == slot;
        if icon_toggle_chip(
            ui,
            IconChip {
                icon: category_icon(slot.to_category()),
                active,
                tooltip: &slot_name,
            },
            state,
        )
        .clicked()
        {
            state.selected_slot = slot;
        }
        if let Some((var_id, vis)) = equipped_info {
            let row = EquippedRowView {
                slot,
                var_id: &var_id,
                vis,
                thumb_id,
            };
            draw_equipped_slot_controls(ui, state, row);
        } else {
            ui.label(
                RichText::new(empty_lbl)
                    .color(palette_for(state.theme_mode).text_muted)
                    .size(11.5),
            );
        }
    });
}

#[derive(Clone, Copy)]
struct EquippedRowView<'a> {
    slot: WardrobeSlot,
    var_id: &'a str,
    vis: SlotVisibility,
    thumb_id: Option<egui::TextureId>,
}

fn resolve_slot_thumb(
    state: &StudioState,
    thumbs: &mut ThumbnailCache,
    var_id: &str,
) -> Option<egui::TextureId> {
    let (_, var) = state.catalog.find_variant(var_id)?;
    let clone = var.clone();
    thumbs
        .get_or_queue(state.outfit.face.hair_color_idx, &clone)
        .map(egui::TextureHandle::id)
}

fn draw_equipped_slot_controls(ui: &mut Ui, state: &mut StudioState, row: EquippedRowView<'_>) {
    let show_lbl = state.tr(I18nKey::SlotShow).to_owned();
    let hide_lbl = state.tr(I18nKey::SlotHide).to_owned();
    let rem_lbl = state.tr(I18nKey::SlotRemove).to_owned();
    let short = compact_variant_label(row.var_id, 18);
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        if icon_small_button(ui, icons::ICON_CLOSE, &rem_lbl, state).clicked() {
            state.outfit.unequip(row.slot);
            state.scene_dirty = ToggleFlag::On;
        }
        let vis_lbl = visibility_action_label(row.vis, &show_lbl, &hide_lbl);
        let vis_icon = match row.vis {
            SlotVisibility::Visible => icons::ICON_VISIBILITY,
            SlotVisibility::Hidden => icons::ICON_VISIBILITY_OFF,
        };
        if icon_small_button(ui, vis_icon, vis_lbl, state).clicked() {
            state.outfit.toggle_visibility(row.slot);
            state.scene_dirty = ToggleFlag::On;
        }
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            if let Some(tid) = row.thumb_id {
                ui.add(Image::new((tid, Vec2::splat(22.0))).corner_radius(CornerRadius::same(4)))
                    .on_hover_text(row.var_id);
            }
            ui.add(Label::new(RichText::new(short).size(11.5)).truncate())
                .on_hover_text(row.var_id);
        });
    });
}

/// Renders offset, scale, and yaw sliders for `state.selected_slot`.
pub(crate) fn draw_slot_tweak_section(ui: &mut Ui, state: &mut StudioState) {
    let slot = state.selected_slot;
    let slot_label = format!(
        "{} ({})",
        state.tr(I18nKey::SlotTweak),
        state.tr(category_i18n_key(slot.to_category()))
    );
    ui.label(RichText::new(slot_label).strong());

    let ox = state.tr(I18nKey::TweakOffsetX).to_owned();
    let oy = state.tr(I18nKey::TweakOffsetY).to_owned();
    let oz = state.tr(I18nKey::TweakOffsetZ).to_owned();
    let sc = state.tr(I18nKey::TweakScale).to_owned();
    let ry = state.tr(I18nKey::TweakRotY).to_owned();
    let rst = state.tr(I18nKey::TweakReset).to_owned();

    let Some(entry) = state.outfit.slots.get_mut(&slot) else {
        ui.label(
            RichText::new(state.tr(I18nKey::SlotEmpty).to_owned())
                .color(palette_for(state.theme_mode).text_muted),
        );
        return;
    };

    let mut changed = false;
    changed |= ui
        .add(Slider::new(&mut entry.tweak.offset[0], -6.0..=6.0).text(ox))
        .changed();
    changed |= ui
        .add(Slider::new(&mut entry.tweak.offset[1], -6.0..=6.0).text(oy))
        .changed();
    changed |= ui
        .add(Slider::new(&mut entry.tweak.offset[2], -6.0..=6.0).text(oz))
        .changed();
    changed |= ui
        .add(Slider::new(&mut entry.tweak.scale, 0.25..=2.5).text(sc))
        .changed();
    changed |= ui
        .add(Slider::new(&mut entry.tweak.yaw_deg, -180.0..=180.0).text(ry))
        .changed();
    if icon_action_button(ui, icons::ICON_RESTART_ALT, &rst, state).clicked()
        && let Some(reset_entry) = state.outfit.slots.get_mut(&slot)
    {
        reset_entry.tweak = TransformTweak::default();
        changed = true;
    }
    if changed {
        state.scene_dirty = ToggleFlag::On;
    }
}

fn compact_variant_label(var_id: &str, max_chars: usize) -> String {
    let mut trimmed = var_id;
    for prefix in [
        "TopsTexTop",
        "TopsTexOnepiece",
        "TopsTex",
        "BottomsTexPants",
        "BottomsTexSkirt",
        "BottomsTex",
        "SocksTex",
        "PlayerHair",
        "Accessory",
        "Shoes",
        "Cap",
        "Bag",
        "Tool",
        "Umbrella",
    ] {
        if let Some(rest) = var_id.strip_prefix(prefix)
            && !rest.is_empty()
        {
            trimmed = rest;
            break;
        }
    }
    let count = trimmed.chars().count();
    if count <= max_chars {
        return trimmed.to_owned();
    }
    let head: String = trimmed.chars().take(max_chars.saturating_sub(1)).collect();
    format!("{head}…")
}

fn visibility_action_label<'a>(
    vis: SlotVisibility,
    show_lbl: &'a str,
    hide_lbl: &'a str,
) -> &'a str {
    match vis {
        SlotVisibility::Visible => hide_lbl,
        SlotVisibility::Hidden => show_lbl,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visibility_action_label_inverts_current_slot_state() {
        assert_eq!(
            visibility_action_label(SlotVisibility::Visible, "Show", "Hide"),
            "Hide"
        );
        assert_eq!(
            visibility_action_label(SlotVisibility::Hidden, "Show", "Hide"),
            "Show"
        );
    }
}
