//! Wearable categories and equipable wardrobe slots.

use serde::{Deserialize, Serialize};

/// Top-level asset browsing category in the Wardrobe Explorer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Category {
    /// Base player face and body customization (`Eye`, `Mouth`, `Nose`, `Cheek`, `Skin`).
    Body,
    /// Player hair meshes (`Player/Hair/*`).
    Hair,
    /// Headwear, hats, wigs, helmets, masks, and hair ornaments (`Cap/*`).
    Cap,
    /// Face accessories such as glasses, beards, and mouth props (`Accessory/*`).
    Accessory,
    /// Shirts, coats, dresses, and wetsuits (`Tops/Tex/*` + `Player/Tops/*`).
    Tops,
    /// Pants, shorts, skirts, and aprons (`Bottoms/Tex/*` + `Player/Bottoms/*`).
    Bottoms,
    /// Socks and tights (`Socks/Tex/*` applied onto `PlayerBody`).
    Socks,
    /// Footwear (`Shoes/*`).
    Shoes,
    /// Backpacks and shoulder bags (`Bag/*`).
    Bag,
    /// Umbrellas and handheld tools (`Umbrella/*`, `Tool/*`).
    Handheld,
}

impl Category {
    /// Ordered list of all browser categories.
    pub const ALL: &[Self] = &[
        Self::Body,
        Self::Hair,
        Self::Cap,
        Self::Accessory,
        Self::Tops,
        Self::Bottoms,
        Self::Socks,
        Self::Shoes,
        Self::Bag,
        Self::Handheld,
    ];

    /// Canonical lowercase slug identifier.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Body => "body",
            Self::Hair => "hair",
            Self::Cap => "cap",
            Self::Accessory => "accessory",
            Self::Tops => "tops",
            Self::Bottoms => "bottoms",
            Self::Socks => "socks",
            Self::Shoes => "shoes",
            Self::Bag => "bag",
            Self::Handheld => "handheld",
        }
    }
}

/// Equipable wardrobe slot on the player character (excludes base `Body` controls).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum WardrobeSlot {
    /// Hairstyle slot.
    Hair,
    /// Hat / wig / helmet / ornament slot.
    Cap,
    /// Glasses / face accessory slot.
    Accessory,
    /// Upper-body or one-piece outfit slot.
    Tops,
    /// Lower-body pants or skirt slot.
    Bottoms,
    /// Socks texture slot on `PlayerBody`.
    Socks,
    /// Footwear slot.
    Shoes,
    /// Backpack / shoulder bag slot.
    Bag,
    /// Right-hand tool or umbrella slot.
    Handheld,
}

impl WardrobeSlot {
    /// Ordered list of all equipable wardrobe slots.
    pub const ALL: &[Self] = &[
        Self::Hair,
        Self::Cap,
        Self::Accessory,
        Self::Tops,
        Self::Bottoms,
        Self::Socks,
        Self::Shoes,
        Self::Bag,
        Self::Handheld,
    ];

    /// Converts a browser [`Category`] into its corresponding [`WardrobeSlot`], if equipable.
    #[must_use]
    pub const fn from_category(category: Category) -> Option<Self> {
        match category {
            Category::Body => None,
            Category::Hair => Some(Self::Hair),
            Category::Cap => Some(Self::Cap),
            Category::Accessory => Some(Self::Accessory),
            Category::Tops => Some(Self::Tops),
            Category::Bottoms => Some(Self::Bottoms),
            Category::Socks => Some(Self::Socks),
            Category::Shoes => Some(Self::Shoes),
            Category::Bag => Some(Self::Bag),
            Category::Handheld => Some(Self::Handheld),
        }
    }

    /// Converts this slot back to its [`Category`].
    #[must_use]
    pub const fn to_category(self) -> Category {
        match self {
            Self::Hair => Category::Hair,
            Self::Cap => Category::Cap,
            Self::Accessory => Category::Accessory,
            Self::Tops => Category::Tops,
            Self::Bottoms => Category::Bottoms,
            Self::Socks => Category::Socks,
            Self::Shoes => Category::Shoes,
            Self::Bag => Category::Bag,
            Self::Handheld => Category::Handheld,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_slot_round_trip_is_consistent() {
        assert_eq!(WardrobeSlot::from_category(Category::Body), None);
        assert_eq!(Category::Body.slug(), "body");
        for &slot in WardrobeSlot::ALL {
            let cat = slot.to_category();
            assert_eq!(WardrobeSlot::from_category(cat), Some(slot));
            assert_ne!(cat.slug(), "");
        }
        assert_eq!(Category::ALL.len(), WardrobeSlot::ALL.len() + 1);
    }
}
