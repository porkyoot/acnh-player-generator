//! ACNH character skin-tone and hair-color preset multipliers (`0.0..=1.0` sRGB).

/// Named RGB tint preset (`[r, g, b]` in normalized sRGB `[0.0, 1.0]`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TintPreset {
    /// Human-readable preset identifier.
    pub id: &'static str,
    /// Normalized sRGB multiplier `[r, g, b]`.
    pub rgb: [f32; 3],
}

/// 8 official-style ACNH player skin tone multipliers.
pub const SKIN_TONES: [TintPreset; 8] = [
    TintPreset {
        id: "skin-1",
        rgb: [1.00, 0.89, 0.81],
    },
    TintPreset {
        id: "skin-2",
        rgb: [0.98, 0.84, 0.73],
    },
    TintPreset {
        id: "skin-3",
        rgb: [0.95, 0.78, 0.64],
    },
    TintPreset {
        id: "skin-4",
        rgb: [0.89, 0.70, 0.54],
    },
    TintPreset {
        id: "skin-5",
        rgb: [0.78, 0.57, 0.41],
    },
    TintPreset {
        id: "skin-6",
        rgb: [0.64, 0.44, 0.30],
    },
    TintPreset {
        id: "skin-7",
        rgb: [0.48, 0.32, 0.22],
    },
    TintPreset {
        id: "skin-8",
        rgb: [0.35, 0.23, 0.16],
    },
];

/// 16 official-style ACNH hair color multipliers applied to `_AlbGry.png`.
pub const HAIR_COLORS: [TintPreset; 16] = [
    TintPreset {
        id: "hair-dark-brown",
        rgb: [0.31, 0.21, 0.16],
    },
    TintPreset {
        id: "hair-chestnut",
        rgb: [0.53, 0.33, 0.21],
    },
    TintPreset {
        id: "hair-auburn",
        rgb: [0.75, 0.34, 0.22],
    },
    TintPreset {
        id: "hair-blonde",
        rgb: [0.94, 0.81, 0.44],
    },
    TintPreset {
        id: "hair-platinum",
        rgb: [0.95, 0.93, 0.86],
    },
    TintPreset {
        id: "hair-charcoal",
        rgb: [0.18, 0.18, 0.20],
    },
    TintPreset {
        id: "hair-silver",
        rgb: [0.68, 0.71, 0.74],
    },
    TintPreset {
        id: "hair-coral-red",
        rgb: [0.86, 0.24, 0.26],
    },
    TintPreset {
        id: "hair-orange",
        rgb: [0.92, 0.53, 0.20],
    },
    TintPreset {
        id: "hair-pink",
        rgb: [0.94, 0.55, 0.73],
    },
    TintPreset {
        id: "hair-magenta",
        rgb: [0.78, 0.27, 0.58],
    },
    TintPreset {
        id: "hair-lavender",
        rgb: [0.65, 0.53, 0.86],
    },
    TintPreset {
        id: "hair-sky-blue",
        rgb: [0.38, 0.73, 0.92],
    },
    TintPreset {
        id: "hair-cobalt",
        rgb: [0.22, 0.39, 0.78],
    },
    TintPreset {
        id: "hair-mint",
        rgb: [0.43, 0.83, 0.68],
    },
    TintPreset {
        id: "hair-leaf-green",
        rgb: [0.33, 0.65, 0.36],
    },
];

/// 8 official-style ACNH player eye iris color multipliers applied to `mEye_Alb` alpha mask.
pub const EYE_COLORS: [TintPreset; 8] = [
    TintPreset {
        id: "eye-black",
        rgb: [0.16, 0.15, 0.14],
    },
    TintPreset {
        id: "eye-brown",
        rgb: [0.54, 0.30, 0.17],
    },
    TintPreset {
        id: "eye-green",
        rgb: [0.24, 0.60, 0.36],
    },
    TintPreset {
        id: "eye-blue",
        rgb: [0.22, 0.48, 0.84],
    },
    TintPreset {
        id: "eye-light-blue",
        rgb: [0.34, 0.74, 0.90],
    },
    TintPreset {
        id: "eye-grey",
        rgb: [0.56, 0.60, 0.64],
    },
    TintPreset {
        id: "eye-gold",
        rgb: [0.88, 0.64, 0.22],
    },
    TintPreset {
        id: "eye-purple",
        rgb: [0.58, 0.38, 0.82],
    },
];

/// Returns the skin tone RGB preset at `index`, defaulting to index `0` when out of bounds.
#[must_use]
pub fn skin_tone_rgb(index: usize) -> [f32; 3] {
    SKIN_TONES.get(index).map_or(SKIN_TONES[0].rgb, |p| p.rgb)
}

/// Returns the hair color RGB preset at `index`, defaulting to index `0` when out of bounds.
#[must_use]
pub fn hair_color_rgb(index: usize) -> [f32; 3] {
    HAIR_COLORS.get(index).map_or(HAIR_COLORS[0].rgb, |p| p.rgb)
}

/// Returns the eye iris color RGB preset at `index`, defaulting to index `0` when out of bounds.
#[must_use]
pub fn eye_color_rgb(index: usize) -> [f32; 3] {
    EYE_COLORS.get(index).map_or(EYE_COLORS[0].rgb, |p| p.rgb)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skin_tone_lookup_handles_valid_and_out_of_bounds_indices() {
        assert_eq!(skin_tone_rgb(0), SKIN_TONES[0].rgb);
        assert_eq!(skin_tone_rgb(7), SKIN_TONES[7].rgb);
        assert_eq!(skin_tone_rgb(8), SKIN_TONES[0].rgb);
        assert_ne!(skin_tone_rgb(3), skin_tone_rgb(0));
    }

    #[test]
    fn hair_and_eye_color_lookups_handle_valid_and_out_of_bounds_indices() {
        assert_eq!(hair_color_rgb(0), HAIR_COLORS[0].rgb);
        assert_eq!(hair_color_rgb(15), HAIR_COLORS[15].rgb);
        assert_eq!(hair_color_rgb(16), HAIR_COLORS[0].rgb);
        assert_ne!(hair_color_rgb(9), hair_color_rgb(0));

        assert_eq!(eye_color_rgb(0), EYE_COLORS[0].rgb);
        assert_eq!(eye_color_rgb(7), EYE_COLORS[7].rgb);
        assert_eq!(eye_color_rgb(8), EYE_COLORS[0].rgb);
        assert_ne!(eye_color_rgb(3), eye_color_rgb(0));
    }
}
