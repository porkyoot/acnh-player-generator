//! UI and 3D viewport color tokens in sRGB and linear space.

/// An 8-bit sRGB + alpha design token color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RgbaToken {
    /// Red channel (`0..=255`).
    pub r: u8,
    /// Green channel (`0..=255`).
    pub g: u8,
    /// Blue channel (`0..=255`).
    pub b: u8,
    /// Alpha channel (`0..=255`).
    pub a: u8,
}

impl RgbaToken {
    /// Creates an opaque sRGB token (`a = 255`).
    #[must_use]
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Creates an sRGB token with explicit alpha.
    #[must_use]
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Converts the token into normalized sRGB `[0.0, 1.0]` floats.
    #[must_use]
    pub fn to_srgb_f32(self) -> [f32; 4] {
        [
            f32::from(self.r) / 255.0,
            f32::from(self.g) / 255.0,
            f32::from(self.b) / 255.0,
            f32::from(self.a) / 255.0,
        ]
    }
}

/// Primary warm cream background surface inspired by ACNH UI cards.
pub const BG_CANVAS: RgbaToken = RgbaToken::rgb(246, 241, 227);
/// Side panel warm parchment background.
pub const BG_PANEL: RgbaToken = RgbaToken::rgb(238, 231, 212);
/// Item card background surface.
pub const BG_CARD: RgbaToken = RgbaToken::rgb(252, 249, 240);
/// Equipped/selected item card highlight background.
pub const BG_CARD_ACTIVE: RgbaToken = RgbaToken::rgb(212, 238, 215);
/// Signature cozy leaf green accent (WCAG AA contrast with [`TEXT_ON_ACCENT`]).
pub const ACCENT_LEAF: RgbaToken = RgbaToken::rgb(46, 134, 86);
/// Crisp warm cream text rendered atop [`ACCENT_LEAF`] pills and CTA buttons.
pub const TEXT_ON_ACCENT: RgbaToken = RgbaToken::rgb(252, 250, 245);
/// Warm sky blue secondary accent.
pub const ACCENT_SKY: RgbaToken = RgbaToken::rgb(96, 169, 214);
/// Primary dark roast ink text color.
pub const TEXT_PRIMARY: RgbaToken = RgbaToken::rgb(58, 48, 38);
/// Muted warm cocoa secondary text color.
pub const TEXT_MUTED: RgbaToken = RgbaToken::rgb(122, 108, 92);
/// Subtle card/panel divider border.
pub const BORDER_SUBTLE: RgbaToken = RgbaToken::rgb(214, 203, 180);
/// 3D viewport background clear color (soft studio cream-sky).
pub const VIEWPORT_CLEAR: RgbaToken = RgbaToken::rgb(225, 234, 236);
/// 3D browser thumbnail card backdrop clear color (soft warm studio mist).
pub const THUMB_BG_CLEAR: RgbaToken = RgbaToken::rgb(236, 242, 238);
/// 3D viewport ground grid line color.
pub const VIEWPORT_GRID: RgbaToken = RgbaToken::rgba(145, 158, 162, 140);

/// Cozy evening slate canvas backdrop for dark mode.
pub const DARK_BG_CANVAS: RgbaToken = RgbaToken::rgb(28, 33, 38);
/// Warm cabin evening panel surface for dark mode.
pub const DARK_BG_PANEL: RgbaToken = RgbaToken::rgb(35, 41, 47);
/// Soft slate item card surface for dark mode.
pub const DARK_BG_CARD: RgbaToken = RgbaToken::rgb(44, 52, 59);
/// Moonlit moss green highlight card surface for equipped items in dark mode.
pub const DARK_BG_CARD_ACTIVE: RgbaToken = RgbaToken::rgb(45, 76, 62);
/// Luminous cozy leaf green primary accent for dark mode.
pub const DARK_ACCENT_LEAF: RgbaToken = RgbaToken::rgb(78, 174, 118);
/// Deep forest ink rendered atop [`DARK_ACCENT_LEAF`] pills and CTA buttons.
pub const DARK_TEXT_ON_ACCENT: RgbaToken = RgbaToken::rgb(20, 32, 26);
/// Soft moonlight sky blue secondary accent for dark mode.
pub const DARK_ACCENT_SKY: RgbaToken = RgbaToken::rgb(126, 194, 238);
/// Warm parchment cream primary text color for dark mode.
pub const DARK_TEXT_PRIMARY: RgbaToken = RgbaToken::rgb(240, 234, 220);
/// Soft driftwood muted secondary text color for dark mode.
pub const DARK_TEXT_MUTED: RgbaToken = RgbaToken::rgb(176, 168, 152);
/// Gentle twilight divider border for dark mode.
pub const DARK_BORDER_SUBTLE: RgbaToken = RgbaToken::rgb(68, 76, 84);
/// 3D viewport background clear color for dark mode (cozy twilight slate).
pub const DARK_VIEWPORT_CLEAR: RgbaToken = RgbaToken::rgb(34, 41, 48);
/// 3D browser thumbnail card backdrop clear color for dark mode.
pub const DARK_THUMB_BG_CLEAR: RgbaToken = RgbaToken::rgb(38, 46, 54);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgba_token_constructors_and_conversion_are_exact() {
        let opaque = RgbaToken::rgb(51, 102, 204);
        assert_eq!(opaque.r, 51);
        assert_eq!(opaque.g, 102);
        assert_eq!(opaque.b, 204);
        assert_eq!(opaque.a, 255);

        let semi = RgbaToken::rgba(51, 255, 102, 153);
        let floats = semi.to_srgb_f32();
        assert!((floats[0] - 0.2).abs() < 1e-6);
        assert!((floats[1] - 1.0).abs() < 1e-6);
        assert!((floats[2] - 0.4).abs() < 1e-6);
        assert!((floats[3] - 0.6).abs() < 1e-6);
    }
}
