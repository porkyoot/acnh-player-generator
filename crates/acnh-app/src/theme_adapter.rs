//! Forme adapter converting `acnh-tokens` values into `egui` and `wgpu` types.

use std::path::Path;

use acnh_tokens::{
    ACCENT_LEAF, ACCENT_SKY, BG_CANVAS, BG_CARD, BG_CARD_ACTIVE, BG_PANEL, BORDER_SUBTLE,
    CORNER_RADIUS_MD, CORNER_RADIUS_SM, RgbaToken, TEXT_MUTED, TEXT_ON_ACCENT, TEXT_PRIMARY,
    THUMB_BG_CLEAR, VIEWPORT_CLEAR,
};
use egui::{
    Color32, Context, CornerRadius, FontFamily, FontId, Stroke, Style, TextStyle, Theme, Visuals,
};

use crate::fonts::install_studio_fonts;

/// Returns the primary dark roast ink color for text and active swatch outlines.
#[must_use]
pub(crate) const fn text_primary_color() -> Color32 {
    to_color32(TEXT_PRIMARY)
}

/// Returns the high-contrast cream foreground color for text on [`accent_fill`].
#[must_use]
pub(crate) const fn text_on_accent_color() -> Color32 {
    to_color32(TEXT_ON_ACCENT)
}

/// Returns the subtle border color for cards and dividers.
#[must_use]
pub(crate) const fn border_subtle_color() -> Color32 {
    to_color32(BORDER_SUBTLE)
}

const fn to_color32(token: RgbaToken) -> Color32 {
    Color32::from_rgba_premultiplied(token.r, token.g, token.b, token.a)
}

/// Converts normalized sRGB `[r, g, b]` (`0.0..=1.0`) into an opaque [`egui::Color32`] swatch.
#[must_use]
pub fn swatch_color32(rgb: [f32; 3]) -> Color32 {
    Color32::from_rgb(unit_to_u8(rgb[0]), unit_to_u8(rgb[1]), unit_to_u8(rgb[2]))
}

/// Converts an 8-bit sRGB `[r, g, b]` triple into an opaque [`egui::Color32`] swatch.
#[must_use]
pub(crate) const fn rgb_u8_color32(rgb: [u8; 3]) -> Color32 {
    Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}

/// Returns the card background color for equipped vs unequipped items.
#[must_use]
pub const fn card_fill(is_equipped: bool) -> Color32 {
    if is_equipped {
        to_color32(BG_CARD_ACTIVE)
    } else {
        to_color32(BG_CARD)
    }
}

/// Returns the signature leaf accent color.
#[must_use]
pub const fn accent_fill() -> Color32 {
    to_color32(ACCENT_LEAF)
}

/// Returns the muted secondary text color.
#[must_use]
pub const fn muted_text_color() -> Color32 {
    to_color32(TEXT_MUTED)
}

/// Returns the 3D viewport background clear color for `wgpu`.
#[must_use]
pub fn viewport_wgpu_clear() -> wgpu::Color {
    token_to_wgpu_color(VIEWPORT_CLEAR)
}

/// Returns the 3D thumbnail offscreen clear color for `wgpu`.
#[must_use]
pub(crate) fn thumb_wgpu_clear() -> wgpu::Color {
    token_to_wgpu_color(THUMB_BG_CLEAR)
}

fn token_to_wgpu_color(tok: RgbaToken) -> wgpu::Color {
    let c = tok.to_srgb_f32();
    wgpu::Color {
        r: f64::from(c[0]),
        g: f64::from(c[1]),
        b: f64::from(c[2]),
        a: 1.0,
    }
}

/// Applies the warm ACNH island studio theme and typography onto `ctx`.
pub fn apply_studio_theme(ctx: &Context, dump_dir: Option<&Path>) {
    install_studio_fonts(ctx, dump_dir);
    let mut visuals = Visuals::light();
    visuals.panel_fill = to_color32(BG_PANEL);
    visuals.window_fill = to_color32(BG_CANVAS);
    visuals.faint_bg_color = to_color32(BG_CARD);
    visuals.extreme_bg_color = to_color32(BG_CARD);
    let ink = Stroke::new(1.0, to_color32(TEXT_PRIMARY));
    let on_accent = Stroke::new(1.0, to_color32(TEXT_ON_ACCENT));
    visuals.widgets.noninteractive.fg_stroke = ink;
    visuals.widgets.inactive.fg_stroke = ink;
    visuals.widgets.hovered.fg_stroke = ink;
    visuals.widgets.open.fg_stroke = ink;
    visuals.widgets.active.bg_fill = to_color32(BG_CARD_ACTIVE);
    visuals.widgets.active.fg_stroke = ink;
    visuals.selection.bg_fill = to_color32(ACCENT_LEAF);
    visuals.selection.stroke = on_accent;
    visuals.hyperlink_color = to_color32(ACCENT_SKY);
    visuals.window_corner_radius = CornerRadius::same(CORNER_RADIUS_MD);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, to_color32(BORDER_SUBTLE));
    visuals.widgets.inactive.bg_fill = to_color32(BG_CARD);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, to_color32(BORDER_SUBTLE));
    visuals.widgets.inactive.corner_radius = CornerRadius::same(CORNER_RADIUS_SM);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(CORNER_RADIUS_SM);
    visuals.widgets.active.corner_radius = CornerRadius::same(CORNER_RADIUS_SM);

    let mut style = Style {
        visuals,
        ..Style::default()
    };
    configure_text_styles(&mut style);
    ctx.set_theme(Theme::Light);
    ctx.set_style_of(Theme::Light, style);
}

fn configure_text_styles(style: &mut Style) {
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(21.0, FontFamily::Proportional),
    );
    style
        .text_styles
        .insert(TextStyle::Body, FontId::new(15.5, FontFamily::Proportional));
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(15.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(13.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(13.5, FontFamily::Monospace),
    );
}

fn unit_to_u8(val: f32) -> u8 {
    let scaled = (val.clamp(0.0, 1.0) * 255.0) + 0.5;
    let mut out = 0_u8;
    while out < 255 && f32::from(out + 1) <= scaled {
        out += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_adapter_conversions_map_tokens_accurately() {
        let swatch = swatch_color32([1.0, 0.0, 0.5]);
        assert_eq!(swatch.r(), 255);
        assert_eq!(swatch.g(), 0);
        assert!(swatch.b() >= 127);
        assert_ne!(card_fill(true), card_fill(false));
        assert_ne!(accent_fill(), muted_text_color());
        assert!((viewport_wgpu_clear().a - 1.0).abs() < 1e-6);
    }
}
