//! Integration tests for `OutfitState` conflict rules, visibility, and hat-hair substitution.

use std::collections::BTreeMap;

use acnh_core::{
    AssetKind, CapHairMode, CatalogIndex, Category, CheekStyle, ItemGroup, NoseStyle, OutfitState,
    SlotVisibility, VariantItem, WardrobeSlot,
};

fn single_group(category: Category, subtype: &str, id: &str, rel_dir: &str) -> ItemGroup {
    ItemGroup {
        group_id: String::from(id),
        title: String::from(id),
        category,
        subtype: String::from(subtype),
        variants: vec![VariantItem {
            id: String::from(id),
            variant_key: String::from("0"),
            rel_dir: String::from(rel_dir),
            dae_file: Some(format!("{id}.dae")),
            kind: AssetKind::StandaloneMesh,
        }],
    }
}

fn build_fixture_catalog() -> CatalogIndex {
    let mut cap_hairs = BTreeMap::new();
    cap_hairs.insert(
        String::from("PlayerHairCap03"),
        String::from("Player/Hair/Cap/PlayerHairCap03.Nin_NX_NVN"),
    );

    CatalogIndex {
        player_body_dir: String::from("Player/Body/PlayerBody.Nin_NX_NVN"),
        groups: vec![
            single_group(
                Category::Hair,
                "Normal",
                "PlayerHair03",
                "Player/Hair/PlayerHair03.Nin_NX_NVN",
            ),
            single_group(
                Category::Cap,
                "Hat",
                "CapHatAcorn0",
                "Cap/Hat/Acorn/CapHatAcorn0.Nin_NX_NVN",
            ),
            single_group(
                Category::Cap,
                "Wig",
                "CapWigBun0",
                "Cap/Wig/Bun/CapWigBun0.Nin_NX_NVN",
            ),
        ],
        cap_hairs,
        ..CatalogIndex::default()
    }
}

#[test]
fn outfit_slot_conflicts_and_hat_hair_substitution_behave_deterministically() {
    let catalog = build_fixture_catalog();
    let mut state = OutfitState::default();

    assert_eq!(NoseStyle::ALL.len(), 3);
    assert_eq!(NoseStyle::Nose01.geometry_prefix(), "Nose01");
    assert_eq!(NoseStyle::Nose02.geometry_prefix(), "Nose02");
    assert_eq!(CheekStyle::ALL.len(), 4);
    assert_eq!(CheekStyle::None.texture_index(), None);
    assert_eq!(CheekStyle::Style2.texture_index(), Some(2));

    state.equip(WardrobeSlot::Hair, String::from("PlayerHair03"));
    assert_eq!(
        state.effective_hair_dir(&catalog),
        Some("Player/Hair/PlayerHair03.Nin_NX_NVN")
    );

    state.equip(WardrobeSlot::Cap, String::from("CapHatAcorn0"));
    assert_eq!(
        state.effective_hair_dir(&catalog),
        Some("Player/Hair/Cap/PlayerHairCap03.Nin_NX_NVN")
    );
    state.toggle_visibility(WardrobeSlot::Cap);
    assert_eq!(
        state.effective_hair_dir(&catalog),
        Some("Player/Hair/PlayerHair03.Nin_NX_NVN")
    );
    state.toggle_visibility(WardrobeSlot::Cap);

    state.cap_hair_mode = state.cap_hair_mode.toggle();
    assert_eq!(state.cap_hair_mode, CapHairMode::ManualHair);
    assert_eq!(
        state.effective_hair_dir(&catalog),
        Some("Player/Hair/PlayerHair03.Nin_NX_NVN")
    );
    state.cap_hair_mode = state.cap_hair_mode.toggle();

    state.equip(WardrobeSlot::Cap, String::from("CapWigBun0"));
    assert!(!state.is_slot_effective(WardrobeSlot::Hair, &catalog));
    assert_eq!(state.effective_hair_dir(&catalog), None);

    state.toggle_visibility(WardrobeSlot::Cap);
    assert_eq!(
        state.slots.get(&WardrobeSlot::Cap).map(|s| s.visibility),
        Some(SlotVisibility::Hidden)
    );
    assert!(state.is_slot_effective(WardrobeSlot::Hair, &catalog));
}

#[test]
fn onepiece_top_suppresses_bottoms_only_while_visible() {
    let catalog = build_fixture_catalog();
    let mut state = OutfitState::default();

    state.equip(
        WardrobeSlot::Bottoms,
        String::from("BottomsTexPantsNormal0"),
    );
    assert!(state.is_slot_effective(WardrobeSlot::Bottoms, &catalog));
    state.equip(WardrobeSlot::Tops, String::from("TopsTexOnepieceAline0"));
    assert!(!state.is_slot_effective(WardrobeSlot::Bottoms, &catalog));
    state.toggle_visibility(WardrobeSlot::Tops);
    assert!(state.is_slot_effective(WardrobeSlot::Bottoms, &catalog));
    state.toggle_visibility(WardrobeSlot::Tops);
    assert!(!state.is_slot_effective(WardrobeSlot::Bottoms, &catalog));
    state.unequip(WardrobeSlot::Tops);
    assert!(!state.slots.contains_key(&WardrobeSlot::Tops));
    assert!(state.is_slot_effective(WardrobeSlot::Bottoms, &catalog));
}

#[test]
fn nose_hiding_accessories_suppress_base_nose_when_visible() {
    let catalog = build_fixture_catalog();
    let mut state = OutfitState::default();
    assert_eq!(state.effective_nose(&catalog), Some(NoseStyle::Nose00));

    state.equip(
        WardrobeSlot::Accessory,
        String::from("AccessoryMouthPigPink"),
    );
    assert_eq!(state.effective_nose(&catalog), None);

    state.toggle_visibility(WardrobeSlot::Accessory);
    assert_eq!(state.effective_nose(&catalog), Some(NoseStyle::Nose00));

    state.equip(
        WardrobeSlot::Accessory,
        String::from("AccessoryGlassBoston0"),
    );
    assert_eq!(state.effective_nose(&catalog), Some(NoseStyle::Nose00));
}
