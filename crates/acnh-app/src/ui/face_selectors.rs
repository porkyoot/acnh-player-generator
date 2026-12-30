//! Visual thumbnail selectors for nose shape, cheek blush, eye style, and mouth style.

use acnh_core::{CapHairMode, Category, CheekStyle, NoseStyle};
use acnh_i18n::I18nKey;
use egui::{Button, CornerRadius, Frame, Image, Sense, Slider, Stroke, Ui, Vec2};
use egui_material_icons::icons;

use crate::state::StudioState;
use crate::state_types::ToggleFlag;
use crate::theme_adapter::{ThemeMode, palette_for};
use crate::ui::icons::{IconChip, icon_toggle_chip};
use crate::ui::thumb_cache::ThumbnailCache;

#[derive(Clone, Copy)]
struct ThumbTile<'a> {
    tex_id: Option<egui::TextureId>,
    tooltip: &'a str,
    active: bool,
    size: Vec2,
}

#[derive(Clone, Copy)]
enum ExprKind {
    Eye,
    Mouth,
}

/// Renders nose, cheek, eye, mouth thumbnail pickers and the auto cap-hair toggle.
pub(crate) fn draw_face_selectors(
    ui: &mut Ui,
    state: &mut StudioState,
    thumbs: &mut ThumbnailCache,
) {
    draw_nose_picker(ui, state, thumbs);
    draw_cheek_picker(ui, state, thumbs);
    draw_expr_controls(ui, state, thumbs, ExprKind::Eye);
    draw_expr_controls(ui, state, thumbs, ExprKind::Mouth);

    let auto_cap = state.outfit.cap_hair_mode == CapHairMode::AutoCapHair;
    let auto_lbl = state.tr(I18nKey::CharAutoCapHair).to_owned();
    if icon_toggle_chip(
        ui,
        IconChip {
            icon: icons::ICON_AUTO_FIX_HIGH,
            active: auto_cap,
            tooltip: &auto_lbl,
        },
        state,
    )
    .clicked()
    {
        state.outfit.cap_hair_mode = state.outfit.cap_hair_mode.toggle();
        state.scene_dirty = ToggleFlag::On;
    }
}

fn draw_nose_picker(ui: &mut Ui, state: &mut StudioState, thumbs: &mut ThumbnailCache) {
    let skin_idx = state.outfit.face.skin_tone_idx;
    ui.horizontal(|ui| {
        ui.label(state.tr(I18nKey::CharNose).to_owned());
        for &nose in NoseStyle::ALL {
            let active = state.outfit.face.nose == nose;
            let tex_id = thumbs
                .get_or_queue_nose(nose, skin_idx)
                .map(egui::TextureHandle::id);
            let tile = ThumbTile {
                tex_id,
                tooltip: nose.geometry_prefix(),
                active,
                size: Vec2::splat(34.0),
            };
            if thumb_tile_button(ui, tile, state.theme_mode) {
                state.outfit.face.nose = nose;
                state.scene_dirty = ToggleFlag::On;
            }
        }
    });
}

fn draw_cheek_picker(ui: &mut Ui, state: &mut StudioState, thumbs: &mut ThumbnailCache) {
    let skin_idx = state.outfit.face.skin_tone_idx;
    ui.horizontal(|ui| {
        ui.label(state.tr(I18nKey::CharCheek).to_owned());
        for &cheek in CheekStyle::ALL {
            let active = state.outfit.face.cheek == cheek;
            let lbl = cheek_short_label(cheek);
            let clicked = if cheek == CheekStyle::None {
                ui.selectable_label(active, lbl).clicked()
            } else {
                let tex_id = thumbs
                    .get_or_queue_cheek(cheek, skin_idx)
                    .map(egui::TextureHandle::id);
                thumb_tile_button(
                    ui,
                    ThumbTile {
                        tex_id,
                        tooltip: lbl,
                        active,
                        size: Vec2::splat(30.0),
                    },
                    state.theme_mode,
                )
            };
            if clicked {
                state.outfit.face.cheek = cheek;
                state.scene_dirty = ToggleFlag::On;
            }
        }
    });
}

#[derive(Clone, Copy)]
struct ExprSpec {
    style_key: I18nKey,
    expr_key: I18nKey,
    subtype: &'static str,
    max_frame: u8,
}

const fn expr_spec(kind: ExprKind) -> ExprSpec {
    match kind {
        ExprKind::Eye => ExprSpec {
            style_key: I18nKey::CharEyeStyle,
            expr_key: I18nKey::CharEyeExpr,
            subtype: "Eye",
            max_frame: 15,
        },
        ExprKind::Mouth => ExprSpec {
            style_key: I18nKey::CharMouthStyle,
            expr_key: I18nKey::CharMouthExpr,
            subtype: "Mouth",
            max_frame: 8,
        },
    }
}

fn draw_expr_controls(
    ui: &mut Ui,
    state: &mut StudioState,
    thumbs: &mut ThumbnailCache,
    kind: ExprKind,
) {
    let spec = expr_spec(kind);
    let style_lbl = state.tr(spec.style_key).to_owned();
    let expr_lbl = state.tr(spec.expr_key).to_owned();
    let face = &state.outfit.face;
    let var_id = match kind {
        ExprKind::Eye => face.eye_id.clone(),
        ExprKind::Mouth => face.mouth_id.clone(),
    };
    let tex_id = resolve_variant_tex(state, thumbs, &var_id);

    ui.horizontal(|ui| {
        ui.label(style_lbl);
        let tile = ThumbTile {
            tex_id,
            tooltip: &var_id,
            active: false,
            size: Vec2::new(40.0, 32.0),
        };
        if thumb_tile_button(ui, tile, state.theme_mode) {
            state.select_category(Category::Body);
            state.active_subtype = Some(String::from(spec.subtype));
        }
    });
    let frame_ref = match kind {
        ExprKind::Eye => &mut state.outfit.face.eye_frame,
        ExprKind::Mouth => &mut state.outfit.face.mouth_frame,
    };
    if ui
        .add(Slider::new(frame_ref, 0..=spec.max_frame).text(expr_lbl))
        .changed()
    {
        state.scene_dirty = ToggleFlag::On;
    }
}

fn resolve_variant_tex(
    state: &StudioState,
    thumbs: &mut ThumbnailCache,
    var_id: &str,
) -> Option<egui::TextureId> {
    let (_, var) = state.catalog.find_variant(var_id)?;
    let cloned = var.clone();
    let hair_idx = state.outfit.face.hair_color_idx;
    thumbs
        .get_or_queue(hair_idx, &cloned)
        .map(egui::TextureHandle::id)
}

fn thumb_tile_button(ui: &mut Ui, tile: ThumbTile<'_>, mode: ThemeMode) -> bool {
    let pal = palette_for(mode);
    let stroke = if tile.active {
        Stroke::new(2.2, pal.accent)
    } else {
        Stroke::new(1.0, pal.border)
    };
    let mut clicked = false;
    Frame::NONE
        .fill(if tile.active {
            pal.card_active
        } else {
            pal.card
        })
        .stroke(stroke)
        .corner_radius(CornerRadius::same(6))
        .inner_margin(2.0)
        .show(ui, |ui| {
            let resp = if let Some(id) = tile.tex_id {
                ui.add(
                    Image::new((id, tile.size))
                        .corner_radius(CornerRadius::same(4))
                        .sense(Sense::click()),
                )
            } else {
                ui.add_sized(tile.size, Button::new("…"))
            };
            clicked = resp.on_hover_text(tile.tooltip).clicked();
        });
    clicked
}

const fn cheek_short_label(style: CheekStyle) -> &'static str {
    match style {
        CheekStyle::None => "Off",
        CheekStyle::Style0 => "0",
        CheekStyle::Style1 => "1",
        CheekStyle::Style2 => "2",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cheek_short_labels_are_distinct_for_every_variant() {
        let labels: Vec<&str> = CheekStyle::ALL
            .iter()
            .copied()
            .map(cheek_short_label)
            .collect();
        assert_eq!(labels, vec!["Off", "0", "1", "2"]);
    }
}
