//! Curated ACNH in-game facial expression (reaction/emote) presets.

use serde::{Deserialize, Serialize};

use crate::face::FaceConfig;

/// Named island life-sim facial expression mapping to canonical `(eye_frame, mouth_frame)` pairs.
#[repr(usize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum FaceExpression {
    /// Classic relaxed smile (`Eye 0`, `Mouth 0`).
    #[default]
    Neutral,
    /// Open cheerful smile (`Eye 0`, `Mouth 1`).
    Happy,
    /// Iconic ACNH Joy reaction (`^ ^` eyes + big smile: `Eye 5`, `Mouth 2`).
    Joy,
    /// Delighted laugh (`> <` eyes + big smile: `Eye 7`, `Mouth 2`).
    Glee,
    /// Wide-eyed shock / gasp (`Eye 6`, `Mouth 8`).
    Surprised,
    /// Furrowed-brow aggravation (`Eye 3`, `Mouth 5`).
    Angry,
    /// Drooping sorrowful frown (`Eye 4`, `Mouth 3`).
    Sad,
    /// Peaceful closed eyes + soft yawn (`Eye 2`, `Mouth 7`).
    Sleepy,
    /// Half-lidded smug smile (`Eye 1`, `Mouth 0`).
    Smug,
    /// Sweet bashful arcs + tiny mouth (`Eye 5`, `Mouth 6`).
    Shy,
    /// Curious upward glance + small `o` (`Eye 12`, `Mouth 7`).
    Curious,
}

impl FaceExpression {
    /// All selectable facial expressions in UI display order.
    pub const ALL: &[Self] = &[
        Self::Neutral,
        Self::Happy,
        Self::Joy,
        Self::Glee,
        Self::Surprised,
        Self::Angry,
        Self::Sad,
        Self::Sleepy,
        Self::Smug,
        Self::Shy,
        Self::Curious,
    ];

    /// Stable lowercase CLI/config slug.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        const SLUGS: [&str; 11] = [
            "neutral",
            "happy",
            "joy",
            "glee",
            "surprised",
            "angry",
            "sad",
            "sleepy",
            "smug",
            "shy",
            "curious",
        ];
        SLUGS[self as usize]
    }

    /// Parses an expression slug (case-insensitive).
    #[must_use]
    pub fn from_slug(raw: &str) -> Option<Self> {
        let lower = raw.trim().to_ascii_lowercase();
        Self::ALL
            .iter()
            .copied()
            .find(|e| e.slug() == lower.as_str())
    }

    /// Returns the canonical `mEye_Alb.<frame>.png` index (`0..=15`).
    #[must_use]
    pub const fn eye_frame(self) -> u8 {
        match self {
            Self::Neutral | Self::Happy => 0,
            Self::Smug => 1,
            Self::Sleepy => 2,
            Self::Angry => 3,
            Self::Sad => 4,
            Self::Joy | Self::Shy => 5,
            Self::Surprised => 6,
            Self::Glee => 7,
            Self::Curious => 12,
        }
    }

    /// Returns the canonical `mMouth_Alb.<frame>.png` index (`0..=8`).
    #[must_use]
    pub const fn mouth_frame(self) -> u8 {
        match self {
            Self::Neutral | Self::Smug => 0,
            Self::Happy => 1,
            Self::Joy | Self::Glee => 2,
            Self::Sad => 3,
            Self::Angry => 5,
            Self::Shy => 6,
            Self::Sleepy | Self::Curious => 7,
            Self::Surprised => 8,
        }
    }

    /// Applies this expression's eye and mouth frames onto `face`.
    pub const fn apply_to(self, face: &mut FaceConfig) {
        face.eye_frame = self.eye_frame();
        face.mouth_frame = self.mouth_frame();
    }

    /// Returns the matching [`FaceExpression`] if `(eye_frame, mouth_frame)` equals a preset.
    #[must_use]
    pub fn matching(eye_frame: u8, mouth_frame: u8) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|e| e.eye_frame() == eye_frame && e.mouth_frame() == mouth_frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expressions_roundtrip_slugs_and_apply_valid_acnh_frame_ranges() {
        assert_eq!(FaceExpression::ALL.len(), 11);
        for &expr in FaceExpression::ALL {
            assert_eq!(FaceExpression::from_slug(expr.slug()), Some(expr));
            assert!(expr.eye_frame() <= 15);
            assert!(expr.mouth_frame() <= 8);
            let mut face = FaceConfig::default();
            expr.apply_to(&mut face);
            assert_eq!(
                FaceExpression::matching(face.eye_frame, face.mouth_frame),
                Some(expr)
            );
        }
        assert_eq!(FaceExpression::from_slug("unknown"), None);
    }
}
