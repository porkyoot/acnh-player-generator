//! Curated skeletal poses for real-time viewport skinning and posed `.glb` export.

use serde::{Deserialize, Serialize};

/// Named bone rotation in character world space (`[pitch_x, yaw_y, roll_z]` in degrees).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoneWorldRot {
    /// Canonical `PlayerBody.dae` joint name (e.g. `"Arm_1_R"`, `"Head"`).
    pub bone: &'static str,
    /// Intrinsic XYZ world-space rotation degrees `[pitch_x, yaw_y, roll_z]`.
    pub euler_deg: [f32; 3],
}

/// Selectable character poses applied to the rigged skeleton in viewport and `.glb` export.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CharacterPose {
    /// Neutral `PlayerBody.dae` T-pose bind posture.
    #[default]
    TPose,
    /// Natural standing idle posture with relaxed arms.
    Relaxed,
    /// Cheerful one-handed greeting wave.
    Wave,
    /// Joyful two-handed celebration pose.
    Cheer,
    /// Action-ready right-hand tool presentation posture.
    HoldTool,
    /// Curious thinking pose with tilted head.
    Think,
    /// Startled gasp with hands raised near cheeks.
    Surprise,
    /// Bashful inward posture with a gentle head tuck.
    Shy,
    /// Seated pose with knees bent forward and hands on lap.
    Sit,
    /// Sleepy dozing posture with a relaxed drooping head.
    Sleep,
}

impl CharacterPose {
    /// All selectable poses in UI display order.
    pub const ALL: &[Self] = &[
        Self::TPose,
        Self::Relaxed,
        Self::Wave,
        Self::Cheer,
        Self::HoldTool,
        Self::Think,
        Self::Surprise,
        Self::Shy,
        Self::Sit,
        Self::Sleep,
    ];

    /// Stable lowercase CLI/config slug.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::TPose => "tpose",
            Self::Relaxed => "relaxed",
            Self::Wave => "wave",
            Self::Cheer => "cheer",
            Self::HoldTool => "hold_tool",
            Self::Think => "think",
            Self::Surprise => "surprise",
            Self::Shy => "shy",
            Self::Sit => "sit",
            Self::Sleep => "sleep",
        }
    }

    /// Parses a pose slug (case-insensitive).
    #[must_use]
    pub fn from_slug(raw: &str) -> Option<Self> {
        let lower = raw.trim().to_ascii_lowercase();
        Self::ALL
            .iter()
            .copied()
            .find(|p| p.slug() == lower.as_str())
    }

    /// Returns world-space joint rotations composing this pose.
    #[must_use]
    pub const fn bone_rotations(self) -> &'static [BoneWorldRot] {
        match self {
            Self::TPose => &[],
            Self::Relaxed => POSE_RELAXED,
            Self::Wave => POSE_WAVE,
            Self::Cheer => POSE_CHEER,
            Self::HoldTool => POSE_HOLD_TOOL,
            Self::Think => POSE_THINK,
            Self::Surprise => POSE_SURPRISE,
            Self::Shy => POSE_SHY,
            Self::Sit => POSE_SIT,
            Self::Sleep => POSE_SLEEP,
        }
    }
}

const fn rot(bone: &'static str, euler_deg: [f32; 3]) -> BoneWorldRot {
    BoneWorldRot { bone, euler_deg }
}

const POSE_RELAXED: &[BoneWorldRot] = &[
    rot("Spine_2", [2.0, -4.0, 0.0]),
    rot("Head", [2.0, 5.0, -3.0]),
    rot("Arm_1_L", [4.0, 6.0, -56.0]),
    rot("Arm_2_L", [0.0, 14.0, -10.0]),
    rot("Arm_1_R", [4.0, -6.0, 56.0]),
    rot("Arm_2_R", [0.0, -14.0, 10.0]),
    rot("Leg_1_L", [0.0, 4.0, 3.0]),
    rot("Leg_1_R", [0.0, -4.0, -3.0]),
];

const POSE_WAVE: &[BoneWorldRot] = &[
    rot("Spine_2", [-3.0, -6.0, 4.0]),
    rot("Head", [-4.0, 8.0, -9.0]),
    rot("Arm_1_L", [-10.0, 12.0, 42.0]),
    rot("Arm_2_L", [0.0, 18.0, 58.0]),
    rot("Hand_L", [0.0, 0.0, 10.0]),
    rot("Arm_1_R", [5.0, -8.0, 56.0]),
    rot("Arm_2_R", [0.0, -14.0, 10.0]),
    rot("Leg_1_L", [4.0, 5.0, 4.0]),
    rot("Leg_1_R", [-4.0, -5.0, -4.0]),
];

const POSE_CHEER: &[BoneWorldRot] = &[
    rot("Spine_2", [-6.0, 0.0, 0.0]),
    rot("Head", [-8.0, 0.0, 4.0]),
    rot("Arm_1_L", [-14.0, 12.0, 48.0]),
    rot("Arm_2_L", [0.0, 10.0, 18.0]),
    rot("Arm_1_R", [-14.0, -12.0, -48.0]),
    rot("Arm_2_R", [0.0, -10.0, -18.0]),
    rot("Leg_1_L", [-6.0, 6.0, 7.0]),
    rot("Leg_1_R", [-6.0, -6.0, -7.0]),
];

const POSE_HOLD_TOOL: &[BoneWorldRot] = &[
    rot("Spine_2", [3.0, 8.0, 0.0]),
    rot("Head", [2.0, -6.0, -3.0]),
    rot("Arm_1_L", [6.0, 10.0, -52.0]),
    rot("Arm_2_L", [0.0, 20.0, -12.0]),
    rot("Arm_1_R", [8.0, 28.0, 44.0]),
    rot("Arm_2_R", [-10.0, 24.0, -24.0]),
    rot("Hand_R", [-10.0, 6.0, -24.0]),
    rot("Leg_1_L", [6.0, 6.0, 4.0]),
    rot("Leg_1_R", [-6.0, -6.0, -4.0]),
];

const POSE_THINK: &[BoneWorldRot] = &[
    rot("Spine_2", [3.0, -6.0, 3.0]),
    rot("Head", [6.0, 10.0, -12.0]),
    rot("Arm_1_L", [4.0, 14.0, -54.0]),
    rot("Arm_2_L", [0.0, 28.0, -12.0]),
    rot("Arm_1_R", [14.0, 42.0, 22.0]),
    rot("Arm_2_R", [-18.0, 56.0, 34.0]),
    rot("Leg_1_L", [0.0, 4.0, 3.0]),
    rot("Leg_1_R", [0.0, -4.0, -3.0]),
];

const POSE_SURPRISE: &[BoneWorldRot] = &[
    rot("Spine_2", [-10.0, 0.0, 0.0]),
    rot("Head", [-10.0, 0.0, 0.0]),
    rot("Arm_1_L", [10.0, -36.0, 22.0]),
    rot("Arm_2_L", [-24.0, -44.0, 48.0]),
    rot("Arm_1_R", [10.0, 36.0, -22.0]),
    rot("Arm_2_R", [-24.0, 44.0, -48.0]),
    rot("Leg_1_L", [8.0, 6.0, 8.0]),
    rot("Leg_1_R", [8.0, -6.0, -8.0]),
];

const POSE_SHY: &[BoneWorldRot] = &[
    rot("Spine_2", [6.0, -6.0, 4.0]),
    rot("Head", [12.0, 8.0, -10.0]),
    rot("Arm_1_L", [12.0, -32.0, -44.0]),
    rot("Arm_2_L", [0.0, -36.0, -10.0]),
    rot("Arm_1_R", [12.0, 32.0, 44.0]),
    rot("Arm_2_R", [0.0, 36.0, 10.0]),
    rot("Leg_1_L", [0.0, -10.0, -3.0]),
    rot("Leg_1_R", [0.0, 10.0, 3.0]),
];

const POSE_SIT: &[BoneWorldRot] = &[
    rot("Spine_2", [5.0, 0.0, 0.0]),
    rot("Head", [-4.0, 4.0, 3.0]),
    rot("Arm_1_L", [12.0, -14.0, -48.0]),
    rot("Arm_2_L", [0.0, -22.0, -14.0]),
    rot("Arm_1_R", [12.0, 14.0, 48.0]),
    rot("Arm_2_R", [0.0, 22.0, 14.0]),
    rot("Leg_1_L", [-82.0, 8.0, 6.0]),
    rot("Leg_2_L", [78.0, 0.0, 0.0]),
    rot("Leg_1_R", [-82.0, -8.0, -6.0]),
    rot("Leg_2_R", [78.0, 0.0, 0.0]),
];

const POSE_SLEEP: &[BoneWorldRot] = &[
    rot("Spine_2", [10.0, 0.0, 4.0]),
    rot("Head", [22.0, -6.0, 14.0]),
    rot("Arm_1_L", [8.0, 8.0, -62.0]),
    rot("Arm_2_L", [0.0, 14.0, -8.0]),
    rot("Arm_1_R", [8.0, -8.0, 62.0]),
    rot("Arm_2_R", [0.0, -14.0, 8.0]),
    rot("Leg_1_L", [0.0, 3.0, 2.0]),
    rot("Leg_1_R", [0.0, -3.0, -2.0]),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pose_slugs_roundtrip_and_non_tpose_entries_define_bone_rotations() {
        assert_eq!(CharacterPose::ALL.len(), 10);
        assert_eq!(CharacterPose::TPose.bone_rotations(), []);
        for &pose in CharacterPose::ALL {
            assert_eq!(CharacterPose::from_slug(pose.slug()), Some(pose));
            if pose != CharacterPose::TPose {
                assert_ne!(pose.bone_rotations(), []);
            }
        }
        assert_eq!(CharacterPose::from_slug("unknown"), None);
    }
}
