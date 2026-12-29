//! Fast filesystem indexer scanning `ACNH2.0/` into a [`CatalogIndex`].

use std::collections::BTreeMap;
use std::path::Path;

use acnh_core::{
    AssetKind, CatalogIndex, Category, VariantItem, resolve_bottom_mesh, resolve_top_mesh,
};

use crate::path_naming::{
    GroupKey, VariantInsert, collect_dae_stems, collect_nin_dirs, finalize_groups,
    first_dae_filename, nin_stem, push_variant_bucket, second_segment, third_or_second_segment,
};
use crate::tool_scanner::scan_handheld_categories;
use crate::types::IoError;

const BODY_REL: &str = "Player/Body/PlayerBody.Nin_NX_NVN";

/// Scans an `ACNH2.0` root directory and indexes all player body, face, hair, clothing, and accessories.
///
/// # Errors
///
/// Returns [`IoError::MissingPlayerBody`] if `PlayerBody.dae` does not exist under `dump_root`.
pub fn scan_dump(dump_root: &Path) -> Result<CatalogIndex, IoError> {
    let body_dae = dump_root.join(BODY_REL).join("PlayerBody.dae");
    if !body_dae.is_file() {
        return Err(IoError::MissingPlayerBody(body_dae.display().to_string()));
    }

    let top_meshes = collect_dae_stems(dump_root, "Player/Tops");
    let bottom_meshes = collect_dae_stems(dump_root, "Player/Bottoms");
    let cap_hairs = collect_dae_stems(dump_root, "Player/Hair/Cap");

    let top_keys: Vec<String> = top_meshes.keys().cloned().collect();
    let bottom_keys: Vec<String> = bottom_meshes.keys().cloned().collect();

    let mut buckets: BTreeMap<GroupKey, Vec<VariantItem>> = BTreeMap::new();
    scan_face_and_hair(dump_root, &mut buckets);
    scan_mesh_categories(dump_root, &mut buckets);
    scan_handheld_categories(dump_root, &mut buckets);
    scan_tops_and_bottoms(dump_root, &top_keys, &bottom_keys, &mut buckets);
    scan_socks(dump_root, &mut buckets);

    Ok(CatalogIndex {
        player_body_dir: String::from(BODY_REL),
        groups: finalize_groups(buckets),
        top_meshes,
        bottom_meshes,
        cap_hairs,
    })
}

fn scan_face_and_hair(dump_root: &Path, buckets: &mut BTreeMap<GroupKey, Vec<VariantItem>>) {
    collect_nin_dirs(dump_root, "Player/Eye", |dir, rel| {
        if dir.join("mEye_Alb.0.png").is_file() {
            push_variant(
                buckets,
                VariantInsert {
                    category: Category::Body,
                    subtype: "Eye",
                    rel_dir: rel,
                    dae_file: None,
                    kind: AssetKind::EyeTexture,
                },
            );
        }
    });
    collect_nin_dirs(dump_root, "Player/Mouth", |dir, rel| {
        if dir.join("mMouth_Alb.0.png").is_file() {
            push_variant(
                buckets,
                VariantInsert {
                    category: Category::Body,
                    subtype: "Mouth",
                    rel_dir: rel,
                    dae_file: None,
                    kind: AssetKind::MouthTexture,
                },
            );
        }
    });
    collect_nin_dirs(dump_root, "Player/Hair", |dir, rel| {
        if !rel.contains("/Cap/")
            && let Some(dae) = first_dae_filename(dir)
        {
            push_variant(
                buckets,
                VariantInsert {
                    category: Category::Hair,
                    subtype: "Normal",
                    rel_dir: rel,
                    dae_file: Some(dae),
                    kind: AssetKind::StandaloneMesh,
                },
            );
        }
    });
}

fn scan_mesh_categories(dump_root: &Path, buckets: &mut BTreeMap<GroupKey, Vec<VariantItem>>) {
    for (folder, category) in [
        ("Cap", Category::Cap),
        ("Accessory", Category::Accessory),
        ("Shoes", Category::Shoes),
        ("Bag", Category::Bag),
    ] {
        collect_nin_dirs(dump_root, folder, |dir, rel| {
            let subtype = second_segment(rel);
            if subtype != "Animation"
                && subtype != "Plt"
                && let Some(dae) = first_dae_filename(dir)
            {
                push_variant(
                    buckets,
                    VariantInsert {
                        category,
                        subtype,
                        rel_dir: rel,
                        dae_file: Some(dae),
                        kind: AssetKind::StandaloneMesh,
                    },
                );
            }
        });
    }
}

fn scan_tops_and_bottoms(
    dump_root: &Path,
    top_keys: &[String],
    bottom_keys: &[String],
    buckets: &mut BTreeMap<GroupKey, Vec<VariantItem>>,
) {
    collect_nin_dirs(dump_root, "Tops", |dir, rel| {
        let stem = nin_stem(rel);
        if dir.join("mTops_Alb.png").is_file()
            && let Some(base) = resolve_top_mesh(stem, top_keys)
        {
            push_variant(
                buckets,
                VariantInsert {
                    category: Category::Tops,
                    subtype: third_or_second_segment(rel),
                    rel_dir: rel,
                    dae_file: None,
                    kind: AssetKind::PairedTop {
                        base_mesh: base.to_owned(),
                    },
                },
            );
        }
    });
    collect_nin_dirs(dump_root, "Bottoms", |dir, rel| {
        let stem = nin_stem(rel);
        if dir.join("mBottoms_Alb.png").is_file()
            && let Some(base) = resolve_bottom_mesh(stem, bottom_keys)
        {
            push_variant(
                buckets,
                VariantInsert {
                    category: Category::Bottoms,
                    subtype: third_or_second_segment(rel),
                    rel_dir: rel,
                    dae_file: None,
                    kind: AssetKind::PairedBottom {
                        base_mesh: base.to_owned(),
                    },
                },
            );
        }
    });
}

fn scan_socks(dump_root: &Path, buckets: &mut BTreeMap<GroupKey, Vec<VariantItem>>) {
    collect_nin_dirs(dump_root, "Socks", |dir, rel| {
        if dir.join("mSocks_Alb.png").is_file() {
            push_variant(
                buckets,
                VariantInsert {
                    category: Category::Socks,
                    subtype: "Socks",
                    rel_dir: rel,
                    dae_file: None,
                    kind: AssetKind::SocksTexture,
                },
            );
        }
    });
}

fn push_variant(buckets: &mut BTreeMap<GroupKey, Vec<VariantItem>>, ins: VariantInsert<'_>) {
    push_variant_bucket(buckets, ins);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_dump_rejects_missing_directory() {
        let err = scan_dump(Path::new("/nonexistent/acnh_missing_dump"));
        assert!(matches!(err, Err(IoError::MissingPlayerBody(_))));
    }
}
