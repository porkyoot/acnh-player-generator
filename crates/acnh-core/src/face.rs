//! Base player face, nose, cheek, and visibility types.

use alloc::string::String;
use serde::{Deserialize, Serialize};

/// Selectable nose sub-meshes inside `PlayerBody.dae`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum NoseStyle {
    /// Classic triangle nose (`Nose00__mNose`).
    #[default]
    Nose00,
    /// Round button nose (`Nose01__mNose`).
    Nose01,
    /// Oval/square nose (`Nose02__mNose`).
    Nose02,
}

impl NoseStyle {
    /// All selectable nose styles.
    pub const ALL: &[Self] = &[Self::Nose00, Self::Nose01, Self::Nose02];

    /// Geometry prefix inside `PlayerBody.dae` matching this nose style.
    #[must_use]
    pub const fn geometry_prefix(self) -> &'static str {
        match self {
            Self::Nose00 => "Nose00",
            Self::Nose01 => "Nose01",
            Self::Nose02 => "Nose02",
        }
    }
}

/// Selectable cheek blush overlays on `PlayerBody.dae` (`Body__mCheek`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CheekStyle {
    /// Hide cheek blush overlay.
    None,
    /// Cheek texture index `0` (`mCheek_Alb.0.png`).
    #[default]
    Style0,
    /// Cheek texture index `1` (`mCheek_Alb.1.png`).
    Style1,
    /// Cheek texture index `2` (`mCheek_Alb.2.png`).
    Style2,
}

impl CheekStyle {
    /// All selectable cheek styles.
    pub const ALL: &[Self] = &[Self::None, Self::Style0, Self::Style1, Self::Style2];

    /// Texture frame index (`0..=2`), or `None` when hidden.
    #[must_use]
    pub const fn texture_index(self) -> Option<u8> {
        match self {
            Self::None => None,
            Self::Style0 => Some(0),
            Self::Style1 => Some(1),
            Self::Style2 => Some(2),
        }
    }
}

/// Explicit visibility state for an equipped slot (avoids multi-bool structs).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SlotVisibility {
    /// Render and export this slot.
    #[default]
    Visible,
    /// Temporarily muted by the user.
    Hidden,
}

impl SlotVisibility {
    /// Flips between [`Self::Visible`] and [`Self::Hidden`].
    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::Visible => Self::Hidden,
            Self::Hidden => Self::Visible,
        }
    }
}

/// Policy controlling automatic swap to cap-compatible hair when wearing hats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CapHairMode {
    /// Automatically swap `PlayerHairXX` to `PlayerHairCapXX` under hats.
    #[default]
    AutoCapHair,
    /// Keep the exact selected hair mesh even under hats.
    ManualHair,
}

impl CapHairMode {
    /// Toggles between automatic cap-hair substitution and manual hair.
    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::AutoCapHair => Self::ManualHair,
            Self::ManualHair => Self::AutoCapHair,
        }
    }
}

/// Base player face & body appearance settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FaceConfig {
    /// Selected skin tone preset index (`0..8`).
    pub skin_tone_idx: usize,
    /// Selected hair color preset index (`0..16`).
    pub hair_color_idx: usize,
    /// Selected eye iris color preset index (`0..8`).
    #[serde(default)]
    pub eye_color_idx: usize,
    /// Normalized sRGB skin tint multiplier.
    pub skin_rgb: [f32; 3],
    /// Normalized sRGB hair tint multiplier.
    pub hair_rgb: [f32; 3],
    /// Normalized sRGB eye iris tint multiplier.
    #[serde(default = "default_eye_rgb")]
    pub eye_rgb: [f32; 3],
    /// Active nose geometry variant.
    pub nose: NoseStyle,
    /// Active cheek blush style.
    pub cheek: CheekStyle,
    /// Selected `Player/Eye` variant ID.
    pub eye_id: String,
    /// Eye expression frame (`0..=15`).
    pub eye_frame: u8,
    /// Selected `Player/Mouth` variant ID.
    pub mouth_id: String,
    /// Mouth expression frame (`0..=8`).
    pub mouth_frame: u8,
}

const fn default_eye_rgb() -> [f32; 3] {
    [0.16, 0.15, 0.14]
}

impl Default for FaceConfig {
    fn default() -> Self {
        Self {
            skin_tone_idx: 1,
            hair_color_idx: 1,
            eye_color_idx: 0,
            skin_rgb: [0.98, 0.84, 0.73],
            hair_rgb: [0.53, 0.33, 0.21],
            eye_rgb: default_eye_rgb(),
            nose: NoseStyle::Nose00,
            cheek: CheekStyle::Style0,
            eye_id: String::from("PlayerEye00"),
            eye_frame: 0,
            mouth_id: String::from("PlayerMouth00"),
            mouth_frame: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn face_enums_and_toggles_cover_all_variants() {
        assert_eq!(NoseStyle::ALL.len(), 3);
        assert_eq!(NoseStyle::Nose00.geometry_prefix(), "Nose00");
        assert_eq!(NoseStyle::Nose01.geometry_prefix(), "Nose01");
        assert_eq!(NoseStyle::Nose02.geometry_prefix(), "Nose02");

        assert_eq!(CheekStyle::ALL.len(), 4);
        assert_eq!(CheekStyle::None.texture_index(), None);
        assert_eq!(CheekStyle::Style0.texture_index(), Some(0));
        assert_eq!(CheekStyle::Style1.texture_index(), Some(1));
        assert_eq!(CheekStyle::Style2.texture_index(), Some(2));

        assert_eq!(SlotVisibility::Visible.toggle(), SlotVisibility::Hidden);
        assert_eq!(SlotVisibility::Hidden.toggle(), SlotVisibility::Visible);
        assert_eq!(CapHairMode::AutoCapHair.toggle(), CapHairMode::ManualHair);
        assert_eq!(CapHairMode::ManualHair.toggle(), CapHairMode::AutoCapHair);
    }
}
