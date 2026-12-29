//! Imperative Shell for scanning `ACNH2.0/`, loading rigged outfits, and writing `.glb` exports.

mod body_materials;
/// Authentic ACNH grass and cliff texture loader for the character pedestal.
pub mod grass_pedestal;
/// Single-item 3D geometry and material loader for dynamic browser thumbnails.
pub mod item_preview;
/// Material texture resolver and channel packer.
pub mod material_loader;
mod material_pack;
/// Persistent JSON storage for active outfit selection and named outfit presets.
pub mod outfit_store;
mod path_naming;
/// Real 3D spring weed and cliff-grass fringe loaders for the character pedestal.
pub mod pedestal_props;
/// Pure pixel channel processors (`mSkin`, `mEye` mirror, `mCheek`, `_OP`, `_Mix`).
pub mod pixel_ops;
/// Disk RGBA8 PNG writer for headless UI screenshots.
pub mod png_writer;
/// Fast `ACNH2.0/` filesystem catalog scanner.
pub mod scanner;
/// ACNH `Mix.R` skin-mask blenders and Switch BC5 normal-map `+Z` reconstructor.
pub mod skin_and_normals;
/// Dominant colorway RGB sampler for wearable variant swatches.
pub mod swatch_sampler;
/// Persistent on-disk PNG cache for dynamically rendered 3D thumbnails.
pub mod thumb_disk_cache;
/// Downscaled RGBA8 thumbnail loader for asset browser cards.
pub mod thumbnail;
mod tool_scanner;
/// Shared I/O surfaces, loaded character bundle, and error types.
pub mod types;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use acnh_collada::{BodyFilter, WearablePart, apply_pose_to_joints, compose_character};
use acnh_core::{AssetKind, CatalogIndex, Category, OutfitState, WardrobeSlot, is_onepiece_stem};
use acnh_export::{ExportSummary, PreparedMaterial, encode_rigged_glb};

pub use material_loader::{TextureLookup, load_mesh_material};
use path_naming::{PartPlacement, load_dir_part, read_and_parse_dae};
pub use scanner::scan_dump;
pub use thumbnail::load_variant_thumbnail;
pub use types::{IoError, LoadedCharacter, LoadedMaterial, RgbaSurface};

/// Loads, rigs, and textures the complete [`OutfitState`] from `dump_root`.
///
/// # Errors
///
/// Returns [`IoError`] if `PlayerBody.dae` or any equipped `.dae` cannot be read or parsed.
pub fn load_composed_outfit(
    dump_root: &Path,
    catalog: &CatalogIndex,
    outfit: &OutfitState,
) -> Result<LoadedCharacter, IoError> {
    let body_dae_path = dump_root
        .join(&catalog.player_body_dir)
        .join("PlayerBody.dae");
    let body = read_and_parse_dae(&body_dae_path)?;

    let ctx = LoadCtx {
        dump_root,
        catalog,
        outfit,
    };
    let collected = collect_equipped_parts(&ctx)?;
    let has_top = outfit.is_slot_effective(WardrobeSlot::Tops, catalog);
    let top_is_onepiece = has_top
        && outfit
            .slots
            .get(&WardrobeSlot::Tops)
            .is_some_and(|s| is_onepiece_stem(&s.variant_id));
    let has_bottom = outfit.is_slot_effective(WardrobeSlot::Bottoms, catalog) || top_is_onepiece;
    let mut scene = compose_character(
        &body,
        BodyFilter {
            active_nose: outfit.effective_nose(catalog),
            shrink_upper_torso: has_top,
            shrink_lower_pelvis: has_bottom,
        },
        &collected.parts,
    );
    apply_pose_to_joints(&mut scene.joints, outfit.pose);
    let lookup = TextureLookup {
        dump_root,
        catalog,
        outfit,
        slot_tex_dirs: collected.slot_tex_dirs,
        slot_fallback_dirs: collected.slot_fallback_dirs,
    };
    let mut materials = BTreeMap::new();
    for mesh in &scene.meshes {
        if !materials.contains_key(&mesh.material_key) {
            let loaded = load_mesh_material(mesh, &lookup)?;
            materials.insert(mesh.material_key.clone(), loaded);
        }
    }

    Ok(LoadedCharacter { scene, materials })
}

/// Composes `outfit` and writes a self-contained rigged glTF 2.0 `.glb` file to `output_path`.
///
/// # Errors
///
/// Returns [`IoError`] if loading, `.glb` encoding, or writing to `output_path` fails.
pub fn export_outfit_glb(
    dump_root: &Path,
    catalog: &CatalogIndex,
    outfit: &OutfitState,
    output_path: &Path,
) -> Result<ExportSummary, IoError> {
    let loaded = load_composed_outfit(dump_root, catalog, outfit)?;
    let prepared: BTreeMap<String, PreparedMaterial> = loaded
        .materials
        .into_iter()
        .map(|(k, v)| (k, v.prepared))
        .collect();
    let summary = encode_rigged_glb(&loaded.scene, &prepared)?;
    if let Some(parent) = output_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| IoError::Disk {
            path: parent.display().to_string(),
            reason: e.to_string(),
        })?;
    }
    fs::write(output_path, &summary.glb_bytes).map_err(|e| IoError::Disk {
        path: output_path.display().to_string(),
        reason: e.to_string(),
    })?;
    Ok(summary)
}

struct LoadCtx<'a> {
    dump_root: &'a Path,
    catalog: &'a CatalogIndex,
    outfit: &'a OutfitState,
}

struct CollectedParts {
    parts: Vec<WearablePart>,
    slot_tex_dirs: BTreeMap<String, String>,
    slot_fallback_dirs: BTreeMap<String, String>,
}

fn collect_equipped_parts(ctx: &LoadCtx<'_>) -> Result<CollectedParts, IoError> {
    let mut acc = CollectedParts {
        parts: Vec::new(),
        slot_tex_dirs: BTreeMap::new(),
        slot_fallback_dirs: BTreeMap::new(),
    };

    if let Some(hair_rel) = ctx.outfit.effective_hair_dir(ctx.catalog) {
        let tweak = ctx
            .outfit
            .slots
            .get(&WardrobeSlot::Hair)
            .map_or_default(|s| s.tweak);
        let placement = PartPlacement {
            category: Category::Hair,
            subtype: "Normal",
            tweak,
        };
        if let Some(part) = load_dir_part(ctx.dump_root, hair_rel, "hair", placement)? {
            acc.slot_tex_dirs
                .insert(String::from("hair"), String::from(hair_rel));
            acc.parts.push(part);
        }
    }

    for &slot in &[
        WardrobeSlot::Cap,
        WardrobeSlot::Accessory,
        WardrobeSlot::Tops,
        WardrobeSlot::Bottoms,
        WardrobeSlot::Shoes,
        WardrobeSlot::Bag,
        WardrobeSlot::Handheld,
    ] {
        append_equipped_slot(ctx, slot, &mut acc)?;
    }
    Ok(acc)
}

fn append_equipped_slot(
    ctx: &LoadCtx<'_>,
    slot: WardrobeSlot,
    acc: &mut CollectedParts,
) -> Result<(), IoError> {
    if !ctx.outfit.is_slot_effective(slot, ctx.catalog) {
        return Ok(());
    }
    let Some(equipped) = ctx.outfit.slots.get(&slot) else {
        return Ok(());
    };
    let Some((group, variant)) = ctx.catalog.find_variant(&equipped.variant_id) else {
        return Ok(());
    };
    let mesh_rel = match &variant.kind {
        AssetKind::StandaloneMesh => Some(variant.rel_dir.as_str()),
        AssetKind::PairedTop { base_mesh } => {
            ctx.catalog.top_meshes.get(base_mesh).map(String::as_str)
        }
        AssetKind::PairedBottom { base_mesh } => {
            ctx.catalog.bottom_meshes.get(base_mesh).map(String::as_str)
        }
        AssetKind::PairedHandheld { base_mesh_dir } => Some(base_mesh_dir.as_str()),
        AssetKind::SocksTexture | AssetKind::EyeTexture | AssetKind::MouthTexture => None,
    };
    let Some(rel_dae_dir) = mesh_rel else {
        return Ok(());
    };

    let prefix = slot.to_category().slug();
    let spec = PartPlacement {
        category: group.category,
        subtype: &group.subtype,
        tweak: equipped.tweak,
    };
    if let Some(part) = load_dir_part(ctx.dump_root, rel_dae_dir, prefix, spec)? {
        acc.slot_tex_dirs
            .insert(String::from(prefix), variant.rel_dir.clone());
        if rel_dae_dir != variant.rel_dir {
            acc.slot_fallback_dirs
                .insert(String::from(prefix), String::from(rel_dae_dir));
        }
        acc.parts.push(part);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_composed_outfit_reports_missing_dump_cleanly() {
        let cat = CatalogIndex {
            player_body_dir: String::from("Player/Body/PlayerBody.Nin_NX_NVN"),
            ..CatalogIndex::default()
        };
        let res = load_composed_outfit(
            Path::new("/nonexistent/dump"),
            &cat,
            &OutfitState::default(),
        );
        assert!(matches!(res, Err(IoError::Disk { .. })));
    }
}
