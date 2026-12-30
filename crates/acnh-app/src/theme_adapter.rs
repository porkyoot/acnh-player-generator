//! Forme adapter converting `acnh-tokens` values into `egui` and `wgpu` types.

use std::path::Path;

use acnh_tokens::{
    ACCENT_LEAF, ACCENT_SKY, BG_CANVAS, BG_CARD, BG_CARD_ACTIVE, BG_PANEL, BORDER_SUBTLE,
    CORNER_RADIUS_MD, CORNER_RADIUS_SM, DARK_ACCENT_LEAF, DARK_ACCENT_SKY, DARK_BG_CANVAS,
    DARK_BG_CARD, DARK_BG_CARD_ACTIVE, DARK_BG_PANEL, DARK_BORDER_SUBTLE, DARK_TEXT_MUTED,
    DARK_TEXT_ON_ACCENT, DARK_TEXT_PRIMARY, DARK_THUMB_BG_CLEAR, DARK_VIEWPORT_CLEAR, RgbaToken,
    TEXT_MUTED, TEXT_ON_ACCENT, TEXT_PRIMARY, THUMB_BG_CLEAR, VIEWPORT_CLEAR,
};
use egui::{
    Color32, Context, CornerRadius, FontFamily, FontId, Stroke, Style, TextStyle, Theme, Visuals,
};

use crate::fonts::install_studio_fonts;

/// Active UI theme mode following the cozy day/night island palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum ThemeMode {
    #[default]
    Light,
    Dark,
}

impl ThemeMode {
    /// Flips between [`ThemeMode::Light`] and [`ThemeMode::Dark`].
    #[must_use]
    pub(crate) const fn toggle(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }

    /// Maps to the corresponding [`egui::Theme`].
    #[must_use]
    pub(crate) const fn egui_theme(self) -> Theme {
        match self {
            Self::Light => Theme::Light,
            Self::Dark => Theme::Dark,
        }
    }
}

/// Resolved [`egui::Color32`] tokens for the active [`ThemeMode`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct StudioPalette {
    pub canvas: Color32,
    pub panel: Color32,
    pub card: Color32,
    pub card_active: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub sky: Color32,
    pub text_primary: Color32,
    pub text_muted: Color32,
    pub border: Color32,
}

/// Returns the resolved color palette for `mode`.
#[must_use]
pub(crate) const fn palette_for(mode: ThemeMode) -> StudioPalette {
    match mode {
        ThemeMode::Light => StudioPalette {
            canvas: to_color32(BG_CANVAS),
            panel: to_color32(BG_PANEL),
            card: to_color32(BG_CARD),
            card_active: to_color32(BG_CARD_ACTIVE),
            accent: to_color32(ACCENT_LEAF),
            on_accent: to_color32(TEXT_ON_ACCENT),
            sky: to_color32(ACCENT_SKY),
            text_primary: to_color32(TEXT_PRIMARY),
            text_muted: to_color32(TEXT_MUTED),
            border: to_color32(BORDER_SUBTLE),
        },
        ThemeMode::Dark => StudioPalette {
            canvas: to_color32(DARK_BG_CANVAS),
            panel: to_color32(DARK_BG_PANEL),
            card: to_color32(DARK_BG_CARD),
            card_active: to_color32(DARK_BG_CARD_ACTIVE),
            accent: to_color32(DARK_ACCENT_LEAF),
            on_accent: to_color32(DARK_TEXT_ON_ACCENT),
            sky: to_color32(DARK_ACCENT_SKY),
            text_primary: to_color32(DARK_TEXT_PRIMARY),
            text_muted: to_color32(DARK_TEXT_MUTED),
            border: to_color32(DARK_BORDER_SUBTLE),
        },
    }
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

/// Returns the 3D viewport background clear color for `wgpu` matching `mode`.
#[must_use]
pub(crate) fn viewport_wgpu_clear(mode: ThemeMode) -> wgpu::Color {
    let tok = match mode {
        ThemeMode::Light => VIEWPORT_CLEAR,
        ThemeMode::Dark => DARK_VIEWPORT_CLEAR,
    };
    token_to_wgpu_color(tok)
}

/// Returns the 3D thumbnail offscreen clear color for `wgpu` matching `mode`.
#[must_use]
pub(crate) fn thumb_wgpu_clear(mode: ThemeMode) -> wgpu::Color {
    let tok = match mode {
        ThemeMode::Light => THUMB_BG_CLEAR,
        ThemeMode::Dark => DARK_THUMB_BG_CLEAR,
    };
    token_to_wgpu_color(tok)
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

/// Applies the warm day/night island studio themes and typography onto `ctx`.
pub fn apply_studio_theme(ctx: &Context, dump_dir: Option<&Path>) {
    install_studio_fonts(ctx, dump_dir);
    ctx.set_style_of(Theme::Light, build_studio_style(ThemeMode::Light));
    ctx.set_style_of(Theme::Dark, build_studio_style(ThemeMode::Dark));
    ctx.set_theme(Theme::Light);
}

fn build_studio_style(mode: ThemeMode) -> Style {
    let pal = palette_for(mode);
    let mut visuals = match mode {
        ThemeMode::Light => Visuals::light(),
        ThemeMode::Dark => Visuals::dark(),
    };
    visuals.panel_fill = pal.panel;
    visuals.window_fill = pal.canvas;
    visuals.faint_bg_color = pal.card;
    visuals.extreme_bg_color = pal.card;
    let ink = Stroke::new(1.0, pal.text_primary);
    visuals.widgets.noninteractive.fg_stroke = ink;
    visuals.widgets.inactive.fg_stroke = ink;
    visuals.widgets.hovered.fg_stroke = ink;
    visuals.widgets.open.fg_stroke = ink;
    visuals.widgets.active.bg_fill = pal.card_active;
    visuals.widgets.active.fg_stroke = ink;
    visuals.selection.bg_fill = pal.accent;
    visuals.selection.stroke = Stroke::new(1.0, pal.on_accent);
    visuals.hyperlink_color = pal.sky;
    visuals.window_corner_radius = CornerRadius::same(CORNER_RADIUS_MD);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, pal.border);
    visuals.widgets.inactive.bg_fill = pal.card;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, pal.border);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(CORNER_RADIUS_SM);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(CORNER_RADIUS_SM);
    visuals.widgets.active.corner_radius = CornerRadius::same(CORNER_RADIUS_SM);

    let mut style = Style {
        visuals,
        ..Style::default()
    };
    configure_text_styles(&mut style);
    style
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
        assert!((viewport_wgpu_clear(ThemeMode::Light).a - 1.0).abs() < 1e-6);
        assert!(viewport_wgpu_clear(ThemeMode::Dark).r < viewport_wgpu_clear(ThemeMode::Light).r);
        assert!(thumb_wgpu_clear(ThemeMode::Dark).r < thumb_wgpu_clear(ThemeMode::Light).r);
        assert_eq!(ThemeMode::Light.toggle(), ThemeMode::Dark);
        assert_eq!(ThemeMode::Dark.toggle(), ThemeMode::Light);
        assert_ne!(
            palette_for(ThemeMode::Light).canvas,
            palette_for(ThemeMode::Dark).canvas
        );
    }
}
