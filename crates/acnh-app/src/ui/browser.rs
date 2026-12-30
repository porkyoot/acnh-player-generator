//! Left wardrobe asset browser panel with category tabs, subtype chips, and variant cards.

use acnh_core::{CatalogQuery, Category, ItemGroup, VariantItem};
use acnh_i18n::I18nKey;
use acnh_tokens::{PANEL_LEFT_WIDTH_PX, SPACING_SM, SPACING_XS, grid_columns_for_width};
use egui::{Grid, Panel, RichText, ScrollArea, TextEdit, Ui, Vec2};
use egui_material_icons::icons;

use crate::state::StudioState;
use crate::state_types::category_i18n_key;
use crate::theme_adapter::palette_for;
use crate::ui::icons::{IconChip, category_icon, draw_icon_hint, icon_toggle_chip};
use crate::ui::item_card::{CardRenderCtx, draw_single_card};
use crate::ui::thumb_cache::ThumbnailCache;

/// Renders the left wardrobe category, subtype, search, and card grid panel.
pub(crate) fn draw_browser_panel(
    root_ui: &mut Ui,
    state: &mut StudioState,
    thumbs: &mut ThumbnailCache,
) {
    Panel::left("wardrobe_browser_panel")
        .default_size(PANEL_LEFT_WIDTH_PX)
        .min_size(280.0)
        .show(root_ui, |ui| {
            draw_category_tabs(ui, state);
            ui.separator();
            draw_subtype_chips(ui, state);
            ui.add_space(SPACING_XS);
            let hint = state.tr(I18nKey::SearchPlaceholder).to_owned();
            ui.horizontal(|ui| {
                draw_icon_hint(ui, icons::ICON_SEARCH, &hint, state);
                ui.add(
                    TextEdit::singleline(&mut state.search_query)
                        .hint_text(hint)
                        .desired_width(f32::INFINITY),
                );
            });
            ui.separator();
            draw_item_grid(ui, state, thumbs);
        });
}

fn draw_category_tabs(ui: &mut Ui, state: &mut StudioState) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        for &cat in Category::ALL {
            let label = state.tr(category_i18n_key(cat)).to_owned();
            let active = state.active_category == cat;
            if icon_toggle_chip(
                ui,
                IconChip {
                    icon: category_icon(cat),
                    active,
                    tooltip: &label,
                },
                state,
            )
            .clicked()
            {
                state.select_category(cat);
            }
        }
    });
}

fn draw_subtype_chips(ui: &mut Ui, state: &mut StudioState) {
    let subtypes: Vec<String> = state
        .catalog
        .subtypes_for(state.active_category)
        .into_iter()
        .map(str::to_owned)
        .collect();
    if subtypes.is_empty() {
        return;
    }
    ScrollArea::vertical()
        .id_salt("subtype_chips_scroll")
        .max_height(84.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                let all_lbl = state.tr(I18nKey::FilterAll).to_owned();
                if icon_toggle_chip(
                    ui,
                    IconChip {
                        icon: icons::ICON_APPS,
                        active: state.active_subtype.is_none(),
                        tooltip: &all_lbl,
                    },
                    state,
                )
                .clicked()
                {
                    state.active_subtype = None;
                }
                for sub in subtypes {
                    let active = state.active_subtype.as_deref() == Some(sub.as_str());
                    if ui.selectable_label(active, &sub).clicked() {
                        state.active_subtype = Some(sub);
                    }
                }
            });
        });
}

fn draw_item_grid(ui: &mut Ui, state: &mut StudioState, thumbs: &mut ThumbnailCache) {
    let groups: Vec<ItemGroup> = state
        .catalog
        .filter_groups(CatalogQuery {
            category: state.active_category,
            subtype: state.active_subtype.as_deref(),
            search: &state.search_query,
        })
        .into_iter()
        .cloned()
        .collect();

    if groups.is_empty() {
        let pal = palette_for(state.theme_mode);
        ui.label(RichText::new(state.tr(I18nKey::BrowserEmpty)).color(pal.text_muted));
        return;
    }

    let cols = grid_columns_for_width(ui.available_width());
    let mut picked: Option<VariantItem> = None;

    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            Grid::new("wardrobe_item_cards_grid")
                .num_columns(cols)
                .spacing([SPACING_SM, SPACING_SM])
                .show(ui, |ui| {
                    for (idx, group) in groups.iter().enumerate() {
                        let mut cell = CardRenderCtx {
                            thumbs,
                            picked: &mut picked,
                        };
                        draw_single_card(ui, state, group, &mut cell);
                        if (idx + 1) % cols == 0 {
                            ui.end_row();
                        }
                    }
                });
        });

    if let Some(variant) = picked {
        state.apply_variant(&variant);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browser_grid_columns_match_default_left_panel_width() {
        assert_eq!(grid_columns_for_width(PANEL_LEFT_WIDTH_PX), 2);
    }
}
