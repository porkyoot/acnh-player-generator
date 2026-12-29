//! Calibrated bone anchors and user per-slot transform adjustments.

use glam::{Mat4, Quat, Vec3};
use serde::{Deserialize, Serialize};

use crate::category::Category;

/// Target bone on `PlayerBody.dae` to which a wearable is bound.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnchorBone {
    /// Skinned directly in character world bind-pose (`Tops`, `Bottoms`, `Shoes`, `Bag`).
    SkinnedRoot,
    /// Rigidly or dynamically parented to the `Head` joint (`Hair`, `Cap`, `Accessory`).
    Head,
    /// Parented to the right hand (`Hand_R`) joint (`Umbrella`, `Tool`).
    RightHand,
}

impl AnchorBone {
    /// Returns the canonical `PlayerBody.dae` joint name for rigging.
    #[must_use]
    pub const fn joint_name(self) -> &'static str {
        match self {
            Self::SkinnedRoot => "Root",
            Self::Head => "Head",
            Self::RightHand => "Hand_R",
        }
    }
}

/// User-adjustable per-slot offset, yaw rotation, and uniform scale.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TransformTweak {
    /// Additive translation `[x, y, z]` in character space.
    pub offset: [f32; 3],
    /// Rotation around the vertical Y axis in degrees.
    pub yaw_deg: f32,
    /// Uniform scale factor (`1.0` = original scale).
    pub scale: f32,
}

impl Default for TransformTweak {
    fn default() -> Self {
        Self {
            offset: [0.0, 0.0, 0.0],
            yaw_deg: 0.0,
            scale: 1.0,
        }
    }
}

impl TransformTweak {
    /// Returns `true` when all values match identity defaults.
    #[must_use]
    pub fn is_identity(self) -> bool {
        self == Self::default()
    }
}

/// Calibrated anchor specification placing a wearable subtype onto `PlayerBody.dae`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlotAnchor {
    /// Target rig bone.
    pub bone: AnchorBone,
    /// Base world-space translation calibrated against `PlayerBody.dae` landmarks.
    pub base_offset: [f32; 3],
    /// Base pitch rotation around X in degrees (`180.0` flips `-Y` handheld shafts upright).
    pub base_rot_x_deg: f32,
}

impl SlotAnchor {
    /// Creates an upright anchor bound to `Head`.
    #[must_use]
    pub const fn head(base_offset: [f32; 3]) -> Self {
        Self {
            bone: AnchorBone::Head,
            base_offset,
            base_rot_x_deg: 0.0,
        }
    }

    /// Computes the combined 4x4 placement matrix from the calibrated anchor and user tweak.
    #[must_use]
    pub fn placement_matrix(self, tweak: TransformTweak) -> Mat4 {
        let translation = Vec3::new(
            self.base_offset[0] + tweak.offset[0],
            self.base_offset[1] + tweak.offset[1],
            self.base_offset[2] + tweak.offset[2],
        );
        let rotation = Quat::from_rotation_y(tweak.yaw_deg.to_radians())
            * Quat::from_rotation_x(self.base_rot_x_deg.to_radians());
        let scale = Vec3::splat(tweak.scale.max(0.05));
        Mat4::from_scale_rotation_translation(scale, rotation, translation)
    }
}

/// Returns the calibrated `PlayerBody.dae` anchor for `(category, subtype)`.
#[must_use]
pub fn calibrated_anchor(category: Category, subtype: &str) -> SlotAnchor {
    match category {
        Category::Hair => SlotAnchor::head([0.0, 8.957, -0.39]),
        Category::Cap => match subtype {
            "Hat" | "Hatery" => SlotAnchor::head([0.0, 12.167, -0.62]),
            "Mask" => SlotAnchor::head([0.0, 11.80, 2.55]),
            "Ornament" => SlotAnchor::head([0.0, 15.20, -0.62]),
            _ => SlotAnchor::head([0.0, 8.957, -0.39]),
        },
        Category::Accessory => match subtype {
            "Mouth" => SlotAnchor::head([0.0, 10.65, 3.05]),
            "Glassmouth" => SlotAnchor::head([0.0, 8.957, 0.70]),
            _ => SlotAnchor::head([0.0, 11.30, 3.00]),
        },
        Category::Handheld => SlotAnchor {
            bone: AnchorBone::RightHand,
            base_offset: [-5.233, 8.130, -0.300],
            base_rot_x_deg: 180.0,
        },
        Category::Body
        | Category::Tops
        | Category::Bottoms
        | Category::Socks
        | Category::Shoes
        | Category::Bag => SlotAnchor {
            bone: AnchorBone::SkinnedRoot,
            base_offset: [0.0; 3],
            base_rot_x_deg: 0.0,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calibrated_anchors_match_measured_player_landmarks() {
        let hair = calibrated_anchor(Category::Hair, "Normal");
        assert_eq!(hair.bone, AnchorBone::Head);
        assert_eq!(hair.bone.joint_name(), "Head");
        assert!((hair.base_offset[1] - 8.957).abs() < 1e-4);
        assert!((hair.base_offset[2] - -0.39).abs() < 1e-4);

        let glass = calibrated_anchor(Category::Accessory, "Glass");
        assert!((glass.base_offset[1] - 11.30).abs() < 1e-4);
        assert!((glass.base_offset[2] - 3.00).abs() < 1e-4);

        let mouth = calibrated_anchor(Category::Accessory, "Mouth");
        assert!((mouth.base_offset[1] - 10.65).abs() < 1e-4);
        assert!((mouth.base_offset[2] - 3.05).abs() < 1e-4);

        let glassmouth = calibrated_anchor(Category::Accessory, "Glassmouth");
        assert!((glassmouth.base_offset[1] - 8.957).abs() < 1e-4);
        assert!((glassmouth.base_offset[2] - 0.70).abs() < 1e-4);

        let mask = calibrated_anchor(Category::Cap, "Mask");
        assert!((mask.base_offset[1] - 11.80).abs() < 1e-4);

        let ornament = calibrated_anchor(Category::Cap, "Ornament");
        assert!((ornament.base_offset[1] - 15.20).abs() < 1e-4);
        assert!((ornament.base_offset[2] - -0.62).abs() < 1e-4);

        let hat = calibrated_anchor(Category::Cap, "Hat");
        assert!((hat.base_offset[1] - 12.167).abs() < 1e-4);
        let wig = calibrated_anchor(Category::Cap, "Wig");
        assert!((wig.base_offset[1] - 8.957).abs() < 1e-4);

        let hand = calibrated_anchor(Category::Handheld, "Umbrella");
        assert_eq!(hand.bone, AnchorBone::RightHand);
        assert_eq!(hand.bone.joint_name(), "Hand_R");
        assert!((hand.base_offset[0] - -5.233).abs() < 1e-4);
        assert!((hand.base_offset[1] - 8.130).abs() < 1e-4);
        assert!((hand.base_offset[2] - -0.300).abs() < 1e-4);
        assert!((hand.base_rot_x_deg - 180.0).abs() < 1e-4);

        let top = calibrated_anchor(Category::Tops, "Top");
        assert_eq!(top.bone, AnchorBone::SkinnedRoot);
        assert_eq!(top.bone.joint_name(), "Root");
        assert_eq!(top.base_offset, [0.0, 0.0, 0.0]);
    }

    #[test]
    fn placement_matrix_combines_base_offset_yaw_and_clamped_scale() {
        let tweak = TransformTweak::default();
        assert!(tweak.is_identity());
        assert!(
            !(TransformTweak {
                offset: [0.1, 0.0, 0.0],
                ..tweak
            })
            .is_identity()
        );
        assert!(
            !(TransformTweak {
                yaw_deg: 1.0,
                ..tweak
            })
            .is_identity()
        );

        let moved = TransformTweak {
            offset: [1.0, 2.0, -0.5],
            yaw_deg: 90.0,
            scale: 2.0,
        };
        assert!(!moved.is_identity());

        let anchor = SlotAnchor {
            bone: AnchorBone::Head,
            base_offset: [0.0, 8.0, 1.0],
            base_rot_x_deg: 0.0,
        };
        let mat = anchor.placement_matrix(moved);
        let transformed = mat.transform_point3(Vec3::new(1.0, 0.0, 0.0));
        assert!((transformed.x - 1.0).abs() < 1e-4);
        assert!((transformed.y - 10.0).abs() < 1e-4);
        assert!((transformed.z - -1.5).abs() < 1e-4);

        let tiny = TransformTweak {
            offset: [0.0; 3],
            yaw_deg: 0.0,
            scale: 0.0,
        };
        let clamped = anchor.placement_matrix(tiny).transform_vector3(Vec3::X);
        assert!((clamped.x - 0.05).abs() < 1e-5);
    }
}
