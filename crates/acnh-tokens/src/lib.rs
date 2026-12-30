//! Pure `#![no_std]` Forme design tokens and ACNH skin/hair color palettes.

#![no_std]

#[cfg(test)]
extern crate std;

/// ACNH character skin tone and hair color tint presets.
pub mod character_tints;
/// Layout dimensions, spacing, and corner radii tokens.
pub mod layout;
/// UI and 3D viewport sRGB/linear color tokens.
pub mod palette;

pub use character_tints::{
    EYE_COLORS, HAIR_COLORS, SKIN_TONES, TintPreset, eye_color_rgb, hair_color_rgb, skin_tone_rgb,
};
pub use layout::{
    CARD_WIDTH_PX, CORNER_RADIUS_MD, CORNER_RADIUS_SM, PANEL_LEFT_WIDTH_PX, PANEL_RIGHT_WIDTH_PX,
    SPACING_MD, SPACING_SM, SPACING_XS, THUMB_SIZE_PX, grid_columns_for_width,
};
pub use palette::{
    ACCENT_LEAF, ACCENT_SKY, BG_CANVAS, BG_CARD, BG_CARD_ACTIVE, BG_PANEL, BORDER_SUBTLE,
    DARK_ACCENT_LEAF, DARK_ACCENT_SKY, DARK_BG_CANVAS, DARK_BG_CARD, DARK_BG_CARD_ACTIVE,
    DARK_BG_PANEL, DARK_BORDER_SUBTLE, DARK_TEXT_MUTED, DARK_TEXT_ON_ACCENT, DARK_TEXT_PRIMARY,
    DARK_THUMB_BG_CLEAR, DARK_VIEWPORT_CLEAR, RgbaToken, TEXT_MUTED, TEXT_ON_ACCENT, TEXT_PRIMARY,
    THUMB_BG_CLEAR, VIEWPORT_CLEAR, VIEWPORT_GRID,
};
