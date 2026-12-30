//! Single wardrobe browser item card renderer with 3D thumbnail and colorway swatches.

use acnh_core::{Category, ItemGroup, VariantItem};
use acnh_tokens::{CARD_WIDTH_PX, CORNER_RADIUS_MD, SPACING_SM, THUMB_SIZE_PX};
use egui::{Button, CornerRadius, Frame, RichText, Stroke, Ui, Vec2};

use crate::state::StudioState;
use crate::theme_adapter::{ThemeMode, palette_for, rgb_u8_color32};
use crate::ui::thumb_cache::ThumbnailCache;

/// Shared mutable accumulator passed into each card cell during browser grid rendering.
pub(crate) struct CardRenderCtx<'a> {
    pub thumbs: &'a mut ThumbnailCache,
    pub picked: &'a mut Option<VariantItem>,
}

/// Renders one wardrobe [`ItemGroup`] card with its 3D thumbnail, title, and colorway swatches.
pub(crate) fn draw_single_card(
    ui: &mut Ui,
    state: &StudioState,
    group: &ItemGroup,
    cell: &mut CardRenderCtx<'_>,
) {
    let preview_var = active_or_first_variant(state, group);
    let is_equipped = group
        .variants
        .iter()
        .any(|v| state.is_variant_active(group.category, &v.id));

    let pal = palette_for(state.theme_mode);
    Frame::NONE
        .fill(if is_equipped {
            pal.card_active
        } else {
            pal.card
        })
        .stroke(Stroke::new(1.0, pal.border))
        .corner_radius(CornerRadius::same(CORNER_RADIUS_MD))
        .inner_margin(SPACING_SM)
        .show(ui, |ui| {
            ui.set_width(CARD_WIDTH_PX - 18.0);
            ui.vertical_centered(|ui| {
                if let Some(var) = preview_var {
                    draw_card_thumbnail(ui, state.outfit.face.hair_color_idx, var, cell);
                }
                ui.label(RichText::new(truncate_card_title(&group.title, 15)).strong());
                let subtitle = format_card_subtitle(&group.subtype, preview_var);
                ui.label(RichText::new(subtitle).size(12.0).color(pal.text_muted));
                draw_variant_selector(ui, state, group, cell);
            });
        });
}

fn draw_card_thumbnail(
    ui: &mut Ui,
    hair_color_idx: usize,
    var: &VariantItem,
    cell: &mut CardRenderCtx<'_>,
) {
    let side = f32::from(u16::try_from(THUMB_SIZE_PX).unwrap_or(96));
    if let Some(tex) = cell.thumbs.get_or_queue(hair_color_idx, var) {
        let img = egui::Image::new((tex.id(), Vec2::splat(side)))
            .corner_radius(CornerRadius::same(8))
            .sense(egui::Sense::click());
        if ui.add(img).clicked() {
            *cell.picked = Some(var.clone());
        }
    } else if ui.add_sized([side, side], Button::new("…")).clicked() {
        *cell.picked = Some(var.clone());
    }
}

fn draw_variant_selector(
    ui: &mut Ui,
    state: &StudioState,
    group: &ItemGroup,
    cell: &mut CardRenderCtx<'_>,
) {
    if group.variants.len() <= 1 {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        for var in &group.variants {
            let active = state.is_variant_active(group.category, &var.id);
            if uses_color_swatches(group.category) {
                let mut args = ChipDrawArgs {
                    var,
                    active,
                    mode: state.theme_mode,
                    cell,
                };
                render_wearable_chip(ui, &mut args);
            } else {
                let label = format_style_label(&var.variant_key);
                if ui.selectable_label(active, label).clicked() {
                    *cell.picked = Some(var.clone());
                }
            }
        }
    });
}

struct ChipDrawArgs<'a, 'b> {
    var: &'a VariantItem,
    active: bool,
    mode: ThemeMode,
    cell: &'a mut CardRenderCtx<'b>,
}

fn render_wearable_chip(ui: &mut Ui, args: &mut ChipDrawArgs<'_, '_>) {
    if is_named_file_variant(&args.var.variant_key) {
        if ui
            .selectable_label(args.active, &args.var.variant_key)
            .on_hover_text(&args.var.id)
            .clicked()
        {
            *args.cell.picked = Some(args.var.clone());
        }
        return;
    }

    let pal = palette_for(args.mode);
    let swatch = args.cell.thumbs.get_or_queue_swatch(args.var);
    let is_underwater = args.var.variant_key.ends_with("UnderWater");
    let stroke = if args.active {
        Stroke::new(2.4, pal.text_primary)
    } else {
        Stroke::new(1.0, pal.border)
    };
    let fill = swatch.map_or(pal.border, rgb_u8_color32);
    let tag = if is_underwater { "UW" } else { "" };
    let tag_color = swatch_tag_color(swatch);
    let min_w = if is_underwater { 26.0 } else { 18.0 };
    let btn = Button::new(RichText::new(tag).size(10.0).color(tag_color))
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(5))
        .min_size(Vec2::new(min_w, 15.0));
    if ui.add(btn).on_hover_text(&args.var.id).clicked() {
        *args.cell.picked = Some(args.var.clone());
    }
}

fn swatch_tag_color(swatch: Option<[u8; 3]>) -> egui::Color32 {
    let Some([r, g, b]) = swatch else {
        return palette_for(ThemeMode::Light).text_primary;
    };
    let luma = u16::from(r) * 3 + u16::from(g) * 6 + u16::from(b);
    if luma < 1400 {
        palette_for(ThemeMode::Light).on_accent
    } else {
        palette_for(ThemeMode::Light).text_primary
    }
}

const fn uses_color_swatches(cat: Category) -> bool {
    !matches!(cat, Category::Body | Category::Hair)
}

fn is_named_file_variant(variant_key: &str) -> bool {
    variant_key != "default"
        && !variant_key.chars().all(|c| c.is_ascii_digit())
        && !variant_key.ends_with("UnderWater")
}

fn active_or_first_variant<'a>(
    state: &StudioState,
    group: &'a ItemGroup,
) -> Option<&'a VariantItem> {
    group
        .variants
        .iter()
        .find(|v| state.is_variant_active(group.category, &v.id))
        .or_else(|| group.variants.first())
}

fn format_card_subtitle(subtype: &str, preview_var: Option<&VariantItem>) -> String {
    if let Some(var) = preview_var
        && is_named_file_variant(&var.variant_key)
    {
        return format!("{subtype} · {}", var.variant_key);
    }
    subtype.to_owned()
}

fn format_style_label(variant_key: &str) -> String {
    if variant_key == "default" {
        String::from("Default")
    } else if variant_key.chars().all(|c| c.is_ascii_digit()) {
        format!("#{variant_key}")
    } else {
        variant_key.to_owned()
    }
}

fn truncate_card_title(title: &str, max_chars: usize) -> String {
    let count = title.chars().count();
    if count <= max_chars {
        return title.to_owned();
    }
    let prefix: String = title.chars().take(max_chars.saturating_sub(1)).collect();
    format!("{prefix}…")
}

#[cfg(test)]
mod tests {
    use super::*;
    use acnh_core::AssetKind;

    #[test]
    fn card_title_named_file_variants_and_style_labels_format_cleanly() {
        assert_eq!(truncate_card_title("Acorn", 15), "Acorn");
        assert_eq!(
            truncate_card_title("ExtraordinaryCrownName", 10),
            "Extraordi…"
        );
        let named = VariantItem {
            id: String::from("CapFullfaceKnightGold"),
            variant_key: String::from("Gold"),
            rel_dir: String::from("Cap/Fullface/Knight/Gold/CapFullfaceKnightGold.Nin_NX_NVN"),
            dae_file: None,
            kind: AssetKind::StandaloneMesh,
        };
        assert_eq!(
            format_card_subtitle("Fullface", Some(&named)),
            "Fullface · Gold"
        );
        assert!(is_named_file_variant("Gold"));
        assert!(!is_named_file_variant("0"));
        assert!(!is_named_file_variant("0UnderWater"));
        assert_eq!(format_style_label("03"), "#03");
        assert!(!uses_color_swatches(Category::Body));
        assert!(uses_color_swatches(Category::Cap));
    }
}
