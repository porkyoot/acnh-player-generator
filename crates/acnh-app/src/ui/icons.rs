//! Material Design 3 Symbols Rounded icon mappings, accessible icon widgets, and hover toast.

use acnh_core::{Category, CharacterPose, FaceExpression};
use acnh_tokens::{CORNER_RADIUS_MD, SPACING_SM, SPACING_XS};
use egui::{
    Align2, Area, Button, Context, CornerRadius, Frame, Id, Order, Pos2, Response, RichText, Role,
    Stroke, Ui, Vec2, WidgetInfo,
};
use egui_material_icons::{MaterialIcon, icons};

use crate::camera::CameraPreset;
use crate::state::StudioState;
use crate::theme_adapter::{StudioPalette, palette_for};

/// Returns the rounded [`MaterialIcon`] styled filled when `active` or outlined otherwise.
#[must_use]
const fn styled_icon(base: MaterialIcon, active: bool) -> MaterialIcon {
    if active {
        base.filled()
    } else {
        base.outlined()
    }
}

/// Builds a [`RichText`] glyph for `base` using Material Symbols Rounded (`filled`/`outlined`).
#[must_use]
pub(crate) fn icon_glyph(base: MaterialIcon, active: bool, size: f32) -> RichText {
    styled_icon(base, active).rich_text().size(size)
}

/// Renders an inline decorative icon glyph with muted or primary color.
pub(crate) fn draw_icon_hint(
    ui: &mut Ui,
    icon: MaterialIcon,
    tooltip: &str,
    state: &mut StudioState,
) -> Response {
    let pal = palette_for(state.theme_mode);
    let resp = ui
        .label(icon_glyph(icon, false, 17.0).color(pal.text_primary))
        .on_hover_text(tooltip);
    record_hover_toast(&resp, state, icon, tooltip);
    resp
}

/// Renders a compact icon-only action button with an accessible label and hover toast.
pub(crate) fn icon_action_button(
    ui: &mut Ui,
    icon: MaterialIcon,
    tooltip: &str,
    state: &mut StudioState,
) -> Response {
    let btn = Button::new(icon_glyph(icon, false, 18.0))
        .min_size(Vec2::splat(28.0))
        .corner_radius(CornerRadius::same(6));
    let resp = ui.add(btn);
    attach_a11y_toast(&resp, state, icon, tooltip);
    resp
}

/// Renders a small icon-only action button suited for dense rows (slots, saved presets).
pub(crate) fn icon_small_button(
    ui: &mut Ui,
    icon: MaterialIcon,
    tooltip: &str,
    state: &mut StudioState,
) -> Response {
    let btn = Button::new(icon_glyph(icon, false, 15.0))
        .min_size(Vec2::splat(22.0))
        .frame(false);
    let resp = ui.add(btn);
    attach_a11y_toast(&resp, state, icon, tooltip);
    resp
}

/// Descriptor for a selectable icon chip rendered with filled/outlined rounded style.
#[derive(Clone, Copy)]
pub(crate) struct IconChip<'a> {
    pub icon: MaterialIcon,
    pub active: bool,
    pub tooltip: &'a str,
}

/// Renders a selectable icon chip using filled style when `chip.active` and outlined when idle.
pub(crate) fn icon_toggle_chip(
    ui: &mut Ui,
    chip: IconChip<'_>,
    state: &mut StudioState,
) -> Response {
    let pal = palette_for(state.theme_mode);
    let glyph = icon_glyph(chip.icon, chip.active, 18.0).color(if chip.active {
        pal.on_accent
    } else {
        pal.text_primary
    });
    let fill = if chip.active { pal.accent } else { pal.card };
    let stroke = if chip.active {
        Stroke::new(1.2, pal.accent)
    } else {
        Stroke::new(1.0, pal.border)
    };
    let btn = Button::new(glyph)
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(6))
        .min_size(Vec2::splat(28.0));
    let resp = ui.add(btn);
    attach_a11y_toast(
        &resp,
        state,
        styled_icon(chip.icon, chip.active),
        chip.tooltip,
    );
    resp
}

/// Attaches screen-reader label metadata and updates the floating hover toast when hovered.
pub(crate) fn attach_a11y_toast(
    resp: &Response,
    state: &mut StudioState,
    icon: MaterialIcon,
    label: &str,
) {
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    record_hover_toast(resp, state, icon, label);
}

/// Records `label` into `state.hover_toast` whenever `resp` is currently hovered.
fn record_hover_toast(resp: &Response, state: &mut StudioState, icon: MaterialIcon, label: &str) {
    if resp.hovered() || resp.has_focus() {
        state.hover_toast = Some((icon, label.to_owned()));
    }
}

/// Draws a floating accessibility toast pill near the cursor when an icon control is hovered.
pub(crate) fn draw_hover_toast(ctx: &Context, state: &StudioState) {
    let Some((icon, ref label)) = state.hover_toast else {
        return;
    };
    let pal = palette_for(state.theme_mode);
    let area = Area::new(Id::NULL.with("a11y_hover_toast"))
        .interactable(false)
        .order(Order::Tooltip);
    let positioned = if let Some(ptr) = ctx.pointer_hover_pos() {
        area.fixed_pos(toast_pos_near_cursor(ptr, ctx.content_rect()))
    } else {
        area.anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -34.0))
    };
    positioned.show(ctx, |ui| {
        toast_frame(pal).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = SPACING_XS + 2.0;
                ui.label(icon_glyph(icon, true, 16.0).color(pal.canvas));
                ui.label(RichText::new(label).color(pal.canvas).strong().size(12.5));
            });
        });
    });
}

fn toast_frame(pal: StudioPalette) -> Frame {
    Frame::NONE
        .fill(pal.text_primary)
        .stroke(Stroke::new(1.5, pal.accent))
        .corner_radius(CornerRadius::same(CORNER_RADIUS_MD))
        .inner_margin(Vec2::new(SPACING_SM + 4.0, SPACING_XS + 2.0))
}

fn toast_pos_near_cursor(cursor: Pos2, bounds: egui::Rect) -> Pos2 {
    let desired = cursor + Vec2::new(14.0, 18.0);
    let max_x = (bounds.right() - 180.0).max(bounds.left() + 8.0);
    let max_y = (bounds.bottom() - 40.0).max(bounds.top() + 8.0);
    Pos2::new(
        desired.x.clamp(bounds.left() + 8.0, max_x),
        desired.y.clamp(bounds.top() + 8.0, max_y),
    )
}

/// Maps each wardrobe [`Category`] to a Material Symbols Rounded icon.
#[must_use]
pub(crate) const fn category_icon(cat: Category) -> MaterialIcon {
    match cat {
        Category::Body => icons::ICON_FACE,
        Category::Hair => icons::ICON_CONTENT_CUT,
        Category::Cap => icons::ICON_CROWN,
        Category::Accessory => icons::ICON_EYEGLASSES,
        Category::Tops => icons::ICON_APPAREL,
        Category::Bottoms => icons::ICON_STYLER,
        Category::Socks => icons::ICON_STEPS,
        Category::Shoes => icons::ICON_HIKING,
        Category::Bag => icons::ICON_SHOPPING_BAG,
        Category::Handheld => icons::ICON_UMBRELLA,
    }
}

/// Maps each [`CameraPreset`] to a Material Symbols Rounded icon.
#[must_use]
pub(crate) const fn camera_preset_icon(preset: CameraPreset) -> MaterialIcon {
    match preset {
        CameraPreset::Front => icons::ICON_PERSON,
        CameraPreset::Side => icons::ICON_SWITCH_LEFT,
        CameraPreset::Back => icons::ICON_FLIP_TO_BACK,
        CameraPreset::Face => icons::ICON_CENTER_FOCUS_STRONG,
        CameraPreset::Reset => icons::ICON_RESTART_ALT,
    }
}

/// Maps each [`CharacterPose`] to a Material Symbols Rounded icon.
#[must_use]
pub(crate) const fn pose_icon(pose: CharacterPose) -> MaterialIcon {
    match pose {
        CharacterPose::TPose => icons::ICON_ACCESSIBILITY,
        CharacterPose::Relaxed => icons::ICON_ACCESSIBILITY_NEW,
        CharacterPose::Wave => icons::ICON_WAVING_HAND,
        CharacterPose::Cheer => icons::ICON_CELEBRATION,
        CharacterPose::HoldTool => icons::ICON_BACK_HAND,
        CharacterPose::Think => icons::ICON_PSYCHOLOGY,
        CharacterPose::Surprise => icons::ICON_BOLT,
        CharacterPose::Shy => icons::ICON_FAVORITE,
        CharacterPose::Sit => icons::ICON_CHAIR,
        CharacterPose::Sleep => icons::ICON_BEDTIME,
    }
}

const EXPRESSION_ICONS: [MaterialIcon; 11] = [
    icons::ICON_SENTIMENT_NEUTRAL,
    icons::ICON_SENTIMENT_SATISFIED,
    icons::ICON_SENTIMENT_VERY_SATISFIED,
    icons::ICON_MOOD,
    icons::ICON_SENTIMENT_EXCITED,
    icons::ICON_SENTIMENT_FRUSTRATED,
    icons::ICON_SENTIMENT_SAD,
    icons::ICON_BEDTIME,
    icons::ICON_SENTIMENT_CALM,
    icons::ICON_SENTIMENT_CONTENT,
    icons::ICON_HELP,
];

/// Maps each [`FaceExpression`] to a Material Symbols Rounded icon.
#[must_use]
pub(crate) const fn expression_icon(expr: FaceExpression) -> MaterialIcon {
    EXPRESSION_ICONS[expr as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn styled_icon_toggles_between_outlined_and_filled() {
        let off = styled_icon(icons::ICON_FACE, false);
        let on = styled_icon(icons::ICON_FACE, true);
        assert_eq!(off.style, egui_material_icons::IconStyle::Outlined);
        assert_eq!(on.style, egui_material_icons::IconStyle::Filled);
    }

    #[test]
    fn category_pose_and_expression_icons_return_non_empty_codepoints() {
        assert!(
            Category::ALL
                .iter()
                .all(|&c| !category_icon(c).codepoint.is_empty())
        );
        assert!(
            CharacterPose::ALL
                .iter()
                .all(|&p| !pose_icon(p).codepoint.is_empty())
        );
        assert!(
            FaceExpression::ALL
                .iter()
                .all(|&e| !expression_icon(e).codepoint.is_empty())
        );
    }

    #[test]
    fn toast_pos_near_cursor_offsets_and_clamps_to_bounds() {
        let bounds = egui::Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(800.0, 600.0));
        let mid = toast_pos_near_cursor(Pos2::new(100.0, 200.0), bounds);
        assert!((mid.x - 114.0).abs() < 1e-3);
        assert!((mid.y - 218.0).abs() < 1e-3);
        let edge = toast_pos_near_cursor(Pos2::new(790.0, 595.0), bounds);
        assert!(edge.x <= 620.0);
        assert!(edge.y <= 560.0);
    }
}
