//! Indexed wearable item catalog, variant grouping, and filtering.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

use crate::category::Category;

/// How a catalog variant is loaded and applied onto the character.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssetKind {
    /// Self-contained `.dae` mesh + textures in `rel_dir`.
    StandaloneMesh,
    /// Texture directory in `Tops/Tex` paired with `base_mesh` under `Player/Tops`.
    PairedTop {
        /// Stem of the `Player/Tops` `.dae` mesh.
        base_mesh: String,
    },
    /// Texture directory in `Bottoms/Tex` paired with `base_mesh` under `Player/Bottoms`.
    PairedBottom {
        /// Stem of the `Player/Bottoms` `.dae` mesh.
        base_mesh: String,
    },
    /// Customizable `Tool/**/Re/{Body,Fabric}` texture directory paired with a base tool `.dae` dir.
    PairedHandheld {
        /// Relative `.Nin_NX_NVN` directory containing the parent tool `.dae` mesh.
        base_mesh_dir: String,
    },
    /// Socks texture swap (`mSocks_*`) applied onto `PlayerBody`.
    SocksTexture,
    /// Eye style texture directory (`mEye_Alb.<frame>.png`) applied onto `PlayerBody`.
    EyeTexture,
    /// Mouth style texture directory (`mMouth_Alb.<frame>.png`) applied onto `PlayerBody`.
    MouthTexture,
}

/// A single selectable colorway or variant of an item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VariantItem {
    /// Unique asset identifier (typically the `.Nin_NX_NVN` stem, e.g. `CapHatAcorn0`).
    pub id: String,
    /// Short variant label (e.g. `0`, `1`, `default`).
    pub variant_key: String,
    /// Path to the `.Nin_NX_NVN` directory relative to the `ACNH2.0` root.
    pub rel_dir: String,
    /// Optional `.dae` filename inside `rel_dir`.
    pub dae_file: Option<String>,
    /// Resolution strategy for geometry and textures.
    pub kind: AssetKind,
}

/// Grouped item card containing one or more color variants.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemGroup {
    /// Stable group identifier (e.g. `CapHatAcorn`).
    pub group_id: String,
    /// Human-readable display title (e.g. `Acorn`).
    pub title: String,
    /// Top-level browser category.
    pub category: Category,
    /// Subtype folder name (e.g. `Hat`, `Glass`, `Backpack`, `Onepiece`).
    pub subtype: String,
    /// Ordered variants belonging to this item group.
    pub variants: Vec<VariantItem>,
}

/// Filter parameters for querying [`CatalogIndex`].
#[derive(Debug, Clone, Copy)]
pub struct CatalogQuery<'a> {
    /// Active browser category.
    pub category: Category,
    /// Optional exact subtype filter (`None` = all subtypes).
    pub subtype: Option<&'a str>,
    /// Case-insensitive substring query.
    pub search: &'a str,
}

/// Complete in-memory index of player-relevant assets inside an `ACNH2.0` dump.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CatalogIndex {
    /// Relative path to `PlayerBody.dae` inside the dump.
    pub player_body_dir: String,
    /// Grouped items across all categories.
    pub groups: Vec<ItemGroup>,
    /// Map of `PlayerTops*` mesh stem -> relative `.Nin_NX_NVN` directory.
    pub top_meshes: BTreeMap<String, String>,
    /// Map of `PlayerBottoms*` mesh stem -> relative `.Nin_NX_NVN` directory.
    pub bottom_meshes: BTreeMap<String, String>,
    /// Map of `PlayerHairCap*` stem -> relative `.Nin_NX_NVN` directory.
    pub cap_hairs: BTreeMap<String, String>,
}

impl CatalogIndex {
    /// Returns sorted distinct subtype names available under `category`.
    #[must_use]
    pub fn subtypes_for(&self, category: Category) -> Vec<&str> {
        let mut set = BTreeSet::new();
        for group in &self.groups {
            if group.category == category && !group.subtype.is_empty() {
                set.insert(group.subtype.as_str());
            }
        }
        set.into_iter().collect()
    }

    /// Filters item groups by category, optional subtype, and case-insensitive search text.
    #[must_use]
    pub fn filter_groups<'a>(&'a self, query: CatalogQuery<'_>) -> Vec<&'a ItemGroup> {
        let needle = query.search.trim().to_ascii_lowercase();
        self.groups
            .iter()
            .filter(|g| g.category == query.category)
            .filter(|g| query.subtype.is_none_or(|sub| g.subtype == sub))
            .filter(|g| matches_search(g, &needle))
            .collect()
    }

    /// Looks up a specific variant and its parent group by `variant_id`.
    #[must_use]
    pub fn find_variant(&self, variant_id: &str) -> Option<(&ItemGroup, &VariantItem)> {
        for group in &self.groups {
            for variant in &group.variants {
                if variant.id == variant_id {
                    return Some((group, variant));
                }
            }
        }
        None
    }
}

fn matches_search(group: &ItemGroup, lower_needle: &str) -> bool {
    if lower_needle.is_empty() {
        return true;
    }
    group.title.to_ascii_lowercase().contains(lower_needle)
        || group.group_id.to_ascii_lowercase().contains(lower_needle)
        || group.subtype.to_ascii_lowercase().contains(lower_needle)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    fn sample_catalog() -> CatalogIndex {
        CatalogIndex {
            player_body_dir: String::from("Player/Body/PlayerBody.Nin_NX_NVN"),
            groups: vec![
                ItemGroup {
                    group_id: String::from("CapHatAcorn"),
                    title: String::from("Acorn"),
                    category: Category::Cap,
                    subtype: String::from("Hat"),
                    variants: vec![VariantItem {
                        id: String::from("CapHatAcorn0"),
                        variant_key: String::from("0"),
                        rel_dir: String::from("Cap/Hat/Acorn/CapHatAcorn0.Nin_NX_NVN"),
                        dae_file: Some(String::from("CapHatAcorn0.dae")),
                        kind: AssetKind::StandaloneMesh,
                    }],
                },
                ItemGroup {
                    group_id: String::from("CapWigBun"),
                    title: String::from("Bun"),
                    category: Category::Cap,
                    subtype: String::from("Wig"),
                    variants: vec![VariantItem {
                        id: String::from("CapWigBun0"),
                        variant_key: String::from("0"),
                        rel_dir: String::from("Cap/Wig/Bun/CapWigBun0.Nin_NX_NVN"),
                        dae_file: Some(String::from("CapWigBun0.dae")),
                        kind: AssetKind::StandaloneMesh,
                    }],
                },
            ],
            ..CatalogIndex::default()
        }
    }

    #[test]
    fn catalog_filtering_subtypes_and_variant_lookup_work() {
        let cat = sample_catalog();
        assert_eq!(cat.subtypes_for(Category::Cap), vec!["Hat", "Wig"]);
        assert_eq!(cat.subtypes_for(Category::Shoes).len(), 0);

        let all_caps = cat.filter_groups(CatalogQuery {
            category: Category::Cap,
            subtype: None,
            search: "",
        });
        assert_eq!(all_caps.len(), 2);

        let wigs = cat.filter_groups(CatalogQuery {
            category: Category::Cap,
            subtype: Some("Wig"),
            search: "",
        });
        assert_eq!(wigs.len(), 1);
        assert_eq!(wigs[0].group_id, "CapWigBun");

        let searched = cat.filter_groups(CatalogQuery {
            category: Category::Cap,
            subtype: None,
            search: "acorn",
        });
        assert_eq!(searched.len(), 1);

        let by_group_id = cat.filter_groups(CatalogQuery {
            category: Category::Cap,
            subtype: None,
            search: "caphat",
        });
        assert_eq!(by_group_id.len(), 1);

        let by_subtype = cat.filter_groups(CatalogQuery {
            category: Category::Cap,
            subtype: None,
            search: "wig",
        });
        assert_eq!(by_subtype.len(), 1);

        assert!(cat.find_variant("CapHatAcorn0").is_some());
        assert!(cat.find_variant("Missing").is_none());
    }
}
