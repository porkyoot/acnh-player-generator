//! Pure clothing mesh pairing (`Tops/Tex`, `Bottoms/Tex`) and variant stem parsing.

use alloc::format;
use alloc::string::String;

/// Resolves a `Tops/Tex` asset stem (e.g. `TopsTexOnepieceAlineHCafecute0`) to its
/// `Player/Tops` `.dae` base mesh stem (e.g. `PlayerTopsOnepieceAlineH`).
#[must_use]
pub fn resolve_top_mesh<'a>(tex_stem: &str, available_meshes: &'a [String]) -> Option<&'a str> {
    let normalized = tex_stem.strip_prefix("TopsTex").map_or_else(
        || String::from(tex_stem),
        |rest| format!("PlayerTops{rest}"),
    );

    if let Some(exact) = longest_prefix_match(&normalized, available_meshes) {
        return Some(exact);
    }

    let fallback_target = if normalized.starts_with("PlayerTopsTopYshirtsapronH") {
        "PlayerTopsTopYshirtsH"
    } else if normalized.starts_with("PlayerTopsTopTshirtsCollarN") {
        "PlayerTopsTopTshirtsN"
    } else if normalized.starts_with("PlayerTopsOnepieceLongN") {
        "PlayerTopsOnepieceBlongN"
    } else {
        return None;
    };

    available_meshes
        .iter()
        .map(String::as_str)
        .find(|&m| m == fallback_target)
}

/// Resolves a `Bottoms/Tex` asset stem (e.g. `BottomsTexPantsHalfAloha0`) to its
/// `Player/Bottoms` `.dae` base mesh stem (e.g. `PlayerBottomsPantsHalf`).
#[must_use]
pub fn resolve_bottom_mesh<'a>(tex_stem: &str, available_meshes: &'a [String]) -> Option<&'a str> {
    let normalized = tex_stem.strip_prefix("BottomsTex").map_or_else(
        || String::from(tex_stem),
        |rest| format!("PlayerBottoms{rest}"),
    );

    if let Some(exact) = longest_prefix_match(&normalized, available_meshes) {
        return Some(exact);
    }

    if normalized.starts_with("PlayerBottomsApron") {
        return available_meshes
            .iter()
            .map(String::as_str)
            .find(|&m| m == "PlayerBottomsSkirtBox");
    }
    None
}

fn longest_prefix_match<'a>(candidate: &str, available_meshes: &'a [String]) -> Option<&'a str> {
    available_meshes
        .iter()
        .map(String::as_str)
        .filter(|&mesh| candidate.starts_with(mesh))
        .max_by_key(|mesh| mesh.len())
}

/// Returns `true` if a top stem represents a full-body one-piece or wetsuit that hides bottoms.
#[must_use]
pub fn is_onepiece_stem(stem: &str) -> bool {
    stem.contains("Onepiece") || stem.contains("Marinesuit")
}

/// Returns `true` if a `Cap` subtype completely covers or replaces the player's hair.
#[must_use]
pub fn cap_hides_hair(subtype: &str) -> bool {
    matches!(subtype, "Fullface" | "Helmet" | "Wig" | "Costume")
}

/// Returns `true` if a `Cap` subtype covers the player's face and hides the base nose.
#[must_use]
pub fn cap_hides_nose(subtype: &str) -> bool {
    matches!(subtype, "Fullface" | "Mask")
}

const NOSE_HIDING_ACCESSORY_PREFIXES: &[&str] = &[
    "AccessoryMouthPig",
    "AccessoryMouthDog",
    "AccessoryMouthCat",
    "AccessoryMouthRabbit",
    "AccessoryMouthBeak",
    "AccessoryMouthCrow",
    "AccessoryMouthMask",
    "AccessoryMouthSurgicalmask",
    "AccessoryMouthLeather",
    "AccessoryMouthHalloween",
    "AccessoryGlassmouthNose",
    "AccessoryGlassmouthMario",
    "AccessoryGlassmouthLuigi",
    "AccessoryGlassmouthWario",
    "AccessoryGlassmouthGasmask",
    "AccessoryGlassmouthDiver",
    "AccessoryGlassmouthNook",
    "AccessoryGlassmouthCatrina",
    "AccessoryGlassmouthPierrot",
    "AccessoryGlassmouthPack",
    "AccessoryGlassmouthVenezia",
];

/// Returns `true` if an equipped `Accessory` replaces or conceals the base player nose.
#[must_use]
pub fn accessory_hides_nose(variant_id: &str) -> bool {
    NOSE_HIDING_ACCESSORY_PREFIXES
        .iter()
        .any(|prefix| variant_id.starts_with(prefix))
}

/// Returns `true` if a `Cap` subtype prefers a cap-compressed hair mesh (`PlayerHairCapXX`).
#[must_use]
pub fn cap_prefers_hat_hair(subtype: &str) -> bool {
    matches!(subtype, "Hat" | "Hatery" | "Bangs")
}

/// Maps a standard hair stem (`PlayerHair03`) to its cap-compressed stem (`PlayerHairCap03`).
#[must_use]
pub fn paired_cap_hair_stem(hair_stem: &str) -> Option<String> {
    let digits = hair_stem.strip_prefix("PlayerHair")?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(format!("PlayerHairCap{digits}"))
}

/// Splits an asset stem into `(group_base, variant_label)` for UI colorway grouping.
#[must_use]
pub fn split_variant_stem(stem: &str) -> (&str, &str) {
    if let Some(before_uw) = stem.strip_suffix("UnderWater") {
        let base = before_uw.trim_end_matches(|c: char| c.is_ascii_digit());
        if !base.is_empty() {
            return (base, &stem[base.len()..]);
        }
    }
    let trimmed = stem.trim_end_matches(|c: char| c.is_ascii_digit());
    if !trimmed.is_empty() && trimmed.len() < stem.len() {
        return (trimmed, &stem[trimmed.len()..]);
    }
    (stem, "default")
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn top_and_bottom_pairing_resolves_standard_and_special_npc_items() {
        let tops = vec![
            String::from("PlayerTopsOnepieceAlineH"),
            String::from("PlayerTopsOnepieceAlinemydesignH"),
            String::from("PlayerTopsTopYshirtsH"),
            String::from("PlayerTopsTopTshirtsN"),
            String::from("PlayerTopsOnepieceBlongN"),
        ];
        assert_eq!(
            resolve_top_mesh("TopsTexOnepieceAlinemydesignHCute0", &tops),
            Some("PlayerTopsOnepieceAlinemydesignH")
        );
        assert_eq!(
            resolve_top_mesh("TopsTexTopYshirtsapronHRcm00", &tops),
            Some("PlayerTopsTopYshirtsH")
        );
        assert_eq!(
            resolve_top_mesh("TopsTexTopTshirtsCollarNMka00", &tops),
            Some("PlayerTopsTopTshirtsN")
        );
        assert_eq!(
            resolve_top_mesh("TopsTexOnepieceLongNAlw00", &tops),
            Some("PlayerTopsOnepieceBlongN")
        );
        assert_eq!(resolve_top_mesh("TopsTexUnknown", &tops), None);

        let bottoms = vec![
            String::from("PlayerBottomsPantsHalf"),
            String::from("PlayerBottomsSkirtBox"),
        ];
        assert_eq!(
            resolve_bottom_mesh("BottomsTexPantsHalfAloha0", &bottoms),
            Some("PlayerBottomsPantsHalf")
        );
        assert_eq!(
            resolve_bottom_mesh("BottomsTexApronFox00", &bottoms),
            Some("PlayerBottomsSkirtBox")
        );
        assert_eq!(resolve_bottom_mesh("BottomsTexUnknown", &bottoms), None);
    }

    #[test]
    fn variant_splitting_and_slot_predicates_are_exact() {
        assert_eq!(
            split_variant_stem("BagBackpackBear2"),
            ("BagBackpackBear", "2")
        );
        assert_eq!(
            split_variant_stem("AccessoryGlassBirthday0UnderWater"),
            ("AccessoryGlassBirthday", "0UnderWater")
        );
        assert_eq!(
            split_variant_stem("ToolAxeFirst"),
            ("ToolAxeFirst", "default")
        );

        assert!(is_onepiece_stem("TopsTexOnepieceAline0"));
        assert!(is_onepiece_stem("PlayerTopsMarinesuitNormalL"));
        assert!(!is_onepiece_stem("TopsTexTopOuter0"));

        assert!(cap_hides_hair("Wig"));
        assert!(cap_hides_hair("Fullface"));
        assert!(!cap_hides_hair("Hat"));
        assert!(cap_hides_nose("Fullface"));
        assert!(cap_hides_nose("Mask"));
        assert!(!cap_hides_nose("Hat"));
        assert!(accessory_hides_nose("AccessoryMouthPigPink"));
        assert!(accessory_hides_nose("AccessoryGlassmouthGasmask0"));
        assert!(!accessory_hides_nose("AccessoryGlassBoston0"));
        assert!(!accessory_hides_nose("AccessoryMouthPacifier0"));
        assert!(cap_prefers_hat_hair("Hat"));
        assert!(cap_prefers_hat_hair("Bangs"));
        assert!(!cap_prefers_hat_hair("Ornament"));

        assert_eq!(
            paired_cap_hair_stem("PlayerHair03"),
            Some(String::from("PlayerHairCap03"))
        );
        assert_eq!(paired_cap_hair_stem("PlayerHairCap03"), None);
    }
}
