//! Pure `#![no_std]` wardrobe domain model, category pairing, and outfit state.

#![no_std]
extern crate alloc;

#[cfg(test)]
extern crate std;

/// Calibrated bone anchors and per-slot transform tweaks.
pub mod anchor;
/// Indexed wearable item catalog, variant grouping, and filtering.
pub mod catalog;
/// Wearable categories and equipable wardrobe slots.
pub mod category;
/// Active wardrobe outfit loadout state.
pub mod character;
/// Curated ACNH in-game facial expression presets.
pub mod expression;
/// Base player face, nose, cheek, and visibility types.
pub mod face;
/// Clothing mesh pairing (`Tops/Tex`, `Bottoms/Tex`) and variant stem parsing.
pub mod pairing;
/// Curated skeletal poses for viewport skinning and posed `.glb` export.
pub mod pose;

pub use anchor::{AnchorBone, SlotAnchor, TransformTweak, calibrated_anchor};
pub use catalog::{AssetKind, CatalogIndex, CatalogQuery, ItemGroup, VariantItem};
pub use category::{Category, WardrobeSlot};
pub use character::{EquippedSlot, OutfitState};
pub use expression::FaceExpression;
pub use face::{CapHairMode, CheekStyle, FaceConfig, NoseStyle, SlotVisibility};
pub use pairing::{
    accessory_hides_nose, cap_hides_hair, cap_hides_nose, cap_prefers_hat_hair, is_onepiece_stem,
    paired_cap_hair_stem, resolve_bottom_mesh, resolve_top_mesh, split_variant_stem,
};
pub use pose::{BoneWorldRot, CharacterPose};
