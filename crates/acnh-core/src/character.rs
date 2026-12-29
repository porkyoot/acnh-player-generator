//! Active wardrobe outfit loadout state and slot conflict resolution.

use alloc::collections::BTreeMap;
use alloc::string::String;
use serde::{Deserialize, Serialize};

use crate::anchor::TransformTweak;
use crate::catalog::CatalogIndex;
use crate::category::WardrobeSlot;
use crate::face::{CapHairMode, FaceConfig, NoseStyle, SlotVisibility};
use crate::pairing::{
    accessory_hides_nose, cap_hides_hair, cap_hides_nose, cap_prefers_hat_hair, is_onepiece_stem,
    paired_cap_hair_stem,
};
use crate::pose::CharacterPose;

/// State of a single equipped item in a [`WardrobeSlot`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EquippedSlot {
    /// Selected [`crate::catalog::VariantItem::id`].
    pub variant_id: String,
    /// User visibility toggle.
    pub visibility: SlotVisibility,
    /// User fine-tune offset/rotation/scale.
    pub tweak: TransformTweak,
}

/// Complete player appearance and equipped wardrobe loadout.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OutfitState {
    /// Base character face, skin, and hair-tint configuration.
    pub face: FaceConfig,
    /// Automatic hat-hair substitution mode.
    pub cap_hair_mode: CapHairMode,
    /// Active skeletal pose applied in the viewport and `.glb` export.
    #[serde(default)]
    pub pose: CharacterPose,
    /// Equipped items keyed by [`WardrobeSlot`].
    pub slots: BTreeMap<WardrobeSlot, EquippedSlot>,
}

impl OutfitState {
    /// Equips `variant_id` into `slot`, preserving any existing transform tweak on that slot.
    pub fn equip(&mut self, slot: WardrobeSlot, variant_id: String) {
        let tweak = self.slots.get(&slot).map_or_default(|s| s.tweak);
        self.slots.insert(
            slot,
            EquippedSlot {
                variant_id,
                visibility: SlotVisibility::Visible,
                tweak,
            },
        );
    }

    /// Removes any item equipped in `slot`.
    pub fn unequip(&mut self, slot: WardrobeSlot) {
        self.slots.remove(&slot);
    }

    /// Toggles user visibility on `slot` if occupied.
    pub fn toggle_visibility(&mut self, slot: WardrobeSlot) {
        if let Some(entry) = self.slots.get_mut(&slot) {
            entry.visibility = entry.visibility.toggle();
        }
    }

    /// Resolves whether `slot` should be rendered after slot-conflict rules (`Onepiece`, `Wig`).
    #[must_use]
    pub fn is_slot_effective(&self, slot: WardrobeSlot, catalog: &CatalogIndex) -> bool {
        let Some(entry) = self.slots.get(&slot) else {
            return false;
        };
        if entry.visibility == SlotVisibility::Hidden {
            return false;
        }
        if slot == WardrobeSlot::Bottoms && self.has_visible_onepiece() {
            return false;
        }
        if slot == WardrobeSlot::Hair && self.has_hair_hiding_cap(catalog) {
            return false;
        }
        true
    }

    /// Resolves the effective hair directory (substituting `PlayerHairCapXX` under hats when enabled).
    #[must_use]
    pub fn effective_hair_dir<'a>(&self, catalog: &'a CatalogIndex) -> Option<&'a str> {
        if !self.is_slot_effective(WardrobeSlot::Hair, catalog) {
            return None;
        }
        let hair = self.slots.get(&WardrobeSlot::Hair)?;
        let (_, hair_var) = catalog.find_variant(&hair.variant_id)?;
        if self.cap_hair_mode == CapHairMode::AutoCapHair
            && self.has_hat_preferring_cap(catalog)
            && let Some(cap_hair_id) = paired_cap_hair_stem(&hair.variant_id)
            && let Some(cap_dir) = catalog.cap_hairs.get(&cap_hair_id)
        {
            return Some(cap_dir.as_str());
        }
        Some(hair_var.rel_dir.as_str())
    }

    /// Resolves the effective nose mesh (`None` when hidden by a snout, mask, or full-face cap).
    #[must_use]
    pub fn effective_nose(&self, catalog: &CatalogIndex) -> Option<NoseStyle> {
        let hidden_by_acc = self.slots.get(&WardrobeSlot::Accessory).is_some_and(|acc| {
            acc.visibility == SlotVisibility::Visible && accessory_hides_nose(&acc.variant_id)
        });
        let hidden_by_cap = self.slots.get(&WardrobeSlot::Cap).is_some_and(|cap| {
            cap.visibility == SlotVisibility::Visible
                && catalog
                    .find_variant(&cap.variant_id)
                    .is_some_and(|(group, _)| cap_hides_nose(&group.subtype))
        });
        if hidden_by_acc || hidden_by_cap {
            None
        } else {
            Some(self.face.nose)
        }
    }

    fn has_visible_onepiece(&self) -> bool {
        self.slots.get(&WardrobeSlot::Tops).is_some_and(|top| {
            top.visibility == SlotVisibility::Visible && is_onepiece_stem(&top.variant_id)
        })
    }

    fn has_hair_hiding_cap(&self, catalog: &CatalogIndex) -> bool {
        self.slots.get(&WardrobeSlot::Cap).is_some_and(|cap| {
            cap.visibility == SlotVisibility::Visible
                && catalog
                    .find_variant(&cap.variant_id)
                    .is_some_and(|(group, _)| cap_hides_hair(&group.subtype))
        })
    }

    fn has_hat_preferring_cap(&self, catalog: &CatalogIndex) -> bool {
        self.slots.get(&WardrobeSlot::Cap).is_some_and(|cap| {
            cap.visibility == SlotVisibility::Visible
                && catalog
                    .find_variant(&cap.variant_id)
                    .is_some_and(|(group, _)| cap_prefers_hat_hair(&group.subtype))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    #[test]
    fn equip_mutations_preserve_tweaks_and_reset_visibility() {
        let mut outfit = OutfitState::default();
        outfit.equip(WardrobeSlot::Cap, String::from("CapHatAcorn0"));
        if let Some(slot) = outfit.slots.get_mut(&WardrobeSlot::Cap) {
            slot.tweak.offset = [0.5, 1.0, -0.25];
            slot.visibility = SlotVisibility::Hidden;
        }
        outfit.equip(WardrobeSlot::Cap, String::from("CapHatAcorn1"));
        let updated = outfit.slots.get(&WardrobeSlot::Cap);
        assert_eq!(updated.map(|s| s.tweak.offset), Some([0.5, 1.0, -0.25]));
        assert_eq!(updated.map(|s| s.visibility), Some(SlotVisibility::Visible));
    }
}
